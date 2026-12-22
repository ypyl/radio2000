#![cfg_attr(not(test), windows_subsystem = "windows")]
#![allow(static_mut_refs, non_snake_case, unsafe_op_in_unsafe_fn, dead_code)]

mod accessibility;
mod appcore;
mod audio;
mod log;
mod render;
mod stations;

#[cfg(test)]
mod tests;

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use appcore::*;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW, HDC,
    HMONITOR, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, ReleaseDC, ScreenToClient,
    SelectObject,
};
use windows_sys::Win32::Graphics::GdiPlus::{GdiplusShutdown, GdiplusStartup, GdiplusStartupInput};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, GetDpiForSystem,
    MDT_EFFECTIVE_DPI, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_TRAY: u32 = WM_APP + 1;
pub(crate) const WM_ACCESS: u32 = WM_APP + 6;
pub(crate) const WM_ACCESS_FOCUS: u32 = WM_APP + 7;
pub(crate) const WM_ACCESS_VOLUME: u32 = WM_APP + 8;
const WM_STATIONS: u32 = WM_APP + 9;
const TIMER_POLL: usize = 1;
const TIMER_READOUT: usize = 2;
const S_OK_ACTIVATE: u32 = 0;
const WA_INACTIVE: u32 = 0;

type FetchResult = (bool, Result<Vec<Station>, String>);
static FETCH_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static FETCH_RESULT: Mutex<Option<FetchResult>> = Mutex::new(None);

static mut MODEL: AppModel = AppModel {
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
    focus_control: 0,
    renew_state: RenewState::Idle,
    renew_until_ms: 0,
};
static mut LAYOUT: Layout = Layout {
    width: 340.0,
    height: 420.0,
    header_height: 120.0,
    row_height: 44.0,
    scroll: 0.0,
    scrollbar: 10.0,
    station_count: 0,
};
static mut G_HWND: HWND = std::ptr::null_mut();
static mut G_MEMDC: HDC = std::ptr::null_mut();
static mut G_DIB: *mut c_void = std::ptr::null_mut();
static mut G_BITS: *mut u32 = std::ptr::null_mut();
static mut G_PX_W: i32 = 0;
static mut G_PX_H: i32 = 0;
static mut G_ORIGIN: POINT = POINT { x: 0, y: 0 };
static mut G_VISIBLE: bool = false;
static mut G_SHOWN_AT: u64 = 0;
static mut G_TRAY_ADDED: bool = false;
static mut G_NID: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
static mut G_STATE_PATH: String = String::new();
static mut G_DRAGGING_VOLUME: bool = false;

fn now_ms() -> u64 {
    unsafe { GetTickCount64() }
}

fn style_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn free_bitmap() {
    unsafe {
        if !G_MEMDC.is_null() {
            DeleteDC(G_MEMDC);
            G_MEMDC = std::ptr::null_mut();
        }
        if !G_DIB.is_null() {
            DeleteObject(G_DIB);
            G_DIB = std::ptr::null_mut();
        }
        G_BITS = std::ptr::null_mut();
        G_PX_W = 0;
        G_PX_H = 0;
    }
}

fn ensure_bitmap() -> bool {
    unsafe {
        if !G_BITS.is_null() {
            return true;
        }
        G_PX_W = LAYOUT.width.round() as i32;
        G_PX_H = LAYOUT.height.round() as i32;
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = G_PX_W;
        bmi.bmiHeader.biHeight = -G_PX_H;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        let screen = GetDC(std::ptr::null_mut());
        G_MEMDC = CreateCompatibleDC(screen);
        ReleaseDC(std::ptr::null_mut(), screen);
        let mut bits: *mut c_void = std::ptr::null_mut();
        G_DIB = CreateDIBSection(
            G_MEMDC,
            &bmi,
            DIB_RGB_COLORS,
            &mut bits,
            std::ptr::null_mut(),
            0,
        );
        if G_DIB.is_null() || bits.is_null() {
            free_bitmap();
            return false;
        }
        SelectObject(G_MEMDC, G_DIB);
        G_BITS = bits as *mut u32;
        true
    }
}

