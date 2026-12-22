#![allow(non_snake_case, unsafe_op_in_unsafe_fn, dead_code)]
use std::mem::ManuallyDrop;

use std::collections::VecDeque;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::appcore::{
    Codec, Frame, G_PAUSED, G_VOLUME, parse_audio_frame, station_at, volume_amplitude,
};
use std::sync::atomic::AtomicU64;
use windows::Win32::Foundation::GetLastError;
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::System::Com::*;
use windows::core::{PCWSTR, w};

pub static G_GEN: AtomicU64 = AtomicU64::new(0);

pub enum AudioEvent {
    Playing(u64, i32),
    Title(u64, i32, String),
    Reconnecting(u64, i32, i32, i32),
    Failed(u64, i32, String),
}
static EVENTS: Mutex<Vec<AudioEvent>> = Mutex::new(Vec::new());
static LAST_TITLE: Mutex<(u64, i32, String)> = Mutex::new((0, 0, String::new()));

pub fn take_events() -> Vec<AudioEvent> {
    EVENTS.lock().unwrap().drain(..).collect()
}
fn emit(ev: AudioEvent) {
    EVENTS.lock().unwrap().push(ev);
}
fn set_title(gen_id: u64, station: i32, title: &str) {
    let t = crate::appcore::clean_text(title, 200);
    if t.is_empty() {
        return;
    }
    {
        let mut g = LAST_TITLE.lock().unwrap();
        if g.0 == gen_id && g.1 == station && g.2 == t {
            return;
        }
        *g = (gen_id, station, t.clone());
    }
    emit(AudioEvent::Title(gen_id, station, t));
}

fn log(msg: &str) {
    crate::log::log_line(msg);
}

const K_MAX_AUDIO_BACKLOG: usize = 512 * 1024;

pub(crate) fn backlog_over(pending: usize, incoming: usize) -> bool {
    pending.saturating_add(incoming) > K_MAX_AUDIO_BACKLOG
}

#[derive(Default)]
struct Feed {
    audio: Vec<u8>,
    done: bool,
    failed: bool,
    reason: String,
}

// Minimal URL split for the fixed stations (http/https + host + path).
pub(crate) fn split_url(url: &str) -> Option<(bool, String, u16, String)> {
    let (secure, rest) = if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        (true, url.strip_prefix("https://")?)
    };
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse().ok()?),
        None => (hostport.to_string(), if secure { 443 } else { 80 }),
    };
    Some((secure, host, port, path.to_string()))
}

pub(crate) const MAX_REDIRECT_HOPS: usize = 6;

pub(crate) fn resolve_location(
    secure: bool,
    host: &str,
    port: u16,
    path: &str,
    location: &str,
) -> Result<String, String> {
    let loc = location.trim();
    if loc.is_empty() {
        return Err("the station redirected without an address".into());
    }
    let scheme = if secure { "https" } else { "http" };
    let default_port = if secure { 443 } else { 80 };
    let origin = if port != default_port {
        format!("{}://{}:{}", scheme, host, port)
    } else {
        format!("{}://{}", scheme, host)
    };
    let target = if loc.starts_with("http://") || loc.starts_with("https://") {
        loc.to_string()
    } else if loc.starts_with('/') {
        format!("{}{}", origin, loc)
    } else {
        let dir = match path.rfind('/') {
            Some(i) => &path[..=i],
            None => "/",
        };
        format!("{}{}{}", origin, dir, loc)
    };
    if split_url(&target).is_none() {
        return Err("the station redirected to an address that could not be read".into());
    }
    Ok(target)
}

unsafe fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

