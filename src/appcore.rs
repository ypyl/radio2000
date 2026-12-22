use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{OnceLock, RwLock};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motif {
    Disc,
    Sun,
    Rings,
    Bars,
    Dunes,
    Peaks,
    Grid,
    Rays,
    Bands,
    Wave,
    Blocks,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Left,
    Right,
    Bottom,
}

#[derive(Clone)]
pub struct Station {
    pub name: String,
    pub url: String,
    pub from: u32,
    pub to: u32,
    pub accent: u32,
    pub ink: u32,
    pub angle: f32,
    pub motif: Motif,
    pub place: Place,
    pub weight: f32,
}

struct CuratedCover {
    url: &'static str,
    from: u32,
    to: u32,
    accent: u32,
    ink: u32,
    angle: f32,
    motif: Motif,
    place: Place,
    weight: f32,
}

fn parse_motif(s: &str) -> Option<Motif> {
    Some(match s {
        "Disc" => Motif::Disc,
        "Sun" => Motif::Sun,
        "Rings" => Motif::Rings,
        "Bars" => Motif::Bars,
        "Dunes" => Motif::Dunes,
        "Peaks" => Motif::Peaks,
        "Grid" => Motif::Grid,
        "Rays" => Motif::Rays,
        "Bands" => Motif::Bands,
        "Wave" => Motif::Wave,
        "Blocks" => Motif::Blocks,
        _ => return None,
    })
}

fn parse_place(s: &str) -> Option<Place> {
    Some(match s {
        "TopLeft" => Place::TopLeft,
        "TopRight" => Place::TopRight,
        "BottomLeft" => Place::BottomLeft,
        "BottomRight" => Place::BottomRight,
        "Left" => Place::Left,
        "Right" => Place::Right,
        "Bottom" => Place::Bottom,
        _ => return None,
    })
}

fn parse_curated_covers(text: &'static str) -> Vec<CuratedCover> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&'static str> = line.split('|').map(str::trim).collect();
        if parts.len() != 9 {
            continue;
        }
        let Ok(from) = u32::from_str_radix(parts[1], 16) else {
            continue;
        };
        let Ok(to) = u32::from_str_radix(parts[2], 16) else {
            continue;
        };
        let Ok(accent) = u32::from_str_radix(parts[3], 16) else {
            continue;
        };
        let Ok(ink) = u32::from_str_radix(parts[4], 16) else {
            continue;
        };
        let Ok(angle) = parts[5].parse::<f32>() else {
            continue;
        };
        let Some(motif) = parse_motif(parts[6]) else {
            continue;
        };
        let Some(place) = parse_place(parts[7]) else {
            continue;
        };
        let Ok(weight) = parts[8].parse::<f32>() else {
            continue;
        };
        out.push(CuratedCover {
            url: parts[0],
            from,
            to,
            accent,
            ink,
            angle,
            motif,
            place,
            weight,
        });
    }
    out
}

fn curated_covers() -> Vec<CuratedCover> {
    parse_curated_covers(include_str!("../covers.txt"))
}

pub fn curated_cover_count() -> usize {
    curated_covers().len()
}

pub fn builtin_station_list() -> Vec<Station> {
    let entries = crate::stations::parse_station_list(include_str!("../stations.txt").as_bytes())
        .unwrap_or_default();
    resolve_stations(&entries)
}