fn redraw() {
    unsafe {
        accessibility::publish(&MODEL, &LAYOUT, G_ORIGIN.x, G_ORIGIN.y);
        if !G_VISIBLE || G_HWND.is_null() {
            return;
        }
        if !ensure_bitmap() {
            return;
        }
        render::render_popup(&MODEL, now_ms(), &LAYOUT, G_BITS, G_PX_W, G_PX_H);
        let dst = G_ORIGIN;
        let src = POINT { x: 0, y: 0 };
        let size = SIZE {
            cx: G_PX_W,
            cy: G_PX_H,
        };
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        UpdateLayeredWindow(
            G_HWND,
            std::ptr::null_mut(),
            &dst,
            &size,
            G_MEMDC,
            &src,
            0,
            &blend,
            ULW_ALPHA,
        );
    }
}

pub(crate) fn set_tip(slot: &mut [u16], text: &str) {
    slot.fill(0);
    let max = slot.len().saturating_sub(1);
    for (out, ch) in slot.iter_mut().take(max).zip(text.encode_utf16()) {
        *out = ch;
    }
}

fn update_tray() {
    unsafe {
        if !G_TRAY_ADDED {
            return;
        }
        let tip = if MODEL.playing >= 0 && MODEL.playback != Playback::Failed {
            app_tooltip(&station_name(MODEL.playing), &MODEL.track, true)
        } else {
            "radio2000".to_string()
        };
        set_tip(&mut G_NID.szTip, &tip);
        G_NID.uFlags = NIF_TIP | NIF_SHOWTIP;
        Shell_NotifyIconW(NIM_MODIFY, &G_NID);
    }
}

fn save_state_now() {
    unsafe {
        if G_STATE_PATH.is_empty() {
            return;
        }
        let st = State {
            station: MODEL.remembered,
            volume: MODEL.volume,
        };
        save_state(&G_STATE_PATH, &st);
    }
}

fn play_station(index: i32) {
    unsafe {
        if !(0..station_count()).contains(&index) {
            return;
        }
        MODEL.start_station(index);
        log::log_line(&format!(
            "command play station={} {}",
            index,
            station_name(index)
        ));
        save_state_now();
        G_PAUSED.store(false, Ordering::Relaxed);
        G_VOLUME.store(MODEL.volume, Ordering::Relaxed);
        audio::play_station(index as u32);
        if !G_HWND.is_null() {
            SetTimer(G_HWND, TIMER_POLL, 50, None);
        }
        update_tray();
        redraw();
    }
}

fn toggle_playing_station() {
    unsafe {
        if MODEL.playing < 0 {
            if MODEL.remembered >= 0 {
                play_station(MODEL.remembered);
            }
            return;
        }
        match MODEL.playback {
            Playback::Playing => {
                log::log_line(&format!("command pause station={}", MODEL.playing));
                MODEL.pause();
                G_PAUSED.store(true, Ordering::Relaxed);
            }
            Playback::Paused => {
                log::log_line(&format!("command resume station={}", MODEL.playing));
                MODEL.resume();
                G_PAUSED.store(false, Ordering::Relaxed);
            }
            Playback::Failed | Playback::Idle => {
                play_station(MODEL.playing);
                return;
            }
            _ => return,
        }
        update_tray();
        redraw();
    }
}

fn toggle_station(index: i32) {
    unsafe {
        if index == MODEL.playing
            && (MODEL.playback == Playback::Playing || MODEL.playback == Playback::Paused)
        {
            toggle_playing_station();
        } else {
            play_station(index);
        }
    }
}

fn set_volume_value(value: i32, save: bool) {
    unsafe {
        let v = value.clamp(0, 100);
        if v != MODEL.volume {
            log::log_line(&format!("command volume={} (was {})", v, MODEL.volume));
        }
        MODEL.set_volume(v, now_ms());
        G_VOLUME.store(v, Ordering::Relaxed);
        if save {
            save_state_now();
        }
        if !G_HWND.is_null() {
            SetTimer(G_HWND, TIMER_READOUT, 50, None);
        }
        redraw();
    }
}