unsafe fn query_headers(req: *mut c_void) -> String {
    let mut len = 0u32;
    let _ = WinHttpQueryHeaders(
        req,
        WINHTTP_QUERY_RAW_HEADERS_CRLF,
        PCWSTR::null(),
        None,
        &mut len,
        null_mut(),
    );
    if len == 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len as usize) / 2 + 2];
    let mut got = (buf.len() * 2) as u32;
    if WinHttpQueryHeaders(
        req,
        WINHTTP_QUERY_RAW_HEADERS_CRLF,
        PCWSTR::null(),
        Some(buf.as_mut_ptr() as *mut c_void),
        &mut got,
        null_mut(),
    )
    .is_err()
    {
        return String::new();
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

unsafe fn open_station(
    station: u32,
    url: &str,
) -> Result<(*mut c_void, *mut c_void, *mut c_void, usize), String> {
    let mut current = url.to_string();
    log(&format!("audio: connect station={} url={}", station, url));
    for _ in 0..MAX_REDIRECT_HOPS {
        let Some((secure, host, port, path)) = split_url(&current) else {
            return Err("the station address could not be read".into());
        };
        let session = WinHttpOpen(
            w!("radio-2000/0.4.0"),
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("the network could not be opened".into());
        }
        let _ = WinHttpSetTimeouts(session, 4000, 4000, 5000, 2000);
        let host_w = wide(&host);
        let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), port, 0);
        if conn.is_null() {
            let _ = WinHttpCloseHandle(session);
            return Err("the station could not be reached".into());
        }
        let path_w = wide(&path);
        let req = WinHttpOpenRequest(
            conn,
            w!("GET"),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            null(),
            WINHTTP_OPEN_REQUEST_FLAGS(if secure { WINHTTP_FLAG_SECURE.0 } else { 0 }),
        );
        if req.is_null() {
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return Err("the station could not be reached".into());
        }
        let hdr = wide("User-Agent: radio-2000/0.4.0\r\nIcy-MetaData: 1\r\nAccept: */*\r\n");
        let _ = WinHttpAddRequestHeaders(
            req,
            &hdr[..hdr.len() - 1],
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
        );
        if WinHttpSendRequest(req, None, None, 0, 0, 0).is_err()
            || WinHttpReceiveResponse(req, null_mut()).is_err()
        {
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return Err("the station could not be reached".into());
        }
        let mut status = 0u32;
        let mut sl = 4u32;
        let _ = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut _ as *mut c_void),
            &mut sl,
            null_mut(),
        );
        if [301u32, 302, 303, 307, 308].contains(&status) {
            let headers = query_headers(req);
            let mut loc = String::new();
            for line in headers.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.eq_ignore_ascii_case("location")
                {
                    loc = v.trim().to_string();
                }
            }
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            let target = resolve_location(secure, &host, port, &path, &loc)?;
            current = target;
            log(&format!("audio: redirect status={} to={}", status, current));
            continue;
        }
        if !(200..300).contains(&status) {
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return Err(format!("the station answered {}", status));
        }
        let headers = query_headers(req);
        let metaint = crate::appcore::parse_metaint(&headers);
        log(&format!(
            "audio: response status={} metaint={}",
            status, metaint
        ));
        return Ok((session, conn, req, metaint));
    }
    Err("the station redirected too many times".into())
}

#[allow(clippy::too_many_arguments)]
fn reader_loop(
    station: u32,
    gen_id: u64,
    req: *mut c_void,
    session: *mut c_void,
    conn: *mut c_void,
    metaint: usize,
    feed: Arc<Mutex<Feed>>,
    stop: Arc<AtomicBool>,
) {
    unsafe {
        let mut readbuf = [0u8; 8192];
        let mut demux = crate::appcore::IcyDemux::default();
        demux.reset(metaint);
        let mut last_audio = std::time::Instant::now();
        let mut failed = false;
        let mut reason = String::new();
        while !stop.load(Ordering::Relaxed) && G_GEN.load(Ordering::Relaxed) == gen_id {
            if last_audio.elapsed() > Duration::from_secs(10) {
                failed = true;
                reason = "the station stopped sending audio".into();
                break;
            }
            let mut got = 0u32;
            if let Err(e) = WinHttpReadData(
                req,
                readbuf.as_mut_ptr() as *mut c_void,
                readbuf.len() as u32,
                &mut got,
            ) {
                let code = e.code().0 as u32;
                let low = code & 0xffff;
                let last = GetLastError().0;
                if low == 12002 || last == 12002 {
                    if last_audio.elapsed() > Duration::from_secs(10) {
                        failed = true;
                        reason = "the station stopped sending audio".into();
                        break;
                    }
                    continue;
                }
                if stop.load(Ordering::Relaxed)
                    || G_GEN.load(Ordering::Relaxed) != gen_id
                    || low == 12017
                    || last == 12017
                {
                    break;
                }
                failed = true;
                reason = "the stream ended".into();
                break;
            }
            if got == 0 {
                failed = true;
                reason = "the stream ended".into();
                break;
            }
            let before = demux.audio.len();
            demux.feed(&readbuf[..got as usize]);
            if demux.audio.len() > before {
                last_audio = std::time::Instant::now();
            }
            if demux.malformed {
                failed = true;
                reason = "the station's metadata was malformed".into();
                break;
            }
            if last_audio.elapsed() > Duration::from_secs(10) {
                failed = true;
                reason = "the station stopped sending audio".into();
                break;
            }
            for title in demux.titles.drain(..) {
                log(&format!("audio: title {}", title));
                set_title(gen_id, station as i32, &title);
            }
            if !demux.audio.is_empty() {
                let mut f = feed.lock().unwrap();
                if backlog_over(f.audio.len(), demux.audio.len()) {
                    failed = true;
                    reason = "the station sent audio faster than it can play".into();
                    break;
                }
                f.audio.extend_from_slice(&demux.audio);
                demux.audio.clear();
            }
        }
        let mut f = feed.lock().unwrap();
        f.done = true;
        f.failed = failed;
        f.reason = reason;
        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);
    }
}