fn fnv_hash(url: &str, seed: u32) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in url.bytes().chain(seed.to_le_bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn hsl_rgb(h: f32, s: f32, l: f32) -> u32 {
    let h = h.rem_euclid(360.0) / 360.0;
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue = |t: f32| -> f32 {
        let t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    let r = (hue(h + 1.0 / 3.0) * 255.0).round().clamp(0.0, 255.0) as u32;
    let g = (hue(h) * 255.0).round().clamp(0.0, 255.0) as u32;
    let b = (hue(h - 1.0 / 3.0) * 255.0).round().clamp(0.0, 255.0) as u32;
    0xFF000000 | (r << 16) | (g << 8) | b
}

fn generated_cover_worst(st: &Station, recede: f32) -> f64 {
    const LIST_SURFACE: u32 = 0xFF0B0D14;
    let surface = |c: u32| {
        if recede > 0.0 {
            mix_colour(c, LIST_SURFACE, recede)
        } else {
            c
        }
    };
    let from = surface(st.from);
    let to = surface(st.to);
    let accent = surface(st.accent);
    let mid = mix_colour(from, to, 0.5);
    let mut worst = 99.0f64;
    for base in [from, to, mid] {
        worst = worst.min(contrast_ratio(st.ink, base));
        worst = worst.min(contrast_ratio(st.ink, mix_colour(base, accent, st.weight)));
    }
    worst
}

fn derive_station(name: &str, url: &str, used: &[(u32, u32, u32)]) -> Station {
    const MOTIFS: [Motif; 11] = [
        Motif::Disc,
        Motif::Sun,
        Motif::Rings,
        Motif::Bars,
        Motif::Dunes,
        Motif::Peaks,
        Motif::Grid,
        Motif::Rays,
        Motif::Bands,
        Motif::Wave,
        Motif::Blocks,
    ];
    const PLACES: [Place; 7] = [
        Place::TopLeft,
        Place::TopRight,
        Place::BottomLeft,
        Place::BottomRight,
        Place::Left,
        Place::Right,
        Place::Bottom,
    ];
    for seed in 0..1000u32 {
        let h = fnv_hash(url, seed);
        let hue = (h % 360) as f32;
        let from_l = 0.12 + ((h >> 8) % 8) as f32 * 0.008;
        let to_l = 0.22 + ((h >> 12) % 10) as f32 * 0.008;
        let accent_l = 0.34 + ((h >> 16) % 12) as f32 * 0.01;
        let sat = 0.45 + ((h >> 20) % 25) as f32 * 0.01;
        let from = hsl_rgb(hue, sat, from_l);
        let to = hsl_rgb(hue + 25.0, sat, to_l);
        let accent = hsl_rgb(hue + 150.0, 0.65, accent_l);
        let st = Station {
            name: name.to_string(),
            url: url.to_string(),
            from,
            to,
            accent,
            ink: 0xFFFFFFFF,
            angle: 180.0 + ((h >> 24) % 40) as f32,
            motif: MOTIFS[((h >> 32) % 11) as usize],
            place: PLACES[((h >> 36) % 7) as usize],
            weight: 0.30 + ((h >> 40) % 12) as f32 * 0.01,
        };
        if used
            .iter()
            .any(|(f, t, a)| *f == st.from && *t == st.to && *a == st.accent)
        {
            continue;
        }
        if generated_cover_worst(&st, 0.0) < 4.5 || generated_cover_worst(&st, 0.16) < 4.5 {
            continue;
        }
        return st;
    }
    Station {
        name: name.to_string(),
        url: url.to_string(),
        from: 0xFF101820,
        to: 0xFF203040,
        accent: 0xFF8FB0C8,
        ink: 0xFFFFFFFF,
        angle: 195.0,
        motif: Motif::Rings,
        place: Place::Right,
        weight: 0.36,
    }
}

pub fn resolve_stations(entries: &[(String, String)]) -> Vec<Station> {
    let covers = curated_covers();
    let mut used: Vec<(u32, u32, u32)> = covers.iter().map(|c| (c.from, c.to, c.accent)).collect();
    let mut out = Vec::with_capacity(entries.len());
    for (name, url) in entries {
        if let Some(c) = covers.iter().find(|c| c.url == url.as_str()) {
            out.push(Station {
                name: name.clone(),
                url: url.clone(),
                from: c.from,
                to: c.to,
                accent: c.accent,
                ink: c.ink,
                angle: c.angle,
                motif: c.motif,
                place: c.place,
                weight: c.weight,
            });
        } else {
            let st = derive_station(name, url, &used);
            used.push((st.from, st.to, st.accent));
            out.push(st);
        }
    }
    out
}

static STATION_LIST: OnceLock<RwLock<Vec<Station>>> = OnceLock::new();

fn list_cell() -> &'static RwLock<Vec<Station>> {
    STATION_LIST.get_or_init(|| RwLock::new(builtin_station_list()))
}

pub fn stations() -> Vec<Station> {
    list_cell().read().unwrap().clone()
}
pub fn station_at(index: i32) -> Option<Station> {
    if index < 0 {
        return None;
    }
    list_cell().read().unwrap().get(index as usize).cloned()
}
pub fn station_name(index: i32) -> String {
    station_at(index).map(|s| s.name).unwrap_or_default()
}
pub fn station_count() -> i32 {
    list_cell().read().unwrap().len() as i32
}
pub fn replace_stations(list: Vec<Station>) {
    *list_cell().write().unwrap() = list;
}
pub fn station_by_url(url: &str) -> i32 {
    list_cell()
        .read()
        .unwrap()
        .iter()
        .position(|s| s.url == url)
        .map(|i| i as i32)
        .unwrap_or(-1)
}
pub fn centre_control() -> i32 {
    station_count()
}
pub fn volume_control() -> i32 {
    station_count() + 1
}
pub fn renew_control() -> i32 {
    station_count() + 2
}
pub fn close_control() -> i32 {
    station_count() + 3
}
pub fn control_count() -> i32 {
    station_count() + 4
}
pub fn next_tab_control(control: i32, n: i32, first_visible: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    if control == n {
        first_visible.clamp(0, n - 1)
    } else if (0..n).contains(&control) {
        n + 1
    } else if control == n + 1 {
        n + 2
    } else if control == n + 2 {
        n + 3
    } else {
        n
    }
}
pub fn station_colour(st: &Station, square_index: i32) -> u32 {
    if square_index & 1 != 0 {
        st.to
    } else {
        st.from
    }
}
pub fn rgb(r: u32, g: u32, b: u32, a: u32) -> u32 {
    ((a & 0xff) << 24) | ((r & 0xff) << 16) | ((g & 0xff) << 8) | (b & 0xff)
}

// Global audio controls shared with the audio worker.
pub static G_VOLUME: AtomicI32 = AtomicI32::new(100);
pub static G_PAUSED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Playback {
    Idle,
    Playing,
    Paused,
    Reconnecting,
    Failed,
}

#[derive(Clone)]
pub struct State {
    pub station: i32,
    pub volume: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RenewState {
    Idle,
    Renewing,
    Updated,
    Failed,
}

#[derive(Clone)]
pub struct AppModel {
    pub remembered: i32,
    pub playing: i32,
    pub playback: Playback,
    pub track: String,
    pub failure: String,
    pub retry_attempt: i32,
    pub retry_seconds: i32,
    pub volume: i32,
    pub volume_readout: bool,
    pub readout_until_ms: u64,
    pub hover: i32,
    pub focus_control: i32,
    pub renew_state: RenewState,
    pub renew_until_ms: u64,
}

impl Default for AppModel {
    fn default() -> Self {
        AppModel {
            remembered: -1,
            playing: -1,
            playback: Playback::Idle,
            track: String::new(),
            failure: String::new(),
            retry_attempt: 0,
            retry_seconds: 0,
            volume: 100,
            volume_readout: false,
            readout_until_ms: 0,
            hover: -1,
            focus_control: centre_control(),
            renew_state: RenewState::Idle,
            renew_until_ms: 0,
        }
    }
}

impl AppModel {
    pub fn start_station(&mut self, index: i32) {
        if !(0..station_count()).contains(&index) {
            return;
        }
        self.remembered = index;
        self.playing = index;
        self.playback = Playback::Playing;
        self.track.clear();
        self.failure.clear();
        self.retry_attempt = 0;
        self.retry_seconds = 0;
    }
    pub fn toggle_station(&mut self, index: i32) {
        if !(0..station_count()).contains(&index) {
            return;
        }
        if self.playing == index
            && (self.playback == Playback::Playing || self.playback == Playback::Paused)
        {
            if self.playback == Playback::Playing {
                self.pause();
            } else {
                self.resume();
            }
        } else {
            self.start_station(index);
        }
    }
    pub fn toggle_centre(&mut self) {
        if self.playing < 0 {
            return;
        }
        if self.playback == Playback::Playing {
            self.pause();
        } else if self.playback == Playback::Paused {
            self.resume();
        }
    }
    pub fn pause(&mut self) {
        if self.playback == Playback::Playing {
            self.playback = Playback::Paused;
        }
    }
    pub fn resume(&mut self) {
        if self.playback == Playback::Paused {
            self.playback = Playback::Playing;
        }
    }
    pub fn stop_for_failure(&mut self, why: &str) {
        if self.playing >= 0 {
            self.remembered = self.playing;
        }
        self.playing = -1;
        self.playback = Playback::Failed;
        self.failure = clean_text(why, 200);
        if self.failure.is_empty() {
            self.failure = "the station could not be played".into();
        }
        self.track.clear();
        self.retry_attempt = 0;
        self.retry_seconds = 0;
    }
    pub fn mark_reconnecting(&mut self, attempt: i32, seconds: i32) {
        if self.playing < 0 {
            return;
        }
        self.playback = Playback::Reconnecting;
        self.retry_attempt = attempt;
        self.retry_seconds = seconds;
    }
    pub fn mark_playing(&mut self) {
        if self.playing < 0 {
            return;
        }
        self.playback = Playback::Playing;
        self.failure.clear();
        self.retry_attempt = 0;
        self.retry_seconds = 0;
    }
    pub fn set_title(&mut self, raw: &str) {
        let cleaned = clean_text(raw, 200);
        if !cleaned.is_empty() {
            self.track = cleaned;
        }
    }
    pub fn set_volume(&mut self, value: i32, now_ms: u64) {
        self.volume = value.clamp(0, 100);
        self.volume_readout = true;
        self.readout_until_ms = now_ms + 1500;
        G_VOLUME.store(self.volume, Ordering::Relaxed);
    }
    pub fn clear_expired_readout(&mut self, now_ms: u64) {
        if self.volume_readout && now_ms >= self.readout_until_ms {
            self.volume_readout = false;
        }
        if matches!(self.renew_state, RenewState::Updated | RenewState::Failed)
            && now_ms >= self.renew_until_ms
        {
            self.renew_state = RenewState::Idle;
        }
    }
    pub fn has_volume_readout(&self, now_ms: u64) -> bool {
        self.volume_readout && now_ms < self.readout_until_ms
    }
    pub fn begin_renew(&mut self) -> bool {
        if self.renew_state == RenewState::Renewing {
            return false;
        }
        self.renew_state = RenewState::Renewing;
        self.renew_until_ms = 0;
        true
    }
    pub fn finish_renew(&mut self, ok: bool, now_ms: u64, startup: bool) {
        self.renew_state = if ok {
            RenewState::Updated
        } else if startup {
            RenewState::Idle
        } else {
            RenewState::Failed
        };
        self.renew_until_ms = now_ms + 2000;
    }
    pub fn renew_label(&self, now_ms: u64) -> &'static str {
        match self.renew_state {
            RenewState::Renewing => "Renewing",
            RenewState::Updated if now_ms < self.renew_until_ms => "Updated",
            RenewState::Failed if now_ms < self.renew_until_ms => "Failed",
            _ => "Renew",
        }
    }
    pub fn renew_status(&self, now_ms: u64) -> &'static str {
        match self.renew_state {
            RenewState::Renewing => "renewing",
            RenewState::Updated if now_ms < self.renew_until_ms => "updated",
            RenewState::Failed if now_ms < self.renew_until_ms => "failed",
            _ => "ready",
        }
    }
    pub fn reconcile_after_list_change(&mut self, old: &[Station], new: &[Station]) -> bool {
        let old_n = old.len() as i32;
        let new_n = new.len() as i32;
        let playing_url = if self.playing >= 0 {
            old.get(self.playing as usize).map(|s| s.url.clone())
        } else {
            None
        };
        let remembered_url = if self.remembered >= 0 {
            old.get(self.remembered as usize).map(|s| s.url.clone())
        } else {
            None
        };
        let focus_url = if self.focus_control >= 0 && self.focus_control < old_n {
            old.get(self.focus_control as usize).map(|s| s.url.clone())
        } else {
            None
        };
        let find = |url: &str| -> i32 {
            new.iter()
                .position(|s| s.url == url)
                .map(|i| i as i32)
                .unwrap_or(-1)
        };
        let mut stop_audio = false;
        match playing_url.as_deref().map(find) {
            Some(index) if index >= 0 => {
                self.playing = index;
                self.remembered = index;
            }
            Some(_) => {
                stop_audio = true;
                self.playing = -1;
                self.remembered = -1;
                self.playback = Playback::Idle;
                self.track.clear();
                self.failure.clear();
                self.retry_attempt = 0;
                self.retry_seconds = 0;
            }
            None => {
                self.playing = -1;
                self.remembered = remembered_url
                    .as_deref()
                    .map(find)
                    .filter(|i| *i >= 0)
                    .unwrap_or(-1);
            }
        }
        if self.playing >= 0 {
            self.remembered = self.playing;
        }
        self.focus_control = if let Some(url) = focus_url.as_deref() {
            let index = find(url);
            if index >= 0 { index } else { new_n }
        } else if self.focus_control == old_n {
            new_n
        } else if self.focus_control == old_n + 1 {
            new_n + 1
        } else if self.focus_control == old_n + 2 {
            new_n + 2
        } else if self.focus_control == old_n + 3 {
            new_n + 3
        } else {
            new_n
        };
        if !(0..(new_n + 4)).contains(&self.focus_control) {
            self.focus_control = new_n;
        }
        self.hover = -1;
        stop_audio
    }
    pub fn square_marked(&self, index: i32) -> bool {
        if index != self.playing || self.playing < 0 {
            return false;
        }
        self.playback == Playback::Playing
            || self.playback == Playback::Paused
            || self.playback == Playback::Reconnecting
    }
    pub fn square_playing(&self, index: i32) -> bool {
        index == self.playing && self.playback == Playback::Playing
    }
    pub fn subject_name(&self) -> String {
        self.subject_name_in(&stations())
    }
    pub fn subject_name_in(&self, list: &[Station]) -> String {
        let n = list.len() as i32;
        if self.hover >= 0 && self.hover < n {
            return list[self.hover as usize].name.clone();
        }
        if self.focus_control >= 0 && self.focus_control < n {
            return list[self.focus_control as usize].name.clone();
        }
        String::new()
    }
    pub fn centre_station(&self) -> String {
        self.centre_station_in(&stations())
    }
    pub fn centre_station_in(&self, list: &[Station]) -> String {
        let subject = self.subject_name_in(list);
        if !subject.is_empty() {
            return subject;
        }
        if self.playing >= 0
            && let Some(st) = list.get(self.playing as usize)
        {
            return st.name.clone();
        }
        if self.remembered >= 0
            && let Some(st) = list.get(self.remembered as usize)
        {
            return st.name.clone();
        }
        "Pick a station".into()
    }
    pub fn centre_track(&self) -> String {
        self.centre_track_in(&stations())
    }
    pub fn centre_track_in(&self, list: &[Station]) -> String {
        if !self.subject_name_in(list).is_empty() {
            return String::new();
        }
        if self.playing < 0 || self.playback == Playback::Failed {
            return String::new();
        }
        self.track.clone()
    }
    pub fn centre_status(&self, now_ms: u64) -> String {
        if self.has_volume_readout(now_ms) {
            return format_volume(self.volume);
        }
        if !self.subject_name().is_empty() {
            return "station".into();
        }
        match self.playback {
            Playback::Failed => self.failure.clone(),
            Playback::Reconnecting => reconnect_text(self.retry_attempt, self.retry_seconds),
            Playback::Paused => "paused".into(),
            Playback::Playing => "playing at live".into(),
            Playback::Idle => {
                if self.remembered >= 0 {
                    "click play to listen".into()
                } else {
                    "pick a station".into()
                }
            }
        }
    }
}