fn adjust_volume(delta: i32) {
    unsafe {
        set_volume_value(adjusted_volume(MODEL.volume, delta), true);
    }
}

fn hide_popup() {
    unsafe {
        if !G_VISIBLE {
            return;
        }
        if G_DRAGGING_VOLUME {
            G_DRAGGING_VOLUME = false;
            if GetCapture() == G_HWND {
                ReleaseCapture();
            }
        }
        G_VISIBLE = false;
        log::log_line("panel hide");
        if !G_HWND.is_null() {
            KillTimer(G_HWND, TIMER_READOUT);
            ShowWindow(G_HWND, SW_HIDE);
        }
        free_bitmap();
    }
}

fn dpi_scale() -> f32 {
    unsafe { GetDpiForSystem() as f32 / 96.0 }
}

unsafe fn popup_dpi_for_point(pt: POINT) -> u32 {
    let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY);
    let (mut dx, mut dy) = (96u32, 96u32);
    if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) < 0 {
        dx = 96;
    }
    if dx == 0 { 96 } else { dx }
}

fn show_popup() {
    unsafe {
        if G_VISIBLE || G_HWND.is_null() {
            return;
        }
        let mut anchor = POINT::default();
        let mut rc = RECT::default();
        let id = NOTIFYICONIDENTIFIER {
            cbSize: std::mem::size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: G_HWND,
            uID: 1,
            guidItem: windows_sys::core::GUID::from_u128(0),
        };
        let have_tray = Shell_NotifyIconGetRect(&id, &mut rc) >= 0;
        if have_tray {
            anchor = POINT {
                x: (rc.left + rc.right) / 2,
                y: (rc.top + rc.bottom) / 2,
            };
        } else {
            GetCursorPos(&mut anchor);
            rc = RECT {
                left: anchor.x - 8,
                top: anchor.y - 8,
                right: anchor.x + 8,
                bottom: anchor.y + 8,
            };
        }
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        let mon: HMONITOR = MonitorFromPoint(anchor, MONITOR_DEFAULTTOPRIMARY);
        GetMonitorInfoW(mon, &mut mi);
        let work = IntRect {
            left: mi.rcWork.left,
            top: mi.rcWork.top,
            right: mi.rcWork.right,
            bottom: mi.rcWork.bottom,
        };
        let tray_rect = IntRect {
            left: rc.left,
            top: rc.top,
            right: rc.right,
            bottom: rc.bottom,
        };
        let edge = if mi.rcWork.bottom < mi.rcMonitor.bottom {
            TrayEdge::Bottom
        } else if mi.rcWork.top > mi.rcMonitor.top {
            TrayEdge::Top
        } else if mi.rcWork.left > mi.rcMonitor.left {
            TrayEdge::Left
        } else if mi.rcWork.right < mi.rcMonitor.right {
            TrayEdge::Right
        } else {
            TrayEdge::Bottom
        };
        let dpi = popup_dpi_for_point(anchor);
        let scale = dpi as f32 / 96.0;
        LAYOUT = make_layout(scale);
        LAYOUT.clamp_scroll();
        let px = LAYOUT.width.round() as i32;
        let py = LAYOUT.height.round() as i32;
        let (x, y) = place_popup(px, py, work, tray_rect, edge);
        G_ORIGIN = POINT { x, y };
        log::log_line(&format!(
            "panel show x={} y={} w={} h={} dpi={} station={} playback={}",
            x, y, px, py, dpi, MODEL.playing, MODEL.playback as i32
        ));
        SetWindowPos(
            G_HWND,
            HWND_TOPMOST,
            x,
            y,
            px,
            py,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        G_VISIBLE = true;
        G_SHOWN_AT = now_ms();
        redraw();
        ShowWindow(G_HWND, SW_SHOW);
        SetForegroundWindow(G_HWND);
        SetFocus(G_HWND);
        if MODEL.volume_readout
            || matches!(MODEL.renew_state, RenewState::Updated | RenewState::Failed)
        {
            SetTimer(G_HWND, TIMER_READOUT, 50, None);
        }
    }
}

fn show_tray_menu() {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        AppendMenuW(menu, MF_STRING, 1, style_wide("Play/Pause").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, 2, style_wide("Quit").as_ptr());
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(G_HWND);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            G_HWND,
            std::ptr::null(),
        );
        DestroyMenu(menu);
        PostMessageW(G_HWND, WM_NULL, 0, 0);
        if cmd == 1 {
            toggle_playing_station();
        } else if cmd == 2 {
            DestroyWindow(G_HWND);
        }
    }
}