#[repr(C, packed(1))]
struct MpegLayer3WaveFormat {
    wfx: WAVEFORMATEX,
    wID: u16,
    fdwFlags: u32,
    nBlockSize: u16,
    nFramesPerBlock: u16,
    nCodecDelay: u16,
}

struct Decoder {
    mft: IMFTransform,
    info: MFT_OUTPUT_STREAM_INFO,
    out_rate: u32,
    out_channels: u32,
    ts: i64,
}

unsafe fn open_decoder(first: &Frame) -> Option<Decoder> {
    let codec = first.codec;
    let subtype = if codec == Codec::Mp3 {
        MFAudioFormat_MP3
    } else {
        MFAudioFormat_AAC
    };
    let in_info = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Audio,
        guidSubtype: subtype,
    };
    let mut acts: *mut Option<IMFActivate> = null_mut();
    let mut count = 0u32;
    MFTEnumEx(
        MFT_CATEGORY_AUDIO_DECODER,
        MFT_ENUM_FLAG_SYNCMFT,
        Some(&in_info),
        None,
        &mut acts,
        &mut count,
    )
    .ok()?;
    let mut items: Vec<IMFActivate> = Vec::new();
    if !acts.is_null() {
        for i in 0..count as usize {
            let item = std::ptr::read(acts.add(i));
            if let Some(a) = item {
                items.push(a);
            }
        }
        CoTaskMemFree(Some(acts as *const c_void));
    }
    let act = items.first()?.clone();
    let mft: IMFTransform = act.ActivateObject().ok()?;

    let input = MFCreateMediaType().ok()?;
    let hr = if codec == Codec::Mp3 {
        let wf = MpegLayer3WaveFormat {
            wfx: WAVEFORMATEX {
                wFormatTag: 0x0055,
                nChannels: first.channels as u16,
                nSamplesPerSec: first.rate,
                nAvgBytesPerSec: (first.len as u32) * first.rate / 1152,
                nBlockAlign: 1,
                wBitsPerSample: 0,
                cbSize: 12,
            },
            wID: 1,
            fdwFlags: 2,
            nBlockSize: first.len as u16,
            nFramesPerBlock: 1,
            nCodecDelay: 1393,
        };
        MFInitMediaTypeFromWaveFormatEx(
            &input,
            &wf.wfx as *const WAVEFORMATEX,
            std::mem::size_of::<MpegLayer3WaveFormat>() as u32,
        )
    } else {
        let mut r = input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio);
        if r.is_ok() {
            r = input.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC);
        }
        if r.is_ok() {
            r = input.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, first.rate);
        }
        if r.is_ok() {
            r = input.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, first.channels);
        }
        if r.is_ok() {
            r = input.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16);
        }
        if r.is_ok() {
            r = input.SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, 1);
        }
        let asc = (2u32 << 11)
            | (((first.sf_index & 0xF) as u32) << 7)
            | (((first.channel_cfg & 0xF) as u32) << 3);
        let mut ud = [0u8; 14];
        ud[0] = 1;
        ud[2] = 0x2A;
        ud[12] = (asc >> 8) as u8;
        ud[13] = (asc & 0xFF) as u8;
        if r.is_ok() {
            r = input.SetBlob(&MF_MT_USER_DATA, &ud);
        }
        r
    };
    if hr.is_err() || mft.SetInputType(0, &input, 0).is_err() {
        return None;
    }
    let mut out_rate = 0u32;
    let mut out_channels = 0u32;
    let mut chosen: Option<IMFMediaType> = None;
    for i in 0.. {
        let Ok(t) = mft.GetOutputAvailableType(0, i) else {
            break;
        };
        let sub = t.GetGUID(&MF_MT_SUBTYPE).ok()?;
        let bits = t.GetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE).unwrap_or(0);
        let rc = t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(0);
        let rr = t.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).unwrap_or(0);
        let exact = codec == Codec::Mp3 && rr == first.rate && rc == first.channels;
        if sub == MFAudioFormat_PCM && bits == 16 && (exact || codec == Codec::Aac) {
            out_rate = rr;
            out_channels = rc;
            chosen = Some(t);
            break;
        }
    }
    let chosen = chosen?;
    if mft.SetOutputType(0, &chosen, 0).is_err() {
        return None;
    }
    let info = mft.GetOutputStreamInfo(0).ok()?;
    let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
    let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
    Some(Decoder {
        mft,
        info,
        out_rate,
        out_channels,
        ts: 0,
    })
}