pub fn clean_text(raw: &str, limit: usize) -> String {
    let mut out = String::new();
    let mut pending = false;
    let mut count = 0usize;
    for ch in raw.chars() {
        let ch = if (ch as u32) < 0x20 || ch == '\u{7f}' {
            ' '
        } else {
            ch
        };
        if ch == ' ' || ch == '\t' || ch == '\r' || ch == '\n' || ch == '\u{a0}' {
            if !out.is_empty() {
                pending = true;
            }
            continue;
        }
        if pending {
            if count >= limit {
                break;
            }
            out.push(' ');
            count += 1;
            pending = false;
        }
        if count >= limit {
            break;
        }
        out.push(ch);
        count += 1;
    }
    out
}

pub fn reconnect_text(attempt: i32, seconds: i32) -> String {
    format!("reconnecting in {}s (attempt {})", seconds, attempt.max(0))
}
pub fn format_volume(volume: i32) -> String {
    format!("Volume {}%", volume.clamp(0, 100))
}
pub fn app_tooltip(station: &str, track: &str, playing: bool) -> String {
    if !playing || station.is_empty() {
        return "radio2000".into();
    }
    let s = clean_text(station, 200);
    let t = clean_text(track, 200);
    if s.is_empty() {
        return "radio2000".into();
    }
    if t.is_empty() {
        s
    } else {
        format!("{} - {}", s, t)
    }
}
pub fn volume_amplitude(volume: i32) -> f64 {
    let v = volume.clamp(0, 100);
    if v == 0 {
        return 0.0;
    }
    let span = (v - 1) as f64 / 99.0;
    0.0009 + (0.5 - 0.0009) * span * span
}
pub fn adjusted_volume(volume: i32, delta: i32) -> i32 {
    (volume + delta).clamp(0, 100)
}