unsafe fn activate_control(control: i32) {
    if control == close_control() {
        hide_popup();
    } else if control == renew_control() {
        request_renew();
    } else if control == centre_control() {
        toggle_playing_station();
    } else if (0..station_count()).contains(&control) {
        toggle_station(control);
    }
}

unsafe fn move_focus(delta: i32, absolute: bool) {
    let n = station_count();
    let f = MODEL.focus_control;
    if absolute {
        MODEL.focus_control = delta.clamp(0, control_count() - 1);
    } else if f == centre_control() {
        MODEL.focus_control = if delta > 0 { 0 } else { n - 1 };
    } else if (0..n).contains(&f) {
        let mut next = f + delta;
        if next < 0 {
            next = 0;
        }
        if next >= n {
            next = n - 1;
        }
        MODEL.focus_control = next;
    } else {
        return;
    }
    if MODEL.focus_control >= 0 && MODEL.focus_control < n {
        LAYOUT.ensure_row_visible(MODEL.focus_control);
    }
    redraw();
}

unsafe fn poll_audio() {
    let current_gen = audio::G_GEN.load(Ordering::Relaxed);
    for ev in audio::take_events() {
        match ev {
            audio::AudioEvent::Playing(generation, st) if generation == current_gen => {
                log::log_line(&format!("audio event playing station={}", st));
                MODEL.mark_playing();
                update_tray();
                redraw();
            }
            audio::AudioEvent::Title(generation, st, title) if generation == current_gen => {
                log::log_line(&format!("audio event title station={} title={}", st, title));
                MODEL.set_title(&title);
                update_tray();
                redraw();
            }
            audio::AudioEvent::Reconnecting(generation, st, attempt, seconds)
                if generation == current_gen =>
            {
                log::log_line(&format!(
                    "audio event reconnecting station={} attempt={} seconds={}",
                    st, attempt, seconds
                ));
                MODEL.mark_reconnecting(attempt, seconds);
                update_tray();
                redraw();
            }
            audio::AudioEvent::Failed(generation, st, reason) if generation == current_gen => {
                log::log_line(&format!(
                    "audio event failed station={} reason={}",
                    st, reason
                ));
                MODEL.stop_for_failure(&reason);
                update_tray();
                redraw();
            }
            _ => {}
        }
    }
    if !audio::active() && !G_HWND.is_null() {
        KillTimer(G_HWND, TIMER_POLL);
    }
}

fn claim_fetch() -> bool {
    !FETCH_IN_FLIGHT.swap(true, Ordering::SeqCst)
}

unsafe fn spawn_station_fetch(startup: bool) {
    if !claim_fetch() {
        return;
    }
    if !MODEL.begin_renew() {
        FETCH_IN_FLIGHT.store(false, Ordering::SeqCst);
        return;
    }
    log::log_line(if startup {
        "stations: startup fetch"
    } else {
        "stations: renew fetch"
    });
    redraw();
    let hwnd = G_HWND as isize;
    std::thread::spawn(move || {
        let result = stations::fetch_station_list(stations::station_list_url())
            .map(|entries| stations::resolve_list(&entries));
        if let Ok(mut slot) = FETCH_RESULT.lock() {
            *slot = Some((startup, result));
        }
        if hwnd != 0 {
            PostMessageW(hwnd as HWND, WM_STATIONS, 0, 0);
        }
    });
}