impl Decoder {
    unsafe fn drain(&mut self, pcm: &mut VecDeque<u8>) -> bool {
        let out_size = if self.info.cbSize != 0 {
            self.info.cbSize
        } else {
            65536
        };
        loop {
            let Ok(sample) = MFCreateSample() else {
                return false;
            };
            let Ok(buffer) = MFCreateMemoryBuffer(out_size) else {
                return false;
            };
            let _ = sample.AddBuffer(&buffer);
            let mut ob = MFT_OUTPUT_DATA_BUFFER {
                pSample: ManuallyDrop::new(Some(sample.clone())),
                ..Default::default()
            };
            let mut status = 0u32;
            let res = self
                .mft
                .ProcessOutput(0, std::slice::from_mut(&mut ob), &mut status);
            let out_sample = ManuallyDrop::take(&mut ob.pSample);
            if let Some(ev) = ManuallyDrop::take(&mut ob.pEvents) {
                drop(ev);
            }
            if let Err(e) = res {
                if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT {
                    drop(out_sample);
                    return true;
                }
                drop(out_sample);
                return false;
            }
            let produced = out_sample.unwrap_or(sample);
            if let Ok(pb) = produced.ConvertToContiguousBuffer() {
                let mut p: *mut u8 = null_mut();
                let mut len = 0u32;
                if pb.Lock(&mut p, None, Some(&mut len)).is_ok() {
                    if !p.is_null() && len > 0 {
                        let slice = std::slice::from_raw_parts(p, len as usize);
                        pcm.extend(slice.iter().copied());
                    }
                    let _ = pb.Unlock();
                }
            }
        }
    }

    unsafe fn decode(
        &mut self,
        data: &[u8],
        rate: u32,
        samples: u32,
        pcm: &mut VecDeque<u8>,
    ) -> bool {
        let Ok(sample) = MFCreateSample() else {
            return false;
        };
        let Ok(buffer) = MFCreateMemoryBuffer(data.len() as u32) else {
            return false;
        };
        let mut dst: *mut u8 = null_mut();
        if buffer.Lock(&mut dst, None, None).is_err() || dst.is_null() {
            return false;
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), dst, data.len());
        let _ = buffer.Unlock();
        let _ = buffer.SetCurrentLength(data.len() as u32);
        let _ = sample.AddBuffer(&buffer);
        let _ = sample.SetSampleTime(self.ts);
        let dur = (samples as i64) * 10_000_000i64 / (rate as i64);
        let _ = sample.SetSampleDuration(dur);
        self.ts += dur;
        let mut hr = self.mft.ProcessInput(0, &sample, 0);
        if let Err(e) = &hr
            && e.code() == MF_E_NOTACCEPTING
        {
            if !self.drain(pcm) {
                return false;
            }
            hr = self.mft.ProcessInput(0, &sample, 0);
        }
        if hr.is_err() {
            return false;
        }
        self.drain(pcm)
    }
}

struct Sink {
    client: IAudioClient,
    render: IAudioRenderClient,
    frames: u32,
    block: u16,
}

unsafe fn open_sink(rate: u32, channels: u32) -> Option<Sink> {
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let dev = en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
    let client: IAudioClient = dev.Activate(CLSCTX_ALL, None).ok()?;
    let block = (channels * 2) as u16;
    let wf = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: channels as u16,
        nSamplesPerSec: rate,
        nAvgBytesPerSec: rate * block as u32,
        nBlockAlign: block,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    client
        .Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            10_000_000,
            0,
            &wf,
            None,
        )
        .ok()?;
    let frames = client.GetBufferSize().ok()?;
    let render: IAudioRenderClient = client.GetService().ok()?;
    client.Start().ok()?;
    Some(Sink {
        client,
        render,
        frames,
        block,
    })
}