pub fn state_path() -> String {
    if let Ok(appdata) = std::env::var("APPDATA")
        && !appdata.is_empty()
    {
        return format!("{}\\radio2000\\state.conf", appdata);
    }
    String::new()
}
pub fn parse_state(bytes: &str) -> State {
    let mut st = State {
        station: -1,
        volume: 100,
    };
    for line in bytes.split('\n') {
        let line = line.trim_end_matches('\r');
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k == "station" {
            st.station = station_by_url(v);
        } else if k == "volume" {
            match v.parse::<i32>() {
                Ok(n) if (0..=100).contains(&n) => st.volume = n,
                _ => {}
            }
        }
    }
    st
}
pub fn load_state(path: &str) -> State {
    use std::io::Read;
    let Ok(file) = std::fs::File::open(path) else {
        return State {
            station: -1,
            volume: 100,
        };
    };
    let mut bytes = Vec::new();
    if file.take(65536).read_to_end(&mut bytes).is_err() {
        return State {
            station: -1,
            volume: 100,
        };
    }
    parse_state(&String::from_utf8_lossy(&bytes))
}
pub fn state_bytes_for_test(st: &State) -> String {
    let mut text = String::new();
    if st.station >= 0
        && st.station < station_count()
        && let Some(station) = station_at(st.station)
    {
        text.push_str(&format!("station={}\n", station.url));
    }
    text.push_str(&format!("volume={}\n", st.volume.clamp(0, 100)));
    text
}
pub fn save_state(path: &str, st: &State) -> bool {
    use std::io::Write;
    if path.is_empty() {
        return false;
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text = state_bytes_for_test(st);
    let tmp = format!("{}.tmp", path);
    let Ok(mut file) = std::fs::File::create(&tmp) else {
        return false;
    };
    let ok = file.write_all(text.as_bytes()).is_ok() && file.sync_all().is_ok();
    drop(file);
    if !ok || std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    true
}

#[derive(Clone, Copy, Default)]
pub struct LayoutRect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl LayoutRect {
    pub fn width(&self) -> f32 {
        self.right - self.left
    }
    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

#[derive(Clone, Copy)]
pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub header_height: f32,
    pub row_height: f32,
    pub scroll: f32,
    pub scrollbar: f32,
    pub station_count: i32,
}
impl Layout {
    pub fn header(&self) -> LayoutRect {
        LayoutRect {
            left: 0.0,
            top: 0.0,
            right: self.width,
            bottom: self.header_height,
        }
    }
    pub fn list(&self) -> LayoutRect {
        LayoutRect {
            left: 0.0,
            top: self.header_height,
            right: self.width,
            bottom: self.height,
        }
    }
    pub fn content_height(&self) -> f32 {
        self.station_count as f32 * self.row_height
    }
    pub fn view_height(&self) -> f32 {
        self.height - self.header_height
    }
    pub fn max_scroll(&self) -> f32 {
        (self.content_height() - self.view_height()).max(0.0)
    }
    pub fn row_rect(&self, index: i32) -> LayoutRect {
        LayoutRect {
            left: 0.0,
            top: self.header_height + index as f32 * self.row_height - self.scroll,
            right: self.width - self.scrollbar,
            bottom: self.header_height + (index + 1) as f32 * self.row_height - self.scroll,
        }
    }
    pub fn visible_row_rect(&self, index: i32) -> LayoutRect {
        let mut r = self.row_rect(index);
        let l = self.list();
        r.top = r.top.max(l.top);
        r.bottom = r.bottom.min(l.bottom);
        if r.bottom <= r.top {
            LayoutRect::default()
        } else {
            r
        }
    }
    pub fn volume_dial(&self) -> LayoutRect {
        let scale = if self.width > 0.0 {
            self.width / 340.0
        } else {
            1.0
        };
        let size = 60.0 * scale;
        let right = self.width - 14.0 * scale;
        let top = (self.header_height - size) * 0.5;
        LayoutRect {
            left: right - size,
            top,
            right,
            bottom: top + size,
        }
    }
    pub fn close_button(&self) -> LayoutRect {
        let scale = if self.width > 0.0 {
            self.width / 340.0
        } else {
            1.0
        };
        let size = 12.0 * scale;
        let right = self.width - 2.0 * scale;
        let top = 2.0 * scale;
        LayoutRect {
            left: right - size,
            top,
            right,
            bottom: top + size,
        }
    }
    pub fn renew_button(&self) -> LayoutRect {
        let scale = if self.width > 0.0 {
            self.width / 340.0
        } else {
            1.0
        };
        let close = self.close_button();
        let size = 12.0 * scale;
        let right = close.left;
        LayoutRect {
            left: right - size,
            top: close.top,
            right,
            bottom: close.bottom,
        }
    }
    pub fn volume_at(&self, x: f32, y: f32) -> i32 {
        let d = self.volume_dial();
        let scale = if self.width > 0.0 {
            self.width / 340.0
        } else {
            1.0
        };
        let cx = (d.left + d.right) * 0.5;
        let cy = (d.top + d.bottom) * 0.5;
        let dx = x - cx;
        let dy = y - cy;
        if dx * dx + dy * dy < (6.0 * scale) * (6.0 * scale) {
            return -1;
        }
        let mut ang = dx.atan2(-dy) * 180.0 / std::f32::consts::PI;
        if ang < 0.0 {
            ang += 360.0;
        }
        ((ang / 360.0 * 100.0).round() as i32).clamp(0, 100)
    }
    pub fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.clamp(0.0, self.max_scroll());
    }
    pub fn ensure_row_visible(&mut self, index: i32) {
        if !(0..self.station_count).contains(&index) {
            return;
        }
        let top = index as f32 * self.row_height;
        let bottom = top + self.row_height;
        if top < self.scroll {
            self.scroll = top;
        } else if bottom > self.scroll + self.view_height() {
            self.scroll = bottom - self.view_height();
        }
        self.clamp_scroll();
    }
}
pub fn make_layout(scale: f32) -> Layout {
    let s = if scale > 0.0 { scale } else { 1.0 };
    Layout {
        width: 340.0 * s,
        height: 420.0 * s,
        header_height: 120.0 * s,
        row_height: 44.0 * s,
        scroll: 0.0,
        scrollbar: 10.0 * s,
        station_count: station_count(),
    }
}
pub fn hit_test(layout: &Layout, x: f32, y: f32) -> i32 {
    if x < 0.0 || y < 0.0 || x >= layout.width || y >= layout.height {
        return -1;
    }
    let n = layout.station_count;
    let d = layout.volume_dial();
    let cx = (d.left + d.right) * 0.5;
    let cy = (d.top + d.bottom) * 0.5;
    let radius = d.width() * 0.5;
    if (x - cx) * (x - cx) + (y - cy) * (y - cy) <= radius * radius {
        return n + 1;
    }
    if layout.renew_button().contains(x, y) {
        return n + 2;
    }
    if layout.close_button().contains(x, y) {
        return n + 3;
    }
    if y < layout.header_height {
        return n;
    }
    if x >= layout.width - layout.scrollbar {
        return -1;
    }
    let index = ((y - layout.header_height + layout.scroll) / layout.row_height) as i32;
    if !(0..n).contains(&index) {
        return -1;
    }
    index
}
pub fn mix_colour(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: i32| -> u32 {
        let x = ((a >> shift) & 0xff) as f32;
        let y = ((b >> shift) & 0xff) as f32;
        (x + (y - x) * t).round() as u32
    };
    0xFF000000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

// ---- colours, geometry placement, retry, ICY, frames ------------------------

pub fn luminance(argb: u32) -> f64 {
    fn lin(v: u32) -> f64 {
        let c = (v & 0xff) as f64 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * lin(argb >> 16) + 0.7152 * lin(argb >> 8) + 0.0722 * lin(argb)
}
pub fn contrast_ratio(a: u32, b: u32) -> f64 {
    let mut la = luminance(a);
    let mut lb = luminance(b);
    if la < lb {
        std::mem::swap(&mut la, &mut lb);
    }
    (la + 0.05) / (lb + 0.05)
}

#[derive(Clone, Copy)]
pub struct IntRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[derive(Clone, Copy)]
pub enum TrayEdge {
    Bottom,
    Top,
    Left,
    Right,
}
pub fn place_popup(
    width: i32,
    height: i32,
    work: IntRect,
    tray: IntRect,
    edge: TrayEdge,
) -> (i32, i32) {
    let gap = 8;
    let tray_cx = (tray.left + tray.right) / 2;
    let tray_cy = (tray.top + tray.bottom) / 2;
    let (mut x, mut y) = match edge {
        TrayEdge::Bottom => (tray_cx - width / 2, tray.top - height - gap),
        TrayEdge::Top => (tray_cx - width / 2, tray.bottom + gap),
        TrayEdge::Left => (tray.right + gap, tray_cy - height / 2),
        TrayEdge::Right => (tray.left - width - gap, tray_cy - height / 2),
    };
    let mut max_x = work.right - width - gap;
    let mut max_y = work.bottom - height - gap;
    let mut min_x = work.left + gap;
    let mut min_y = work.top + gap;
    if max_x < min_x {
        min_x = work.left;
        max_x = (work.left).max(work.right - width);
    }
    if max_y < min_y {
        min_y = work.top;
        max_y = (work.top).max(work.bottom - height);
    }
    x = x.clamp(min_x, max_x);
    y = y.clamp(min_y, max_y);
    (x, y)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Attempt {
    Dropped,
    Refused,
    Stopped,
}
pub struct Backoff {
    pub waits: u32,
    pub next_ms: i64,
}
impl Default for Backoff {
    fn default() -> Self {
        Backoff {
            waits: 0,
            next_ms: 1000,
        }
    }
}
impl Backoff {
    pub fn next(&mut self, wait_ms: &mut i64) -> bool {
        if self.waits >= 5 {
            return false;
        }
        *wait_ms = self.next_ms;
        self.next_ms *= 2;
        self.waits += 1;
        true
    }
}
pub struct ReconnectResult {
    pub attempts: i32,
    pub gave_up: bool,
    pub refused: bool,
}
pub fn run_reconnect<A: FnMut(i32) -> Attempt, W: FnMut(i64), S: Fn() -> bool>(
    mut attempt: A,
    mut wait: W,
    stopping: S,
) -> ReconnectResult {
    let mut result = ReconnectResult {
        attempts: 0,
        gave_up: false,
        refused: false,
    };
    let mut backoff = Backoff::default();
    loop {
        if stopping() {
            return result;
        }
        result.attempts += 1;
        let a = attempt(result.attempts);
        if a == Attempt::Stopped {
            return result;
        }
        if a == Attempt::Refused && backoff.waits == 0 {
            result.refused = true;
            return result;
        }
        let mut wait_ms = 0i64;
        if !backoff.next(&mut wait_ms) {
            result.gave_up = true;
            return result;
        }
        if stopping() {
            return result;
        }
        wait(wait_ms);
        if stopping() {
            return result;
        }
    }
}

pub fn unsupported_message() -> &'static str {
    "this build cannot play this stream's audio; it plays MP3 and AAC"
}
pub fn pcm_frames_to_write(available_frames: u32, pcm_bytes: usize, block_align: u32) -> u32 {
    if block_align == 0 {
        return 0;
    }
    let frames = (pcm_bytes / block_align as usize) as u32;
    frames.min(available_frames)
}

pub fn parse_metaint(headers: &str) -> usize {
    let low = headers.to_ascii_lowercase();
    let mut pos = 0usize;
    while let Some(rel) = low[pos..].find("icy-metaint") {
        let at = pos + rel;
        let start_ok = at == 0 || matches!(low.as_bytes()[at - 1], b'\n' | b'\r');
        let Some(colon_rel) = low[at + 11..].find(':') else {
            pos = at + 11;
            continue;
        };
        let colon = at + 11 + colon_rel;
        if !start_ok {
            pos = at + 11;
            continue;
        }
        let eol = low[colon..]
            .find('\n')
            .map(|x| colon + x)
            .unwrap_or(low.len());
        let val = low[colon + 1..eol].trim();
        let digits: String = val.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            return 0;
        }
        return match digits.parse::<usize>() {
            Ok(v) if v > 0 && v <= 65535 => v,
            _ => 0,
        };
    }
    0
}
pub fn decode_legacy_text(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    unsafe {
        let mut cp = windows_sys::Win32::Globalization::CP_UTF8;
        let mut flags = windows_sys::Win32::Globalization::MB_ERR_INVALID_CHARS;
        let mut n = windows_sys::Win32::Globalization::MultiByteToWideChar(
            cp,
            flags,
            bytes.as_ptr(),
            bytes.len() as i32,
            std::ptr::null_mut(),
            0,
        );
        if n <= 0 {
            cp = windows_sys::Win32::Globalization::CP_ACP;
            flags = 0;
            n = windows_sys::Win32::Globalization::MultiByteToWideChar(
                cp,
                flags,
                bytes.as_ptr(),
                bytes.len() as i32,
                std::ptr::null_mut(),
                0,
            );
        }
        if n <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; n as usize];
        windows_sys::Win32::Globalization::MultiByteToWideChar(
            cp,
            flags,
            bytes.as_ptr(),
            bytes.len() as i32,
            buf.as_mut_ptr(),
            n,
        );
        String::from_utf16_lossy(&buf)
    }
}