unsafe fn request_renew() {
    if FETCH_IN_FLIGHT.load(Ordering::SeqCst) || MODEL.renew_state == RenewState::Renewing {
        return;
    }
    log::log_line("command renew station list");
    spawn_station_fetch(false);
}

unsafe fn finish_station_fetch() {
    let item = FETCH_RESULT.lock().ok().and_then(|mut slot| slot.take());
    let Some((startup, result)) = item else {
        return;
    };
    FETCH_IN_FLIGHT.store(false, Ordering::SeqCst);
    match result {
        Ok(new_stations) => {
            let old = stations();
            let stop_audio = MODEL.reconcile_after_list_change(&old, &new_stations);
            replace_stations(new_stations.clone());
            if stop_audio {
                audio::stop();
                log::log_line("stations: playing station removed, playback stopped");
            }
            let entries: Vec<(String, String)> = new_stations
                .iter()
                .map(|s| (s.name.clone(), s.url.clone()))
                .collect();
            let saved = stations::save_cached_station_list(&stations::cache_path(), &entries);
            log::log_line(&format!(
                "stations: updated count={} cache={}",
                new_stations.len(),
                if saved { 1 } else { 0 }
            ));
            let scale = if LAYOUT.width > 0.0 {
                LAYOUT.width / 340.0
            } else {
                dpi_scale()
            };
            let scroll = LAYOUT.scroll;
            let mut new_layout = make_layout(scale);
            new_layout.scroll = scroll.min(new_layout.max_scroll());
            LAYOUT = new_layout;
            if MODEL.focus_control >= 0 && MODEL.focus_control < station_count() {
                LAYOUT.ensure_row_visible(MODEL.focus_control);
            }
            MODEL.finish_renew(true, now_ms(), startup);
            save_state_now();
            update_tray();
            redraw();
            if !G_HWND.is_null() {
                SetTimer(G_HWND, TIMER_READOUT, 50, None);
            }
        }
        Err(reason) => {
            log::log_line(&format!("stations: fetch failed reason={}", reason));
            MODEL.finish_renew(false, now_ms(), startup);
            redraw();
            if !G_HWND.is_null() && !startup {
                SetTimer(G_HWND, TIMER_READOUT, 50, None);
            }
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_STATIONS => {
            finish_station_fetch();
            0
        }
        WM_TRAY => {
            let mouse = (lp & 0xffff) as u32;
            log::log_line(&format!("tray event={}", mouse));
            if mouse == WM_LBUTTONUP || mouse == 0x0400 {
                if G_VISIBLE {
                    hide_popup();
                } else {
                    show_popup();
                }
            } else if mouse == WM_RBUTTONUP || mouse == WM_CONTEXTMENU {
                show_tray_menu();
            }
            0
        }
        WM_ACCESS => {
            activate_control(wp as i32);
            0
        }
        WM_ACCESS_FOCUS => {
            move_focus(wp as i32, true);
            0
        }
        WM_ACCESS_VOLUME => {
            set_volume_value(wp as i32, true);
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lp & 0xffff) as i16 as f32;
            let y = ((lp >> 16) & 0xffff) as i16 as f32;
            if hit_test(&LAYOUT, x, y) == volume_control() {
                log::log_line("volume drag start");
                G_DRAGGING_VOLUME = true;
                MODEL.focus_control = volume_control();
                SetCapture(hwnd);
                let v = LAYOUT.volume_at(x, y);
                if v >= 0 {
                    set_volume_value(v, false);
                } else {
                    redraw();
                }
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_MOUSEMOVE => {
            if G_DRAGGING_VOLUME {
                let x = (lp & 0xffff) as i16 as f32;
                let y = ((lp >> 16) & 0xffff) as i16 as f32;
                let v = LAYOUT.volume_at(x, y);
                if v >= 0 {
                    set_volume_value(v, false);
                }
            }
            0
        }
        WM_CAPTURECHANGED => {
            if G_DRAGGING_VOLUME && (lp as HWND) != hwnd {
                G_DRAGGING_VOLUME = false;
                save_state_now();
            }
            0
        }
        WM_LBUTTONUP => {
            let x = (lp & 0xffff) as i16 as f32;
            let y = ((lp >> 16) & 0xffff) as i16 as f32;
            if G_DRAGGING_VOLUME {
                G_DRAGGING_VOLUME = false;
                if GetCapture() == hwnd {
                    ReleaseCapture();
                }
                let v = LAYOUT.volume_at(x, y);
                if v >= 0 {
                    set_volume_value(v, true);
                } else {
                    save_state_now();
                }
                log::log_line(&format!("volume drag end={}", MODEL.volume));
                return 0;
            }
            let hit = hit_test(&LAYOUT, x, y);
            if hit >= 0 {
                log::log_line(&format!("click control={}", hit));
                MODEL.focus_control = hit;
                if hit < station_count() {
                    LAYOUT.ensure_row_visible(hit);
                }
                redraw();
                activate_control(hit);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp >> 16) & 0xffff) as i16 as i32;
            let mut pt = POINT {
                x: (lp & 0xffff) as i16 as i32,
                y: ((lp >> 16) & 0xffff) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut pt);
            if (pt.y as f32) < LAYOUT.header_height {
                if delta != 0 {
                    adjust_volume(if delta > 0 { 5 } else { -5 });
                }
            } else if delta != 0 {
                let notches = delta / 120;
                LAYOUT.scroll -= notches as f32 * LAYOUT.row_height * 3.0;
                LAYOUT.clamp_scroll();
                redraw();
            }
            0
        }
        WM_KEYDOWN => {
            log::log_line(&format!("key vk=0x{:02X}", wp));
            match wp as u16 {
                0x1B => hide_popup(),
                0x09 => {
                    let n = station_count();
                    let first = (LAYOUT.scroll / LAYOUT.row_height) as i32;
                    MODEL.focus_control = next_tab_control(MODEL.focus_control, n, first);
                    if MODEL.focus_control >= 0 && MODEL.focus_control < n {
                        LAYOUT.ensure_row_visible(MODEL.focus_control);
                    }
                    redraw();
                }
                0x26 => {
                    if MODEL.focus_control == volume_control() {
                        adjust_volume(5);
                    } else {
                        move_focus(-1, false);
                    }
                }
                0x28 => {
                    if MODEL.focus_control == volume_control() {
                        adjust_volume(-5);
                    } else {
                        move_focus(1, false);
                    }
                }
                0x27 => {
                    if MODEL.focus_control == volume_control() {
                        adjust_volume(5);
                    }
                }
                0x25 => {
                    if MODEL.focus_control == volume_control() {
                        adjust_volume(-5);
                    }
                }
                0x24 => {
                    if MODEL.focus_control == volume_control() {
                        set_volume_value(100, true);
                    } else if MODEL.focus_control >= 0 && MODEL.focus_control < station_count() {
                        MODEL.focus_control = 0;
                        LAYOUT.ensure_row_visible(0);
                        redraw();
                    }
                }
                0x23 => {
                    if MODEL.focus_control == volume_control() {
                        set_volume_value(0, true);
                    } else if MODEL.focus_control >= 0 && MODEL.focus_control < station_count() {
                        let last = station_count() - 1;
                        MODEL.focus_control = last;
                        LAYOUT.ensure_row_visible(last);
                        redraw();
                    }
                }
                0x0D | 0x20 => activate_control(MODEL.focus_control),
                0xBB | 0x6B => adjust_volume(5),
                0xBD | 0x6D => adjust_volume(-5),
                _ => {}
            }
            0
        }
        WM_SETCURSOR => {
            if (lp & 0xffff) as u32 == HTCLIENT {
                let arrow = LoadCursorW(std::ptr::null_mut(), IDC_ARROW);
                let hand = LoadCursorW(std::ptr::null_mut(), IDC_HAND);
                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                ScreenToClient(hwnd, &mut pt);
                let hit = hit_test(&LAYOUT, pt.x as f32, pt.y as f32);
                SetCursor(if hit >= 0 { hand } else { arrow });
                return 1;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_GETOBJECT => accessibility::handle_get_object(hwnd, wp, lp),
        WM_TIMER => {
            if wp == TIMER_POLL {
                poll_audio();
            } else if wp == TIMER_READOUT {
                MODEL.clear_expired_readout(now_ms());
                if !MODEL.volume_readout
                    && !matches!(MODEL.renew_state, RenewState::Updated | RenewState::Failed)
                    && !G_HWND.is_null()
                {
                    KillTimer(G_HWND, TIMER_READOUT);
                }
                redraw();
            }
            0
        }
        WM_ACTIVATE => {
            if (wp & 0xffff) as u32 == WA_INACTIVE
                && G_VISIBLE
                && now_ms().saturating_sub(G_SHOWN_AT) > 800
            {
                hide_popup();
            }
            0
        }
        WM_DESTROY => {
            log::log_line("quit requested");
            audio::stop();
            if !G_HWND.is_null() {
                KillTimer(G_HWND, TIMER_POLL);
                KillTimer(G_HWND, TIMER_READOUT);
            }
            if G_TRAY_ADDED {
                G_NID.uFlags = 0;
                Shell_NotifyIconW(NIM_DELETE, &G_NID);
                G_TRAY_ADDED = false;
            }
            free_bitmap();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        log::log_open();
        log::log_line("app start");
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        let mut token = 0usize;
        GdiplusStartup(&mut token, &input, std::ptr::null_mut());

        let cache_path = stations::cache_path();
        let loaded = stations::load_startup_stations(&cache_path);
        log::log_line(&format!(
            "stations: startup count={} cache={}",
            loaded.len(),
            if cache_path.is_empty() {
                ""
            } else {
                &cache_path
            }
        ));
        replace_stations(loaded);

        let state_path = state_path();
        let saved = load_state(&state_path);
        log::log_line(&format!(
            "state path={} remembered={} volume={}",
            state_path, saved.station, saved.volume
        ));
        G_STATE_PATH = state_path;
        MODEL = AppModel::default();
        MODEL.remembered = saved.station;
        MODEL.volume = saved.volume;
        MODEL.playing = -1;
        MODEL.playback = Playback::Idle;
        MODEL.focus_control = centre_control();
        G_VOLUME.store(saved.volume, Ordering::Relaxed);
        LAYOUT = make_layout(dpi_scale());

        let class_name = style_wide("Radio2000TrayPopup");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: GetModuleHandleW(std::ptr::null()),
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);
        let title = style_wide("radio2000");
        G_HWND = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            (340.0 * dpi_scale()) as i32,
            (420.0 * dpi_scale()) as i32,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        if G_HWND.is_null() {
            return;
        }

        let hinst = GetModuleHandleW(std::ptr::null());
        let icon = {
            let h = LoadImageW(
                hinst,
                101 as *const u16,
                IMAGE_ICON,
                0,
                0,
                LR_DEFAULTSIZE | LR_SHARED,
            );
            if h.is_null() {
                LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
            } else {
                h
            }
        };
        G_NID.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        G_NID.hWnd = G_HWND;
        G_NID.uID = 1;
        G_NID.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
        G_NID.uCallbackMessage = WM_TRAY;
        G_NID.hIcon = icon;
        set_tip(&mut G_NID.szTip, "radio2000");
        G_TRAY_ADDED = Shell_NotifyIconW(NIM_ADD, &G_NID) != 0;
        log::log_line(&format!("tray add={}", if G_TRAY_ADDED { 1 } else { 0 }));

        accessibility::publish(&MODEL, &LAYOUT, G_ORIGIN.x, G_ORIGIN.y);
        accessibility::init(G_HWND);
        spawn_station_fetch(true);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = S_OK_ACTIVATE;
        audio::stop();
        log::log_line("app exit");
        log::log_close();
        GdiplusShutdown(token);
    }
}