impl Sink {
    unsafe fn pump(
        &self,
        pcm: &mut VecDeque<u8>,
        last_underrun_log: &mut std::time::Instant,
    ) -> bool {
        loop {
            let Ok(pad) = self.client.GetCurrentPadding() else {
                return false;
            };
            let avail = self.frames.saturating_sub(pad);
            let block = self.block as usize;
            let queued = (pcm.len() / block) as u32;
            let write_frames = queued.min(avail);
            if write_frames == 0 {
                if avail >= self.frames && last_underrun_log.elapsed() > Duration::from_secs(1) {
                    *last_underrun_log = std::time::Instant::now();
                    log(&format!(
                        "audio: device underrun device empty pcm={}",
                        pcm.len()
                    ));
                }
                return true;
            }
            let Ok(ptr) = self.render.GetBuffer(write_frames) else {
                return false;
            };
            let bytes = write_frames as usize * block;
            if !ptr.is_null() {
                let amp = volume_amplitude(G_VOLUME.load(Ordering::Relaxed));
                for i in 0..bytes / 2 {
                    let lo = pcm.pop_front().unwrap_or(0) as u16;
                    let hi = pcm.pop_front().unwrap_or(0) as u16;
                    let s = i16::from_le_bytes([lo as u8, hi as u8]);
                    let scaled = (s as f64 * amp) as i32;
                    let out = (scaled.clamp(-32768, 32767) as i16).to_le_bytes();
                    *ptr.add(i * 2) = out[0];
                    *ptr.add(i * 2 + 1) = out[1];
                }
            } else {
                for _ in 0..bytes {
                    pcm.pop_front();
                }
            }
            let _ = self.render.ReleaseBuffer(write_frames, 0);
        }
    }
    unsafe fn pause(&self) -> bool {
        let _ = self.client.Stop();
        self.client.Reset().is_ok()
    }
    unsafe fn resume(&self) -> bool {
        self.client.Start().is_ok()
    }
}

struct Outcome {
    attempt: crate::appcore::Attempt,
    played: bool,
    reason: String,
}

fn sleep_interruptible(ms: i64, gen_id: u64) -> bool {
    let end = std::time::Instant::now() + Duration::from_millis(ms.max(0) as u64);
    while std::time::Instant::now() < end {
        if G_GEN.load(Ordering::Relaxed) != gen_id {
            return false;
        }
        thread::sleep(Duration::from_millis(10));
    }
    G_GEN.load(Ordering::Relaxed) == gen_id
}