pub fn parse_stream_title_bytes(metadata: &[u8]) -> String {
    let end = metadata
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(metadata.len());
    let s = &metadata[..end];
    const NEEDLE: &[u8] = b"StreamTitle='";
    let Some(at) = s.windows(NEEDLE.len()).position(|w| w == NEEDLE) else {
        return String::new();
    };
    let rest = &s[at + NEEDLE.len()..];
    let close = rest
        .windows(2)
        .position(|w| w == b"';")
        .unwrap_or(rest.len());
    clean_text(&decode_legacy_text(&rest[..close]), 200)
}

pub fn parse_stream_title(metadata: &str) -> String {
    parse_stream_title_bytes(metadata.as_bytes())
}

#[derive(Default)]
pub struct IcyDemux {
    pub metaint: usize,
    pub left: usize,
    pub meta_left: usize,
    pub in_meta: bool,
    pub metadata: Vec<u8>,
    pub audio: Vec<u8>,
    pub titles: Vec<String>,
    pub malformed: bool,
}
impl IcyDemux {
    pub fn reset(&mut self, metaint_bytes: usize) {
        self.metaint = if metaint_bytes <= 65535 {
            metaint_bytes
        } else {
            0
        };
        self.left = self.metaint;
        self.meta_left = 0;
        self.in_meta = false;
        self.metadata.clear();
        self.audio.clear();
        self.titles.clear();
        self.malformed = false;
    }
    pub fn feed(&mut self, bytes: &[u8]) {
        let mut pos = 0usize;
        while pos < bytes.len() && !self.malformed {
            if self.metaint == 0 {
                self.audio.extend_from_slice(&bytes[pos..]);
                return;
            }
            if self.in_meta {
                let take = self.meta_left.min(bytes.len() - pos);
                self.metadata.extend_from_slice(&bytes[pos..pos + take]);
                pos += take;
                self.meta_left -= take;
                if self.meta_left == 0 {
                    let title = parse_stream_title_bytes(&self.metadata);
                    if !title.is_empty() {
                        self.titles.push(title);
                    }
                    self.metadata.clear();
                    self.in_meta = false;
                    self.left = self.metaint;
                }
                continue;
            }
            if self.left == 0 {
                let n = bytes[pos] as usize;
                pos += 1;
                if n == 0 {
                    self.left = self.metaint;
                    continue;
                }
                self.meta_left = n * 16;
                if self.meta_left > 4080 {
                    self.malformed = true;
                    break;
                }
                self.in_meta = true;
                self.metadata.clear();
                continue;
            }
            let take = self.left.min(bytes.len() - pos);
            self.audio.extend_from_slice(&bytes[pos..pos + take]);
            pos += take;
            self.left -= take;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Codec {
    Mp3,
    Aac,
}
#[derive(Clone, Copy)]
pub struct Frame {
    pub codec: Codec,
    pub len: usize,
    pub rate: u32,
    pub channels: u32,
    pub sf_index: u8,
    pub channel_cfg: u8,
}
impl Default for Frame {
    fn default() -> Self {
        Frame {
            codec: Codec::Mp3,
            len: 0,
            rate: 0,
            channels: 0,
            sf_index: 0,
            channel_cfg: 0,
        }
    }
}
pub fn parse_audio_frame(p: &[u8]) -> Option<Frame> {
    if p.len() >= 7 && p[0] == 0xFF && (p[1] & 0xF6) == 0xF0 {
        const RATES: [u32; 13] = [
            96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350,
        ];
        let sf = (p[2] >> 2) & 0xF;
        let ch = ((p[2] & 1) << 2) | (p[3] >> 6);
        let len = (((p[3] & 3) as usize) << 11) | ((p[4] as usize) << 3) | ((p[5] >> 5) as usize);
        if (sf as usize) < RATES.len() && (1..=6).contains(&ch) && len >= 7 {
            return Some(Frame {
                codec: Codec::Aac,
                len,
                rate: RATES[sf as usize],
                channels: if ch == 1 { 1 } else { 2 },
                sf_index: sf,
                channel_cfg: ch,
            });
        }
    }
    if p.len() >= 4 && p[0] == 0xFF && (p[1] & 0xE0) == 0xE0 {
        let ver = (p[1] >> 3) & 3;
        let layer = (p[1] >> 1) & 3;
        let br_i = ((p[2] >> 4) & 0xF) as usize;
        let sr_i = ((p[2] >> 2) & 3) as usize;
        if ver != 1 && layer == 1 && br_i > 0 && br_i < 15 && sr_i < 3 {
            const BR1: [u32; 16] = [
                0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
            ];
            const BR2: [u32; 16] = [
                0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
            ];
            const SR1: [u32; 3] = [44100, 48000, 32000];
            const SR2: [u32; 3] = [22050, 24000, 16000];
            const SR25: [u32; 3] = [11025, 12000, 8000];
            let rate = match ver {
                3 => SR1[sr_i],
                2 => SR2[sr_i],
                _ => SR25[sr_i],
            };
            let bitrate = match ver {
                3 => BR1[br_i],
                _ => BR2[br_i],
            } * 1000;
            let pad = ((p[2] >> 1) & 1) as u32;
            let len = ((if ver == 3 { 144 } else { 72 }) * bitrate / rate + pad) as usize;
            if len >= 4 {
                return Some(Frame {
                    codec: Codec::Mp3,
                    len,
                    rate,
                    channels: if (p[3] >> 6) == 3 { 1 } else { 2 },
                    sf_index: 0,
                    channel_cfg: 0,
                });
            }
        }
    }
    None
}
pub fn find_synced_frame(buf: &[u8]) -> Option<(usize, Frame)> {
    let mut scan = 0usize;
    while scan + 4 <= buf.len() {
        if let Some(first) = parse_audio_frame(&buf[scan..]) {
            let next = scan + first.len;
            if next + 4 > buf.len() {
                return None;
            }
            if let Some(second) = parse_audio_frame(&buf[next..])
                && second.codec == first.codec
                && second.rate == first.rate
                && second.channels == first.channels
            {
                return Some((scan, first));
            }
        }
        scan += 1;
    }
    None
}