fn attempt_station(station: u32, url: &str, gen_id: u64) -> Outcome {
    use crate::appcore::Attempt;
    unsafe {
        let (session, conn, req, metaint) = match open_station(station, url) {
            Ok(v) => v,
            Err(reason) => {
                log(&format!(
                    "audio: connect failed station={} reason={}",
                    station, reason
                ));
                return Outcome {
                    attempt: Attempt::Refused,
                    played: false,
                    reason,
                };
            }
        };
        let feed = Arc::new(Mutex::new(Feed::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let feed_reader = feed.clone();
        let stop_reader = stop.clone();
        let req_v = req as usize;
        let session_v = session as usize;
        let conn_v = conn as usize;
        let reader = thread::spawn(move || {
            reader_loop(
                station,
                gen_id,
                req_v as *mut c_void,
                session_v as *mut c_void,
                conn_v as *mut c_void,
                metaint,
                feed_reader,
                stop_reader,
            )
        });

        let mut audio_buf: Vec<u8> = Vec::new();
        let mut decoder: Option<Decoder> = None;
        let mut sink: Option<Sink> = None;
        let mut pcm: VecDeque<u8> = VecDeque::new();
        let mut playing = false;
        let mut was_paused = false;
        let mut resync = false;
        let mut stall_since: Option<std::time::Instant> = None;
        let mut last_underrun_log = std::time::Instant::now() - Duration::from_secs(2);
        let mut outcome = Outcome {
            attempt: Attempt::Dropped,
            played: false,
            reason: String::new(),
        };

        loop {
            if G_GEN.load(Ordering::Relaxed) != gen_id {
                outcome.attempt = Attempt::Stopped;
                break;
            }
            let (done, feed_failed, feed_reason) = {
                let mut f = feed.lock().unwrap();
                if !f.audio.is_empty() {
                    if backlog_over(audio_buf.len(), f.audio.len()) {
                        outcome.attempt = if playing {
                            Attempt::Dropped
                        } else {
                            Attempt::Refused
                        };
                        outcome.reason = "the station sent audio faster than it can play".into();
                        break;
                    }
                    audio_buf.extend_from_slice(&f.audio);
                    f.audio.clear();
                }
                (f.done, f.failed, f.reason.clone())
            };
            let paused = G_PAUSED.load(Ordering::Relaxed);
            if paused != was_paused {
                if let Some(sk) = sink.as_ref() {
                    let ok = if paused { sk.pause() } else { sk.resume() };
                    if !ok {
                        outcome.attempt = Attempt::Dropped;
                        outcome.reason = if paused {
                            "the sound device stopped taking audio".into()
                        } else {
                            "the sound device could not be resumed".into()
                        };
                        break;
                    }
                    log(if paused {
                        "audio: paused"
                    } else {
                        "audio: resumed"
                    });
                }
                was_paused = paused;
                if paused {
                    resync = true;
                }
            }
            if paused {
                pcm.clear();
                audio_buf.clear();
                if done {
                    if feed_failed {
                        outcome.attempt = if playing {
                            Attempt::Dropped
                        } else {
                            Attempt::Refused
                        };
                        outcome.reason = feed_reason;
                    }
                    break;
                }
                thread::sleep(Duration::from_millis(10));
                continue;
            }

            if decoder.is_none() {
                let mut scan = 0usize;
                let mut found: Option<Frame> = None;
                while scan + 4 <= audio_buf.len() {
                    if let Some(frame) = parse_audio_frame(&audio_buf[scan..]) {
                        if scan + frame.len <= audio_buf.len() {
                            found = Some(frame);
                        }
                        break;
                    }
                    scan += 1;
                }
                if let Some(frame) = found {
                    if let Some(dec) = open_decoder(&frame) {
                        log(&format!(
                            "audio: decoder ok codec={:?} in={}/{} out={}/{}",
                            frame.codec, frame.rate, frame.channels, dec.out_rate, dec.out_channels
                        ));
                        if let Some(sk) = open_sink(dec.out_rate, dec.out_channels) {
                            log(&format!("audio: sink open frames={}", sk.frames));
                            decoder = Some(dec);
                            sink = Some(sk);
                            audio_buf.drain(0..scan);
                            playing = true;
                            emit(AudioEvent::Playing(gen_id, station as i32));
                            log("audio: event playing");
                        } else {
                            outcome.attempt = Attempt::Refused;
                            outcome.reason = "the sound device could not be opened".into();
                            break;
                        }
                    } else {
                        outcome.attempt = if playing {
                            Attempt::Dropped
                        } else {
                            Attempt::Refused
                        };
                        outcome.reason = crate::appcore::unsupported_message().into();
                        break;
                    }
                } else if audio_buf.len() > 32768 {
                    outcome.attempt = Attempt::Refused;
                    outcome.reason = crate::appcore::unsupported_message().into();
                    break;
                }
            }
            if resync && decoder.is_some() && audio_buf.len() >= 8 {
                if let Some((at, _)) = crate::appcore::find_synced_frame(&audio_buf) {
                    log(&format!("audio: resynced at={} of={}", at, audio_buf.len()));
                    if at > 0 {
                        audio_buf.drain(0..at);
                    }
                    resync = false;
                } else {
                    if last_underrun_log.elapsed() > Duration::from_secs(1) {
                        last_underrun_log = std::time::Instant::now();
                        log(&format!(
                            "audio: waiting for frame sync buf={}",
                            audio_buf.len()
                        ));
                    }
                    if audio_buf.len() > 32768 {
                        let keep = audio_buf.len() - 8192;
                        audio_buf.drain(0..keep);
                    }
                }
            }
            if let Some(dec) = decoder.as_mut() {
                if !resync {
                    let cap = (dec.out_rate as usize) * (dec.out_channels as usize) * 2 * 2;
                    let mut decode_failed = false;
                    loop {
                        if pcm.len() >= cap {
                            break;
                        }
                        let Some(frame) = parse_audio_frame(&audio_buf) else {
                            break;
                        };
                        if audio_buf.len() < frame.len {
                            break;
                        }
                        let Some(data) = audio_buf.get(..frame.len) else {
                            break;
                        };
                        let samples = if frame.codec == Codec::Mp3 {
                            1152
                        } else {
                            1024
                        };
                        if !dec.decode(data, frame.rate, samples, &mut pcm) {
                            decode_failed = true;
                            break;
                        }
                        audio_buf.drain(0..frame.len);
                    }
                    if decode_failed {
                        outcome.attempt = if playing {
                            Attempt::Dropped
                        } else {
                            Attempt::Refused
                        };
                        outcome.reason = if playing {
                            "the stream stopped sending audio this decoder can read".into()
                        } else {
                            crate::appcore::unsupported_message().into()
                        };
                        break;
                    }
                }
                if let Some(sk) = sink.as_ref() {
                    let pad = sk.client.GetCurrentPadding().unwrap_or(0);
                    if pad >= sk.frames && !pcm.is_empty() {
                        let started = *stall_since.get_or_insert_with(std::time::Instant::now);
                        if started.elapsed() > Duration::from_secs(5) {
                            outcome.attempt = Attempt::Dropped;
                            outcome.reason = "the sound device stopped taking audio".into();
                            break;
                        }
                    } else {
                        stall_since = None;
                    }
                    if !sk.pump(&mut pcm, &mut last_underrun_log) {
                        outcome.attempt = Attempt::Dropped;
                        outcome.reason = "the sound device stopped taking audio".into();
                        break;
                    }
                }
            }
            if feed_failed {
                outcome.attempt = if playing {
                    Attempt::Dropped
                } else {
                    Attempt::Refused
                };
                outcome.reason = if !playing && feed_reason == "the stream ended" {
                    "the station stopped sending audio".into()
                } else {
                    feed_reason
                };
                break;
            }
            if done {
                outcome.attempt = if playing {
                    Attempt::Dropped
                } else {
                    Attempt::Refused
                };
                outcome.reason = if playing {
                    "the stream ended".into()
                } else {
                    "the station stopped sending audio".into()
                };
                break;
            }
            if !playing {
                thread::sleep(Duration::from_millis(5));
            } else {
                thread::sleep(Duration::from_millis(2));
            }
        }
        // Stop output before waiting for a blocked reader to time out.
        if let Some(sk) = sink.as_ref() {
            let _ = sk.client.Stop();
        }
        drop(decoder);
        drop(sink);
        stop.store(true, Ordering::Relaxed);
        let _ = reader.join();
        outcome.played = playing;
        if outcome.attempt != Attempt::Stopped && outcome.reason.is_empty() {
            outcome.attempt = if playing {
                Attempt::Dropped
            } else {
                Attempt::Refused
            };
            outcome.reason = if playing {
                "the stream ended".into()
            } else {
                "the station stopped sending audio".into()
            };
        }
        log(&format!(
            "audio: attempt end result={:?} played={} reason={}",
            outcome.attempt, outcome.played, outcome.reason
        ));
        outcome
    }
}

fn worker(station: u32, url: String, gen_id: u64) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if MFStartup(MF_VERSION, MFSTARTUP_LITE).is_err() {
            emit(AudioEvent::Failed(
                gen_id,
                station as i32,
                "the sound decoder could not start".into(),
            ));
            return;
        }
        let mut waits_used: u32 = 0;
        loop {
            if G_GEN.load(Ordering::Relaxed) != gen_id {
                break;
            }
            let res = attempt_station(station, &url, gen_id);
            if res.attempt == crate::appcore::Attempt::Stopped
                || G_GEN.load(Ordering::Relaxed) != gen_id
            {
                break;
            }
            if res.played {
                waits_used = 0;
            }
            let reason = if res.reason.is_empty() {
                "the station could not be played".to_string()
            } else {
                res.reason.clone()
            };
            if res.attempt == crate::appcore::Attempt::Refused && waits_used == 0 {
                log(&format!(
                    "audio: failed station={} reason={}",
                    station, reason
                ));
                emit(AudioEvent::Failed(gen_id, station as i32, reason));
                break;
            }
            let mut backoff = crate::appcore::Backoff::default();
            let mut ignored = 0i64;
            for _ in 0..waits_used {
                backoff.next(&mut ignored);
            }
            let mut wait_ms = 0i64;
            if !backoff.next(&mut wait_ms) {
                log(&format!(
                    "audio: gave up station={} reason={}",
                    station, reason
                ));
                emit(AudioEvent::Failed(gen_id, station as i32, reason));
                break;
            }
            waits_used += 1;
            let attempt_no = waits_used as i32;
            let seconds = (wait_ms / 1000) as i32;
            log(&format!(
                "audio: retry wait={}ms attempt={}",
                wait_ms, attempt_no
            ));
            emit(AudioEvent::Reconnecting(
                gen_id,
                station as i32,
                attempt_no,
                seconds,
            ));
            if !sleep_interruptible(wait_ms, gen_id) {
                break;
            }
        }
        let _ = MFShutdown();
        CoUninitialize();
        log("audio: worker done");
    }
}

static WORKER: Mutex<Option<thread::JoinHandle<()>>> = Mutex::new(None);

pub fn stop() {
    G_GEN.fetch_add(1, Ordering::Relaxed);
    let handle = WORKER.lock().ok().and_then(|mut slot| slot.take());
    if let Some(handle) = handle {
        let _ = handle.join();
    }
}

pub fn active() -> bool {
    match WORKER.lock() {
        Ok(slot) => slot.as_ref().map(|h| !h.is_finished()).unwrap_or(false),
        Err(_) => false,
    }
}

pub fn play_station(station: u32) {
    let Some(st) = station_at(station as i32) else {
        return;
    };
    let url = st.url;
    stop();
    let gen_id = G_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    let handle = thread::spawn(move || worker(station, url, gen_id));
    if let Ok(mut slot) = WORKER.lock() {
        *slot = Some(handle);
    }
}

// Decode fixture frames through the streaming Media Foundation decoder, for tests.
#[cfg(test)]
pub(crate) unsafe fn decode_frames_for_test(data: &[u8]) -> Result<(u32, u32, usize), String> {
    let Some(first) = parse_audio_frame(data) else {
        return Err("the fixture has no audio frame".into());
    };
    let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
    if MFStartup(MF_VERSION, MFSTARTUP_LITE).is_err() {
        if com {
            CoUninitialize();
        }
        return Err("the fixture could not be decoded".into());
    }
    let result = (|| -> Result<(u32, u32, usize), String> {
        let mut dec =
            open_decoder(&first).ok_or_else(|| "the decoder could not open".to_string())?;
        let mut pcm: VecDeque<u8> = VecDeque::new();
        let mut pos = 0usize;
        while pos + 4 <= data.len() {
            let Some(frame) = parse_audio_frame(&data[pos..]) else {
                break;
            };
            if frame.codec != first.codec || pos + frame.len > data.len() {
                break;
            }
            let samples = if frame.codec == Codec::Mp3 {
                1152
            } else {
                1024
            };
            if !dec.decode(&data[pos..pos + frame.len], frame.rate, samples, &mut pcm) {
                break;
            }
            pos += frame.len;
        }
        let out = (dec.out_rate, dec.out_channels, pcm.len());
        drop(dec);
        Ok(out)
    })();
    let _ = MFShutdown();
    if com {
        CoUninitialize();
    }
    result
}

// Decode one fixture file through the Windows Source Reader, for tests.
#[cfg(test)]
pub unsafe fn decode_file_for_test(path: &str) -> Result<(u32, u32, usize), String> {
    let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
    if MFStartup(MF_VERSION, MFSTARTUP_LITE).is_err() {
        if com {
            CoUninitialize();
        }
        return Err("the fixture could not be decoded".into());
    }
    let result = (|| -> Result<(u32, u32, usize), String> {
        let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
        let reader = MFCreateSourceReaderFromURL(PCWSTR(wide.as_ptr()), None)
            .map_err(|_| "the fixture could not be opened".to_string())?;
        {
            let pcm_type =
                MFCreateMediaType().map_err(|_| "the fixture could not be decoded".to_string())?;
            pcm_type
                .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
                .map_err(|_| "the fixture could not be decoded".to_string())?;
            pcm_type
                .SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)
                .map_err(|_| "the fixture could not be decoded".to_string())?;
            let stream = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
            reader
                .SetCurrentMediaType(stream, None, &pcm_type)
                .map_err(|_| "the fixture could not be decoded".to_string())?;
        }
        let mut rate = 0u32;
        let mut ch = 0u32;
        {
            let stream = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
            if let Ok(out) = reader.GetCurrentMediaType(stream) {
                rate = out.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).unwrap_or(0);
                ch = out.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(0);
            }
        }
        let mut bytes = 0usize;
        for _ in 0..2000 {
            let mut flags = 0u32;
            let mut sample: Option<IMFSample> = None;
            let stream = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
            if reader
                .ReadSample(stream, 0, None, Some(&mut flags), None, Some(&mut sample))
                .is_err()
            {
                break;
            }
            if let Some(sample) = sample
                && let Ok(buf) = sample.ConvertToContiguousBuffer()
                && let Ok(len) = buf.GetCurrentLength()
            {
                bytes += len as usize;
            }
            if flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
                break;
            }
        }
        drop(reader);
        if bytes == 0 {
            Err(crate::appcore::unsupported_message().into())
        } else {
            Ok((rate, ch, bytes))
        }
    })();
    let _ = MFShutdown();
    if com {
        CoUninitialize();
    }
    result
}
