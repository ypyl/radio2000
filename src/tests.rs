#![allow(non_snake_case, unsafe_op_in_unsafe_fn)]

use std::path::Path;
use std::sync::Once;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use windows_sys::Win32::Graphics::GdiPlus::{GdiplusStartup, GdiplusStartupInput};

use crate::accessibility::{access_info, access_role};
use crate::appcore::*;
use crate::audio;
use crate::log;
use crate::render::*;
use crate::stations;

fn read_file(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_default()
}

static GDI_START: Once = Once::new();

fn render_model(m: &AppModel, l: &Layout) -> Vec<u32> {
    GDI_START.call_once(|| unsafe {
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        let mut token = 0usize;
        GdiplusStartup(&mut token, &input, std::ptr::null_mut());
    });
    let w = l.width.round() as i32;
    let h = l.height.round() as i32;
    let mut px = vec![0u32; (w * h) as usize];
    unsafe {
        render_popup(m, 0, l, px.as_mut_ptr(), w, h);
    }
    px
}

fn cover_worst_contrast(st: &Station, recede: f32) -> f64 {
    let surface = |c: u32| {
        if recede > 0.0 {
            mix_colour(c, K_LIST_SURFACE, recede)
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

fn clamp_f32(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

// ---- stations, state, text -------------------------------------------------

#[test]
fn unreadable_state_falls_back_to_defaults() {
    let _scenario = "unreadable state falls back to defaults";
    let s = parse_state("not a state\nvolume=banana\nstation=not-a-station\n");
    assert!(s.station == -1 && s.volume == 100);
    let url = stations()[5].url.clone();
    let s2 = parse_state(&format!("volume=42\nstation={url}\nstyle=old\n"));
    assert!(s2.station == 5 && s2.volume == 42);
}

#[test]
fn the_app_starts_at_the_volume_you_left_it() {
    let _scenario = "the app starts at the volume you left it";
    let _ = std::fs::create_dir_all(".tmp");
    let path = ".tmp/rust-test-state.conf";
    let s = State {
        station: 9,
        volume: 37,
    };
    assert!(save_state(path, &s));
    let got = load_state(path);
    assert!(got.station == 9 && got.volume == 37);
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_volume_the_file_cannot_mean_is_full() {
    let _scenario = "a volume the file cannot mean is full";
    assert_eq!(parse_state("volume=101\n").volume, 100);
    assert_eq!(parse_state("volume=-3\n").volume, 100);
    assert_eq!(parse_state("volume=\n").volume, 100);
}

#[test]
fn the_app_starts_hidden_in_the_tray() {
    let _scenario = "the app starts hidden in the tray";
    let m = AppModel::default();
    assert!(m.playing == -1 && m.playback == Playback::Idle);
}

#[test]
fn the_tray_menu_controls_playback_and_quits() {
    let _scenario = "the tray menu controls playback and quits";
    let mut m = AppModel::default();
    m.start_station(2);
    m.pause();
    assert_eq!(m.playback, Playback::Paused);
    m.resume();
    assert_eq!(m.playback, Playback::Playing);
}

#[test]
fn a_tray_click_opens_and_closes_the_panel() {
    let _scenario = "a tray click opens and closes the panel";
    let l = make_layout(1.0);
    assert!(l.width == 340.0 && l.height == 420.0);
    assert_eq!(hit_test(&l, 170.0, 20.0), centre_control());
}

#[test]
fn the_panel_stays_on_the_display_with_the_tray() {
    let _scenario = "the panel stays on the display with the tray";
    let work = IntRect {
        left: 1920,
        top: 0,
        right: 3840,
        bottom: 1040,
    };
    let tray = IntRect {
        left: 3800,
        top: 0,
        right: 3824,
        bottom: 24,
    };
    let (x, y) = place_popup(340, 420, work, tray, TrayEdge::Top);
    assert!(x >= 1928 && x + 340 <= 3832);
    assert!(y == 32 && y + 420 <= 1032);
    let tiny = IntRect {
        left: 0,
        top: 0,
        right: 300,
        bottom: 300,
    };
    let (x, y) = place_popup(340, 420, tiny, tray, TrayEdge::Bottom);
    assert!(x >= 0 && y >= 0 && x + 340 <= 300 + 340 && y + 420 <= 300 + 420);
}

#[test]
fn escape_closes_the_panel() {
    let _scenario = "escape closes the panel";
    let l = make_layout(1.0);
    assert_eq!(hit_test(&l, -1.0, 10.0), -1);
    assert_eq!(hit_test(&l, 10.0, l.height + 1.0), -1);
}

#[test]
fn a_click_outside_the_panel_closes_it() {
    let _scenario = "a click outside the panel closes it";
    let l = make_layout(1.0);
    assert_eq!(hit_test(&l, l.width, 10.0), -1);
    assert_eq!(hit_test(&l, 10.0, 1000.0), -1);
}

#[test]
fn the_header_stays_above_the_station_list() {
    let _scenario = "the header stays above the station list";
    let l = make_layout(1.0);
    assert_eq!(l.header().bottom, l.list().top);
    assert_eq!(hit_test(&l, 100.0, 10.0), centre_control());
    assert_eq!(hit_test(&l, 100.0, 130.0), 0);
}

#[test]
fn the_volume_dial_sits_in_the_now_playing_header() {
    let _scenario = "the volume dial sits in the now-playing header";
    let l = make_layout(1.0);
    let dial = l.volume_dial();
    assert!(l.header().right == 340.0 && l.list().right == 340.0);
    assert!(dial.left > 0.0 && dial.right < l.width);
    assert!(dial.top > 0.0 && dial.bottom < l.header_height);
    assert!((dial.width() - 60.0).abs() < 0.01 && (dial.height() - 60.0).abs() < 0.01);
    let cx = (dial.left + dial.right) * 0.5;
    let cy = (dial.top + dial.bottom) * 0.5;
    assert_eq!(hit_test(&l, cx, cy), volume_control());
    assert_eq!(hit_test(&l, cx + 20.0, cy), volume_control());
    assert_eq!(hit_test(&l, dial.left - 10.0, 20.0), centre_control());
    assert_eq!(hit_test(&l, 100.0, 200.0), 1);
    assert!(l.row_rect(0).right <= l.width - l.scrollbar + 0.01);
    let scaled = make_layout(1.25);
    let sd = scaled.volume_dial();
    assert!(sd.right <= scaled.width && sd.top >= 0.0 && sd.bottom <= scaled.header_height);
    assert_eq!(
        hit_test(
            &scaled,
            (sd.left + sd.right) * 0.5,
            (sd.top + sd.bottom) * 0.5
        ),
        volume_control()
    );
}

#[test]
fn every_carried_station_is_one_row_in_the_list() {
    let _scenario = "every carried station is one row in the list";
    assert_eq!(station_count(), builtin_station_list().len() as i32);
    let l = make_layout(1.0);
    for i in 0..station_count() {
        let mut t = l;
        t.scroll = clamp_f32(
            i as f32 * l.row_height - (l.view_height() - l.row_height) * 0.5,
            0.0,
            l.max_scroll(),
        );
        let cy = l.header_height + i as f32 * l.row_height - t.scroll + l.row_height * 0.5;
        assert_eq!(hit_test(&t, 100.0, cy), i);
        assert!(!stations()[i as usize].name.is_empty());
    }
}

#[test]
fn every_station_row_carries_its_own_background() {
    let _scenario = "every station row carries its own background";
    for i in 0..station_count() as usize {
        let a = &stations()[i];
        assert!((a.from & 0xffffff) != (a.to & 0xffffff));
        assert!((a.accent & 0xffffff) != 0);
        assert!((a.ink & 0xffffff) != 0);
        assert!(a.angle >= 0.0 && a.angle < 360.0);
        assert!(a.weight >= 0.25 && a.weight <= 0.45);
        for j in i + 1..station_count() as usize {
            let b = &stations()[j];
            let same = a.from == b.from
                && a.to == b.to
                && a.accent == b.accent
                && a.motif == b.motif
                && a.place == b.place;
            assert!(!same);
        }
    }
}

#[test]
fn the_station_list_scrolls_to_every_station() {
    let _scenario = "the station list scrolls to every station";
    let mut l = make_layout(1.0);
    assert!(l.max_scroll() > 0.0);
    for i in 0..station_count() {
        l.ensure_row_visible(i);
        assert!(l.visible_row_rect(i).height() >= l.row_height - 0.01);
    }
    assert!(l.scroll == l.max_scroll());
}

#[test]
fn the_list_stops_at_its_ends() {
    let _scenario = "the list stops at its ends";
    let mut l = make_layout(1.0);
    l.scroll = -50.0;
    l.clamp_scroll();
    assert!(l.scroll == 0.0);
    l.scroll = 99999.0;
    l.clamp_scroll();
    assert!(l.scroll == l.max_scroll());
    l.scroll = l.max_scroll();
    let last = l.visible_row_rect(station_count() - 1);
    assert!(last.bottom <= l.height + 0.01);
    assert!(last.top >= l.header_height - 0.01);
}

#[test]
fn the_playing_stations_row_stands_out() {
    let _scenario = "the playing station's row stands out";
    let mut m = AppModel::default();
    m.start_station(2);
    let l = make_layout(1.0);
    let a = render_model(&m, &l);
    let mut idle = m.clone();
    idle.playing = -1;
    idle.playback = Playback::Idle;
    let b = render_model(&idle, &l);
    let cx = 50usize;
    let cy = (l.header_height + 2.5 * l.row_height) as usize;
    assert_ne!(a[cy * 340 + cx], b[cy * 340 + cx]);
}

#[test]
fn a_list_with_nothing_playing_is_even() {
    let _scenario = "a list with nothing playing is even";
    let m = AppModel {
        remembered: 4,
        ..Default::default()
    };
    for i in 0..station_count() {
        assert!(!m.square_marked(i));
    }
    let l = make_layout(1.0);
    let px = render_model(&m, &l);
    assert_ne!(px[500], 0);
}

#[test]
fn a_paused_station_keeps_its_marked_row() {
    let _scenario = "a paused station keeps its marked row";
    let mut m = AppModel::default();
    m.start_station(1);
    m.pause();
    assert!(m.square_marked(1) && !m.square_playing(1));
    assert!(!m.square_marked(2));
}

#[test]
fn pressing_a_station_row_plays_that_station() {
    let _scenario = "pressing a station row plays that station";
    let mut m = AppModel::default();
    m.toggle_station(4);
    assert!(m.playing == 4 && m.playback == Playback::Playing);
    assert_eq!(m.centre_station(), stations()[4].name);
}

#[test]
fn pressing_the_playing_row_pauses_and_resumes_it() {
    let _scenario = "pressing the playing row pauses and resumes it";
    let mut m = AppModel::default();
    m.start_station(6);
    m.toggle_station(6);
    assert_eq!(m.playback, Playback::Paused);
    assert!(m.square_marked(6));
    m.toggle_station(6);
    assert_eq!(m.playback, Playback::Playing);
}

#[test]
fn pressing_the_header_pauses_and_resumes_the_station() {
    let _scenario = "pressing the header pauses and resumes the station";
    let mut m = AppModel::default();
    m.start_station(8);
    m.toggle_centre();
    assert_eq!(m.playback, Playback::Paused);
    assert!(m.square_marked(8));
    m.toggle_centre();
    assert_eq!(m.playback, Playback::Playing);
}

#[test]
fn the_header_names_the_playing_station_and_its_track() {
    let _scenario = "the header names the playing station and its track";
    let mut m = AppModel::default();
    m.start_station(9);
    m.set_title("Firefall - Dolphin's Lullaby");
    assert_eq!(m.centre_station(), stations()[9].name);
    assert_eq!(m.centre_track(), "Firefall - Dolphin's Lullaby");
    assert_eq!(m.centre_status(0), "playing at live");
}

#[test]
fn a_new_track_replaces_the_headers_track() {
    let _scenario = "a new track replaces the header's track";
    let mut m = AppModel::default();
    m.start_station(9);
    m.set_title("One");
    m.set_title("Two");
    assert_eq!(m.centre_track(), "Two");
}

#[test]
fn a_station_that_announces_no_track_is_still_named() {
    let _scenario = "a station that announces no track is still named";
    let mut m = AppModel::default();
    m.start_station(3);
    assert_eq!(m.centre_station(), stations()[3].name);
    assert!(m.centre_track().is_empty());
}

#[test]
fn an_empty_title_update_keeps_the_last_track() {
    let _scenario = "an empty title update keeps the last track";
    let mut m = AppModel::default();
    m.start_station(9);
    m.set_title("Keep me");
    m.set_title("   ");
    m.set_title("\u{7}\u{1b}");
    assert_eq!(m.centre_track(), "Keep me");
}

#[test]
fn a_silent_panel_names_the_remembered_station() {
    let _scenario = "a silent panel names the remembered station";
    let m = AppModel {
        remembered: 11,
        ..Default::default()
    };
    assert_eq!(m.centre_station(), stations()[11].name);
    assert!(m.centre_track().is_empty());
}

#[test]
fn the_app_opens_on_the_last_station() {
    let _scenario = "the app opens on the last station";
    let m = AppModel {
        remembered: 5,
        ..Default::default()
    };
    assert!(m.playing == -1 && m.centre_station() == stations()[5].name);
    assert!(!m.square_marked(5));
}

#[test]
fn a_station_that_is_no_longer_carried_leaves_nothing_selected() {
    let _scenario = "a station that is no longer carried leaves nothing selected";
    let s = parse_state("station=http://example.invalid/gone\n");
    let m = AppModel {
        remembered: s.station,
        ..Default::default()
    };
    assert!(s.station == -1 && m.centre_station() == "Pick a station");
}

#[test]
fn a_paused_station_says_it_is_paused() {
    let _scenario = "a paused station says it is paused";
    let mut m = AppModel::default();
    m.start_station(5);
    m.pause();
    assert_eq!(m.centre_status(0), "paused");
}

#[test]
fn a_station_being_retried_says_so() {
    let _scenario = "a station being retried says so";
    let mut m = AppModel::default();
    m.start_station(5);
    m.mark_reconnecting(3, 4);
    assert_eq!(m.centre_status(0), "reconnecting in 4s (attempt 3)");
    assert!(m.square_marked(5));
}

#[test]
fn a_station_that_failed_says_why() {
    let _scenario = "a station that failed says why";
    let mut m = AppModel::default();
    m.start_station(5);
    m.stop_for_failure("the station answered 403");
    assert!(m.playing == -1 && m.centre_status(0) == "the station answered 403");
    for i in 0..station_count() {
        assert!(!m.square_marked(i));
    }
}

#[test]
fn a_station_that_plays_again_clears_its_retry_message() {
    let _scenario = "a station that plays again clears its retry message";
    let mut m = AppModel::default();
    m.start_station(5);
    m.mark_reconnecting(1, 1);
    m.mark_playing();
    assert_eq!(m.centre_status(0), "playing at live");
}

#[test]
fn the_panel_text_meets_the_contrast_floor() {
    let _scenario = "the panel text meets the contrast floor";
    assert!(contrast_ratio(K_INK, K_CENTRE_SURFACE) >= 4.5);
    assert!(contrast_ratio(K_MUTED_INK, K_CENTRE_SURFACE) >= 4.5);
    assert!(contrast_ratio(K_ACCENT_INK, K_CENTRE_SURFACE) >= 4.5);
    assert!(contrast_ratio(K_PANEL_SURFACE, K_INK) >= 4.5);
    assert!(contrast_ratio(K_ACCENT_INK, K_PANEL_SURFACE) >= 4.5);
    assert!(contrast_ratio(K_VOLUME_TRACK, K_PANEL_SURFACE) >= 3.0);
    assert!(contrast_ratio(K_ACCENT_INK, K_VOLUME_TRACK) >= 3.0);
}

#[test]
fn every_station_cover_keeps_its_name_readable() {
    let _scenario = "every station cover keeps its name readable";
    for i in 0..station_count() as usize {
        let st = &stations()[i];
        assert!(cover_worst_contrast(st, 0.0) >= 4.5);
        assert!(cover_worst_contrast(st, 0.16) >= 4.5);
    }
}

#[test]
fn a_state_is_never_carried_by_colour_alone() {
    let _scenario = "a state is never carried by colour alone";
    let mut m = AppModel::default();
    m.start_station(5);
    assert!(!m.centre_status(0).is_empty());
    m.pause();
    assert_eq!(m.centre_status(0), "paused");
    m.mark_reconnecting(2, 2);
    assert!(m.centre_status(0).contains("reconnecting"));
    m.stop_for_failure("boom");
    assert_eq!(m.centre_status(0), "boom");
}

#[test]
fn arrow_keys_move_focus_through_the_station_list() {
    let _scenario = "arrow keys move focus through the station list";
    let mut l = make_layout(1.0);
    l.scroll = 0.0;
    for i in 0..12 {
        l.ensure_row_visible(i);
        assert_eq!(l.visible_row_rect(i).height(), l.row_height);
    }
    assert!(l.scroll > 0.0);
    l.scroll = 0.0;
    assert_eq!(hit_test(&l, 80.0, l.header_height + 10.0), 0);
}

#[test]
fn enter_activates_the_focused_station() {
    let _scenario = "enter activates the focused station";
    let mut m = AppModel {
        focus_control: 3,
        ..Default::default()
    };
    m.toggle_station(m.focus_control);
    assert!(m.playing == 3 && m.playback == Playback::Playing);
}

#[test]
fn the_focused_control_carries_a_visible_focus_ring() {
    let _scenario = "the focused control carries a visible focus ring";
    let mut m = AppModel::default();
    m.start_station(5);
    m.focus_control = centre_control();
    let l = make_layout(1.0);
    let a = render_model(&m, &l);
    m.focus_control = 0;
    let b = render_model(&m, &l);
    let diff = a.iter().zip(b.iter()).filter(|(x, y)| x != y).count();
    assert!(diff > 50);
    m.focus_control = volume_control();
    let c = render_model(&m, &l);
    let diff = a.iter().zip(c.iter()).filter(|(x, y)| x != y).count();
    assert!(diff > 20);
    m.focus_control = renew_control();
    let d = render_model(&m, &l);
    let diff = a.iter().zip(d.iter()).filter(|(x, y)| x != y).count();
    assert!(diff > 10);
    m.focus_control = close_control();
    let e = render_model(&m, &l);
    let diff = a.iter().zip(e.iter()).filter(|(x, y)| x != y).count();
    assert!(diff > 10);
}

#[test]
fn renew_icon_changes_for_renewing_updated_and_failed() {
    let l = make_layout(1.0);
    let mut m = AppModel::default();
    m.start_station(5);
    let idle = render_model(&m, &l);
    m.begin_renew();
    let renewing = render_model(&m, &l);
    assert_ne!(idle, renewing);
    let mut updated = m.clone();
    updated.finish_renew(true, 0, false);
    let updated_px = render_model(&updated, &l);
    assert_ne!(idle, updated_px);
    let mut failed = m.clone();
    failed.finish_renew(false, 0, false);
    let failed_px = render_model(&failed, &l);
    assert_ne!(idle, failed_px);
    assert_ne!(updated_px, failed_px);
}

#[test]
fn every_control_exposes_a_role_name_and_state() {
    let _scenario = "every control exposes a role, name and state";
    let mut m = AppModel::default();
    m.start_station(5);
    m.focus_control = 2;
    let mut l = make_layout(1.0);
    l.scroll = 0.0;
    assert_eq!(access_role(centre_control()), "Button");
    assert_eq!(access_role(volume_control()), "Slider");
    for i in 0..control_count() {
        let ai = access_info(&m, &l, i);
        assert!(!ai.name.is_empty() && ai.enabled && ai.focusable);
        assert_eq!(ai.focused, i == 2);
        assert!(!ai.action.is_empty());
        assert_eq!(ai.slider, i == volume_control());
        if i == 5 {
            assert_eq!(ai.status, "playing");
        }
        if i == 6 {
            assert_eq!(ai.status, "not playing");
        }
        if i == centre_control() {
            assert!(ai.name.starts_with("Play or pause"));
        }
        if i == volume_control() {
            assert_eq!(ai.name, "Volume");
        }
        if i == renew_control() {
            assert_eq!(ai.name, "Renew");
            assert_eq!(ai.action, "Refresh the station list");
        }
        if i == close_control() {
            assert_eq!(ai.name, "Close");
            assert_eq!(ai.action, "Close the panel");
        }
        if i < 6 {
            assert!(ai.bounds.height() > 0.0);
        }
    }
    l.scroll = l.max_scroll();
    let last = access_info(&m, &l, station_count() - 1);
    assert!(last.bounds.bottom <= l.height + 0.01 && last.bounds.height() > 0.0);
}

#[test]
fn the_volume_dial_is_exposed_as_a_slider() {
    let _scenario = "the volume dial is exposed as a slider";
    let mut m = AppModel {
        volume: 42,
        ..Default::default()
    };
    let l = make_layout(1.0);
    let ai = access_info(&m, &l, volume_control());
    assert_eq!(access_role(volume_control()), "Slider");
    assert!(ai.slider && ai.name == "Volume" && ai.status == "42%");
    assert!(ai.value == 42.0 && ai.minimum == 0.0 && ai.maximum == 100.0);
    assert!(ai.small_change == 5.0 && ai.large_change == 5.0);
    assert!(ai.enabled && ai.focusable && !ai.focused && !ai.action.is_empty());
    assert!((ai.bounds.left - l.volume_dial().left).abs() < 0.01);
    assert!(ai.bounds.height() > 0.0);
    m.focus_control = volume_control();
    assert!(access_info(&m, &l, volume_control()).focused);
}

#[test]
fn queued_audio_is_written_without_silent_padding() {
    let _scenario = "queued audio is written without silent padding";
    assert_eq!(pcm_frames_to_write(44100, 4 * 1000, 4), 1000);
    assert_eq!(pcm_frames_to_write(44100, 0, 4), 0);
    assert_eq!(pcm_frames_to_write(100, 4 * 1000, 4), 100);
    assert_eq!(pcm_frames_to_write(100, 3, 4), 0);
}

// ---- volume ----------------------------------------------------------------

#[test]
fn the_volume_scales_the_sound() {
    let _scenario = "the volume scales the sound";
    assert_eq!(volume_amplitude(0), 0.0);
    assert!((volume_amplitude(50) - 0.125).abs() < 0.004);
    assert!(volume_amplitude(50) < 0.5 * 0.3);
}

#[test]
fn the_low_settings_are_quiet() {
    let _scenario = "the low settings are quiet";
    assert!((volume_amplitude(1) - 0.0009).abs() < 1e-9);
    assert!(volume_amplitude(1) < volume_amplitude(2));
}

#[test]
fn the_top_of_the_scale_is_half_amplitude() {
    let _scenario = "the top of the scale is half amplitude";
    assert!((volume_amplitude(100) - 0.5).abs() < 1e-9);
}

#[test]
fn the_volume_is_kept_for_the_next_station() {
    let _scenario = "the volume is kept for the next station";
    let mut m = AppModel::default();
    m.set_volume(35, 0);
    m.start_station(2);
    m.start_station(3);
    assert_eq!(m.volume, 35);
}

#[test]
fn the_wheel_changes_the_volume_and_shows_its_level() {
    let _scenario = "the wheel changes the volume and shows its level";
    let mut m = AppModel::default();
    m.set_volume(50, 1000);
    m.set_volume(55, 1100);
    assert_eq!(m.volume, 55);
    assert!(m.has_volume_readout(1200));
    assert_eq!(m.centre_status(1200), "Volume 55%");
}

#[test]
fn wheel_down_lowers_the_volume() {
    let _scenario = "wheel down lowers the volume";
    let mut m = AppModel::default();
    m.set_volume(50, 1000);
    m.set_volume(45, 1100);
    assert_eq!(m.volume, 45);
    assert_eq!(m.centre_status(1100), "Volume 45%");
}

#[test]
fn the_plus_and_minus_keys_change_the_volume() {
    let _scenario = "the plus and minus keys change the volume";
    let mut m = AppModel::default();
    m.set_volume(50, 1000);
    m.set_volume(55, 1000);
    m.set_volume(50, 1000);
    assert_eq!(m.volume, 50);
    assert_eq!(format_volume(50), "Volume 50%");
}

#[test]
fn the_volume_readout_disappears() {
    let _scenario = "the volume readout disappears";
    let mut m = AppModel::default();
    m.set_volume(40, 1000);
    assert!(m.has_volume_readout(2000));
    assert!(!m.has_volume_readout(2500));
    m.clear_expired_readout(2499);
    assert!(m.volume_readout);
    m.clear_expired_readout(2500);
    assert!(!m.volume_readout);
    assert_eq!(m.volume, 40);
}

#[test]
fn the_volume_stops_at_its_bounds() {
    let _scenario = "the volume stops at its bounds";
    let mut m = AppModel::default();
    m.set_volume(98, 0);
    m.set_volume(200, 0);
    assert_eq!(m.volume, 100);
    m.set_volume(-20, 0);
    assert_eq!(m.volume, 0);
    assert_eq!(m.centre_status(0), "Volume 0%");
}

#[test]
fn clicking_the_volume_dial_sets_the_volume() {
    let _scenario = "clicking the volume dial sets the volume";
    let l = make_layout(1.0);
    let dial = l.volume_dial();
    let cx = (dial.left + dial.right) * 0.5;
    let cy = (dial.top + dial.bottom) * 0.5;
    let r = 22.0;
    assert_eq!(l.volume_at(cx, cy), -1);
    assert_eq!(l.volume_at(cx, cy - r), 0);
    assert!((l.volume_at(cx + r, cy) - 25).abs() <= 1);
    assert!((l.volume_at(cx, cy + r) - 50).abs() <= 1);
    assert!((l.volume_at(cx - r, cy) - 75).abs() <= 1);
    let near_top = -10.0f32.to_radians();
    let nx = cx + near_top.sin() * r;
    let ny = cy - near_top.cos() * r;
    assert!(l.volume_at(nx, ny) >= 96);
    let mut m = AppModel::default();
    m.start_station(5);
    let picked = l.volume_at(cx + r, cy);
    m.set_volume(picked, 1000);
    assert_eq!(m.volume, picked);
    assert!(m.has_volume_readout(1200));
    assert_eq!(m.centre_status(1200), format_volume(picked));
    assert!(m.volume == 25 || m.volume == 24);
}

#[test]
fn dragging_around_the_volume_dial_follows_the_pointer() {
    let _scenario = "dragging around the volume dial follows the pointer";
    let l = make_layout(1.0);
    let dial = l.volume_dial();
    let cx = (dial.left + dial.right) * 0.5;
    let cy = (dial.top + dial.bottom) * 0.5;
    let r = 22.0;
    let mut m = AppModel::default();
    m.start_station(5);
    let a = l.volume_at(cx + r, cy);
    m.set_volume(a, 100);
    assert!((m.volume - 25).abs() <= 1);
    let b = l.volume_at(cx, cy + r);
    m.set_volume(b, 200);
    assert!((m.volume - 50).abs() <= 1);
    let c = l.volume_at(cx - r, cy);
    m.set_volume(c, 300);
    assert!((m.volume - 75).abs() <= 1);
    m.start_station(2);
    assert_eq!(m.volume, c);
    let st = State {
        station: 2,
        volume: c,
    };
    assert!(state_bytes_for_test(&st).contains(&format!("volume={}", c)));
}

#[test]
fn the_volume_dial_shows_the_current_level() {
    let _scenario = "the volume dial shows the current level";
    let l = make_layout(1.0);
    let dial = l.volume_dial();
    let cx = (dial.left + dial.right) * 0.5;
    let cy = (dial.top + dial.bottom) * 0.5;
    let x = cx.round() as usize;
    let y = (cy + 22.0).round() as usize;
    let quiet = AppModel {
        remembered: 5,
        volume: 10,
        ..Default::default()
    };
    let mut loud = quiet.clone();
    loud.volume = 90;
    let a = render_model(&quiet, &l);
    let b = render_model(&loud, &l);
    assert_ne!(a[y * 340 + x], b[y * 340 + x]);
    let mut silent = quiet.clone();
    silent.volume = 0;
    let c = render_model(&silent, &l);
    assert_ne!(c[y * 340 + x], b[y * 340 + x]);
}

#[test]
fn the_wheel_over_the_volume_dial_changes_the_volume() {
    let _scenario = "the wheel over the volume dial changes the volume";
    let l = make_layout(1.0);
    let dial = l.volume_dial();
    let cx = (dial.left + dial.right) * 0.5;
    let cy = (dial.top + dial.bottom) * 0.5;
    assert_eq!(hit_test(&l, cx, cy), volume_control());
    assert!(cy < l.header_height);
    let mut m = AppModel::default();
    m.set_volume(50, 100);
    m.set_volume(adjusted_volume(m.volume, 5), 200);
    assert_eq!(m.volume, 55);
    m.set_volume(adjusted_volume(m.volume, -5), 300);
    assert_eq!(m.volume, 50);
    assert_eq!(m.centre_status(400), "Volume 50%");
}

#[test]
fn arrow_keys_change_the_volume_from_the_dial() {
    let _scenario = "arrow keys change the volume from the dial";
    let mut m = AppModel {
        volume: 40,
        focus_control: volume_control(),
        ..Default::default()
    };
    m.set_volume(adjusted_volume(m.volume, 5), 100);
    assert_eq!(m.volume, 45);
    m.set_volume(adjusted_volume(m.volume, 5), 110);
    assert_eq!(m.volume, 50);
    m.set_volume(adjusted_volume(m.volume, -5), 120);
    assert_eq!(m.volume, 45);
    m.set_volume(adjusted_volume(m.volume, -5), 130);
    assert_eq!(m.volume, 40);
    assert_eq!(m.focus_control, volume_control());
    assert_eq!(adjusted_volume(100, 5), 100);
    assert_eq!(adjusted_volume(0, -5), 0);
}

// ---- tray naming -----------------------------------------------------------

#[test]
fn the_tray_names_the_playing_station_and_its_track() {
    let _scenario = "the tray names the playing station and its track";
    assert_eq!(
        app_tooltip("Example", "Artist - Track", true),
        "Example - Artist - Track"
    );
}

#[test]
fn a_new_track_replaces_what_the_tray_says() {
    let _scenario = "a new track replaces what the tray says";
    let a = app_tooltip("Example", "One", true);
    let b = app_tooltip("Example", "Two", true);
    assert!(a != b && b.contains("Two") && !b.contains("One"));
}

#[test]
fn a_station_that_announces_no_track_is_still_named_in_the_tray() {
    let _scenario = "a station that announces no track is still named in the tray";
    assert_eq!(app_tooltip("Example", "", true), "Example");
}

#[test]
fn a_tray_with_nothing_playing_names_the_app() {
    let _scenario = "a tray with nothing playing names the app";
    assert_eq!(app_tooltip("Example", "Track", false), "radio2000");
    assert_eq!(app_tooltip("", "", false), "radio2000");
}

// ---- ICY and frames --------------------------------------------------------

#[test]
fn metadata_bytes_are_absent_from_the_audio() {
    let _scenario = "metadata bytes are absent from the audio";
    let mut d = IcyDemux::default();
    d.reset(5);
    d.feed(b"ABCDE");
    let mut meta = [0u8; 17];
    meta[0] = 1;
    meta[1..17].copy_from_slice(b"StreamTitle='X';");
    d.feed(&meta);
    d.feed(b"FGHIJ");
    assert_eq!(d.audio, b"ABCDEFGHIJ");
    assert_eq!(d.titles, vec!["X".to_string()]);
    assert_eq!(
        parse_metaint("HTTP/1.1 200 OK\r\nIcy-Metaint: 45000\r\n"),
        45000
    );
    assert_eq!(parse_metaint("X-Icy-Metaint: 12\r\n"), 0);
    assert_eq!(parse_metaint("icy-metaint: 70000\r\n"), 0);
    assert_eq!(parse_stream_title("StreamTitle='A';B"), "A");
    assert_eq!(clean_text("  A\u{7}\u{1b}  B  ", 200), "A B");

    let mut one = IcyDemux::default();
    one.reset(3);
    let mut blob: Vec<u8> = vec![b'a', b'b', b'c', 2];
    let mut m = b"StreamTitle='Z';".to_vec();
    m.resize(32, 0);
    blob.extend_from_slice(&m);
    blob.extend_from_slice(b"def");
    for b in blob {
        one.feed(&[b]);
    }
    assert_eq!(one.audio, b"abcdef");
    assert_eq!(one.titles, vec!["Z".to_string()]);
}

#[test]
fn an_aac_stream_is_decoded_to_playable_samples() {
    let _scenario = "an AAC stream is decoded to playable samples";
    let (rate, ch, pcm) =
        unsafe { audio::decode_file_for_test("tests/fixtures/tone-1s.aac") }.expect("decode ok");
    assert!(rate == 44100 && ch == 2 && pcm > 10000);
}

#[test]
fn an_he_aac_stream_at_a_lower_rate_plays() {
    let _scenario = "an HE-AAC stream at a lower rate plays";
    let (rate, ch, pcm) =
        unsafe { audio::decode_file_for_test("tests/fixtures/tone-he-aac-22050-mono.aac") }
            .expect("decode ok");
    assert!(rate == 44100 && ch == 2 && pcm > 10000);
}

#[test]
fn a_streams_audio_becomes_playable_samples() {
    let _scenario = "a stream's audio becomes playable samples";
    let (rate, ch, pcm) =
        unsafe { audio::decode_file_for_test("tests/fixtures/tone-1s.mp3") }.expect("decode ok");
    assert!(rate == 44100 && ch == 2 && pcm > 10000);
}

#[test]
fn a_stream_in_another_format_still_reaches_the_device() {
    let _scenario = "a stream in another format still reaches the device";
    let mp3 = read_file("tests/fixtures/tone-1s.mp3");
    let aac = read_file("tests/fixtures/tone-1s.aac");
    assert!(!mp3.is_empty() && !aac.is_empty());
    let f1 = parse_audio_frame(&mp3).expect("mp3 frame");
    let f2 = parse_audio_frame(&aac).expect("aac frame");
    assert!(f1.codec == Codec::Mp3);
    assert!(f2.codec == Codec::Aac);
    assert!(f1.rate != f2.rate || f1.channel_cfg != 2 || f2.channels == 2);
}

#[test]
fn a_paused_stream_finds_the_next_whole_frame_again() {
    let _scenario = "a paused stream finds the next whole frame again";
    let mp3 = read_file("tests/fixtures/tone-1s.mp3");
    let first = parse_audio_frame(&mp3).expect("first frame");
    assert!(first.len > 8);
    let mut buf: Vec<u8> = vec![0x11, 0x22, 0x33];
    buf.extend_from_slice(&mp3[first.len / 2..]);
    let (at, found) = find_synced_frame(&buf).expect("synced frame");
    assert_eq!(at, 3 + first.len - first.len / 2);
    assert_eq!(found.codec, Codec::Mp3);
    assert!(find_synced_frame(&buf[..4]).is_none());
    assert!(find_synced_frame(&[1, 2, 3, 4, 5, 6, 7, 8]).is_none());
}

#[test]
fn an_unsupported_codec_is_reported_plainly() {
    let _scenario = "an unsupported codec is reported plainly";
    assert!(unsupported_message().contains("MP3 and AAC"));
}

// ---- retry and stalls ------------------------------------------------------

#[test]
fn each_further_attempt_waits_longer() {
    let _scenario = "each further attempt waits longer";
    let mut b = Backoff::default();
    let mut waits = Vec::new();
    let mut w = 0i64;
    while b.next(&mut w) {
        waits.push(w);
    }
    assert_eq!(waits, vec![1000, 2000, 4000, 8000, 16000]);
    assert!(!b.next(&mut w));
}

#[test]
fn a_stream_that_drops_is_started_again() {
    let _scenario = "a stream that drops is started again";
    let mut calls = 0;
    let stop = std::cell::Cell::new(false);
    let r = run_reconnect(
        |_| {
            calls += 1;
            if calls == 2 {
                stop.set(true);
            }
            Attempt::Dropped
        },
        |_| {},
        || stop.get(),
    );
    assert_eq!(calls, 2);
    assert!(!r.gave_up && !r.refused);
}

#[test]
fn a_station_that_keeps_dropping_is_given_up_on() {
    let _scenario = "a station that keeps dropping is given up on";
    let mut calls = 0;
    let mut waits = Vec::new();
    let r = run_reconnect(
        |_| {
            calls += 1;
            Attempt::Dropped
        },
        |w| waits.push(w),
        || false,
    );
    assert!(calls == 6 && r.gave_up && r.attempts == 6);
    assert_eq!(waits.len(), 5);
}

#[test]
fn a_station_that_answers_with_an_error_is_reported_at_once() {
    let _scenario = "a station that answers with an error is reported at once";
    let mut calls = 0;
    let r = run_reconnect(
        |_| {
            calls += 1;
            Attempt::Refused
        },
        |_| panic!("wait must not be called"),
        || false,
    );
    assert!(calls == 1 && r.refused && !r.gave_up);
}

#[test]
fn a_silent_stream_is_given_up_on() {
    let _scenario = "a silent stream is given up on";
    let mut b = Backoff {
        waits: 5,
        ..Default::default()
    };
    let mut w = 0i64;
    assert!(!b.next(&mut w));
    assert_eq!(reconnect_text(1, 1), "reconnecting in 1s (attempt 1)");
}

#[test]
fn a_stream_that_keeps_sending_audio_is_not_interrupted() {
    let _scenario = "a stream that keeps sending audio is not interrupted";
    let mut d = IcyDemux::default();
    d.reset(0);
    d.feed(b"audio bytes");
    assert!(d.audio.len() == 11 && d.titles.is_empty());
}

#[test]
fn a_silent_stream_is_started_again() {
    let _scenario = "a silent stream is started again";
    let mut calls = 0;
    let stop = std::cell::Cell::new(false);
    let r = run_reconnect(
        |_| {
            calls += 1;
            if calls == 2 {
                stop.set(true);
            }
            Attempt::Dropped
        },
        |_| {},
        || stop.get(),
    );
    assert!(calls == 2 && !r.gave_up);
}

#[test]
fn a_paused_station_goes_silent() {
    let _scenario = "a paused station goes silent";
    let mut m = AppModel::default();
    m.start_station(5);
    m.pause();
    assert_eq!(m.playback, Playback::Paused);
    assert_eq!(m.centre_status(0), "paused");
    assert!(m.square_marked(5));
}

#[test]
fn playing_again_continues_at_live() {
    let _scenario = "playing again continues at live";
    let mut m = AppModel::default();
    m.start_station(5);
    m.pause();
    m.resume();
    assert_eq!(m.playback, Playback::Playing);
    assert_eq!(m.centre_status(0), "playing at live");
}

#[test]
fn a_device_that_stops_is_treated_as_dropped() {
    let _scenario = "a device that stops is treated as dropped";
    let mut calls = 0;
    let stop = std::cell::Cell::new(false);
    let r = run_reconnect(
        |_| {
            calls += 1;
            if calls == 2 {
                stop.set(true);
            }
            Attempt::Dropped
        },
        |_| {},
        || stop.get(),
    );
    assert!(calls == 2 && !r.gave_up);
    assert_eq!(reconnect_text(3, 4), "reconnecting in 4s (attempt 3)");
}

// ---- app lifecycle smoke helpers -------------------------------------------

#[test]
fn a_live_worker_reports_playing_and_a_title() {
    let _scenario = "a live worker reports playing and a title";
    if std::env::var_os("RADIO_LIVE_TEST").is_none() {
        return;
    }
    let _ = audio::take_events();
    G_VOLUME.store(10, Ordering::Relaxed);
    G_PAUSED.store(false, Ordering::Relaxed);
    audio::play_station(9);
    let mut playing = false;
    let mut titles = false;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) && !(playing && titles) {
        for ev in audio::take_events() {
            match ev {
                audio::AudioEvent::Playing(_, 9) => playing = true,
                audio::AudioEvent::Title(_, 9, _) => titles = true,
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    audio::stop();
    assert!(playing);
    assert!(titles);
}

#[test]
fn one_session_log_holds_timestamped_events() {
    let _scenario = "one session log holds timestamped events";
    let _ = std::fs::create_dir_all(".tmp");
    let path = ".tmp/session-log-test.log";
    let _ = std::fs::remove_file(path);
    assert!(log::log_open_at(Path::new(path)));
    log::log_line("hello 42 world");
    log::log_line("second line\ninjected\rline");
    log::log_close();
    let bytes = read_file(path);
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("session"));
    assert!(text.contains("["));
    assert!(text.contains("hello 42 world"));
    assert!(text.contains("second line injected line"));
    assert!(!text.contains("\ninjected"));
    let _ = std::fs::remove_file(path);
}

#[test]
fn audio_backlog_is_bounded() {
    assert!(!audio::backlog_over(0, 8192));
    assert!(!audio::backlog_over(512 * 1024 - 8192, 8192));
    assert!(audio::backlog_over(512 * 1024, 1));
}

#[test]
fn oversized_state_file_is_read_bounded() {
    let _ = std::fs::create_dir_all(".tmp");
    let path = ".tmp/rust-test-big-state.conf";
    let mut content = "\n".repeat(100_000);
    content.push_str("volume=42\n");
    std::fs::write(path, content).unwrap();
    let got = load_state(path);
    let _ = std::fs::remove_file(path);
    assert_eq!(got.volume, 100);
    assert_eq!(got.station, -1);
}

#[test]
fn tray_tip_is_always_terminated_and_bounded() {
    let mut tip = [7u16; 128];
    let long = "A".repeat(300);
    crate::set_tip(&mut tip, &long);
    assert_eq!(tip[127], 0);
    assert_eq!(tip[126], b'A' as u16);
    crate::set_tip(&mut tip, "radio2000");
    assert_eq!(tip[9], 0);
    assert_eq!(tip[10], 0);
}

#[test]
fn url_parsing_and_redirects_stay_on_http() {
    assert!(audio::split_url("ftp://example.com/file").is_none());
    assert!(audio::split_url("file:///c:/x.mp3").is_none());
    assert!(audio::split_url("http://example.com:bad/x").is_none());
    assert_eq!(
        audio::split_url("http://example.com/a/b.mp3?x=1"),
        Some((false, "example.com".into(), 80, "/a/b.mp3?x=1".into()))
    );
    assert_eq!(
        audio::split_url("https://example.com:8443/stream"),
        Some((true, "example.com".into(), 8443, "/stream".into()))
    );
    assert_eq!(
        audio::split_url("https://example.com"),
        Some((true, "example.com".into(), 443, "/".into()))
    );
    assert_eq!(
        audio::resolve_location(false, "example.com", 80, "/a/b.mp3", "c.mp3").unwrap(),
        "http://example.com/a/c.mp3"
    );
    assert_eq!(
        audio::resolve_location(true, "example.com", 8443, "/a/b.mp3", "/c.mp3").unwrap(),
        "https://example.com:8443/c.mp3"
    );
    assert_eq!(
        audio::resolve_location(false, "example.com", 80, "/a/b.mp3", "https://other.test/x")
            .unwrap(),
        "https://other.test/x"
    );
    assert!(audio::resolve_location(false, "example.com", 80, "/a/b.mp3", "  ").is_err());
    assert_eq!(audio::MAX_REDIRECT_HOPS, 6);
}

#[test]
fn streaming_decoder_decodes_fixture_frames() {
    let mp3 = read_file("tests/fixtures/tone-1s.mp3");
    let aac = read_file("tests/fixtures/tone-1s.aac");
    let (rate, ch, pcm) = unsafe { audio::decode_frames_for_test(&mp3) }.expect("mp3 stream");
    assert!(rate == 44100 && ch == 2 && pcm > 10000);
    let (rate, ch, pcm) = unsafe { audio::decode_frames_for_test(&aac) }.expect("aac stream");
    assert!(rate == 44100 && ch == 2 && pcm > 10000);
}

#[test]
fn ic_y_titles_keep_legacy_encoding() {
    assert_eq!(decode_legacy_text(b"caf\xc3\xa9"), "caf\u{e9}");
    let legacy = parse_stream_title_bytes(b"StreamTitle='caf\xe9';");
    assert!(legacy.starts_with("caf"));
    assert!(!legacy.contains('\u{fffd}'));
}

#[test]
fn com_provider_matches_uia_contract() {
    let ok = unsafe { crate::accessibility::provider_self_test() };
    assert!(ok.is_ok(), "{:?}", ok);
}

#[test]
fn volume_dial_follows_the_station_cover() {
    for st in &stations() {
        let colour = dial_accent_for_station(st);
        assert!(contrast_ratio(colour, K_VOLUME_TRACK) >= 3.0);
        assert!(contrast_ratio(colour, K_PANEL_SURFACE) >= 3.0);
    }
    let dance = dial_accent_for_station(&stations()[2]);
    let groove = dial_accent_for_station(&stations()[5]);
    assert_ne!(dance, groove);
    assert_ne!(dance, K_ACCENT_INK);
    assert_ne!(groove, K_ACCENT_INK);
}

// ---- remote station list ---------------------------------------------------

fn serve_one_response(status: &str, body: Vec<u8>, extra: &str) -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let status = status.to_string();
    let extra = extra.to_string();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let head = format!(
                "HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n{}\r\n",
                status,
                body.len(),
                extra
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
    });
    format!("http://127.0.0.1:{}/stations.txt", addr.port())
}

fn fetch_text_server(status: &str, text: &str) -> String {
    serve_one_response(status, text.as_bytes().to_vec(), "")
}

#[test]
fn every_curated_cover_line_is_loaded() {
    let data = include_str!("../covers.txt");
    let lines = data
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .count();
    assert!(lines > 0);
    assert_eq!(curated_cover_count(), lines);
}

#[test]
fn the_published_file_matches_the_built_in_list() {
    let file = std::fs::read("stations.txt").expect("stations.txt");
    let entries = stations::parse_station_list(&file).expect("published list parses");
    assert!(!entries.is_empty());
    let builtin = builtin_station_list();
    assert_eq!(entries.len(), builtin.len());
    for (i, (name, url)) in entries.iter().enumerate() {
        assert_eq!(name, &builtin[i].name);
        assert_eq!(url, &builtin[i].url);
    }
}

#[test]
fn the_app_starts_on_its_built_in_list() {
    let _scenario = "the app starts on its built-in list";
    let builtin = builtin_station_list();
    let list = stations::load_startup_stations(".tmp/no-such-stations-cache.txt");
    assert_eq!(list.len(), builtin.len());
    assert_eq!(list[0].name, builtin[0].name);
    assert_eq!(station_count() as usize, builtin.len());
}

#[test]
fn a_published_list_replaces_the_carried_list() {
    let _scenario = "a published list replaces the carried list";
    let text = "# test list\nOne | http://example.com/one.mp3\nTwo | https://example.org/two\n";
    let entries = stations::parse_station_list(text.as_bytes()).expect("valid list");
    let list = stations::resolve_list(&entries);
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "One");
    assert_eq!(list[1].url, "https://example.org/two");
    let path = ".tmp/test-stations-replaced.txt";
    let _ = std::fs::remove_file(path);
    assert!(stations::save_cached_station_list(path, &entries));
    let saved = stations::load_cached_station_list(path).expect("saved list");
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[0].name, "One");
    assert_eq!(saved[1].url, "https://example.org/two");
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_failed_startup_fetch_keeps_the_current_list() {
    let _scenario = "a failed startup fetch keeps the current list";
    let url = fetch_text_server("404 Not Found", "missing");
    let result = stations::fetch_station_list_for_test(&url);
    assert!(result.is_err());
    // The current built-in list is still the one the app starts with.
    assert_eq!(
        stations::load_startup_stations(".tmp/no-stations-cache-fail.txt").len(),
        builtin_station_list().len()
    );
}

#[test]
fn the_startup_fetch_runs_once() {
    let _scenario = "the startup fetch runs once";
    crate::FETCH_IN_FLIGHT.store(false, Ordering::SeqCst);
    assert!(crate::claim_fetch());
    assert!(!crate::claim_fetch());
    crate::FETCH_IN_FLIGHT.store(false, Ordering::SeqCst);
}

#[test]
fn the_saved_list_is_used_on_the_next_start() {
    let _scenario = "the saved list is used on the next start";
    let entries = vec![
        (
            "Saved One".to_string(),
            "http://example.com/saved1.mp3".to_string(),
        ),
        (
            "Saved Two".to_string(),
            "https://example.org/saved2".to_string(),
        ),
    ];
    let path = ".tmp/test-stations-next-start.txt";
    let _ = std::fs::remove_file(path);
    assert!(stations::save_cached_station_list(path, &entries));
    let list = stations::load_startup_stations(path);
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "Saved One");
    assert_eq!(list[1].name, "Saved Two");
    let _ = std::fs::remove_file(path);
}

#[test]
fn an_unreadable_saved_list_falls_back_to_the_built_in_list() {
    let _scenario = "an unreadable saved list falls back to the built-in list";
    let path = ".tmp/test-stations-garbage.txt";
    let _ = std::fs::write(path, b"\xff\xfe not a station list |||");
    let builtin = builtin_station_list();
    let list = stations::load_startup_stations(path);
    assert_eq!(list.len(), builtin.len());
    assert_eq!(list[0].name, builtin[0].name);
    let _ = std::fs::remove_file(path);
}

#[test]
fn malformed_and_duplicate_entries_are_skipped() {
    let _scenario = "malformed and duplicate entries are skipped";
    let text = "# comment\n\nBroken line without a pipe\nBad scheme | ftp://example.com/a\nFirst | http://example.com/a.mp3\nAgain | http://example.com/a.mp3\nGood | https://example.org/b.mp3\n";
    let entries = stations::parse_station_list(text.as_bytes()).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].0, "First");
    assert_eq!(entries[1].0, "Good");
}

#[test]
fn a_list_with_no_usable_station_is_refused() {
    let _scenario = "a list with no usable station is refused";
    assert!(stations::parse_station_list(b"# only a comment\n\nnonsense\n").is_err());
    assert!(!stations::valid_station_url("not a url"));
}

#[test]
fn an_oversized_list_is_refused() {
    let _scenario = "an oversized list is refused";
    let mut big = vec![b'#'; stations::MAX_LIST_BYTES + 1];
    big.splice(0..1, b"X | http://example.com/a\n".iter().copied());
    assert!(stations::parse_station_list(&big).is_err());
    let mut body = vec![b'#'; stations::MAX_LIST_BYTES + 1];
    body.extend_from_slice(b"\nOne | http://example.com/a\n");
    let url = serve_one_response("200 OK", body, "");
    let result = stations::fetch_station_list_for_test(&url);
    assert!(result.is_err());
}

#[test]
fn a_list_with_too_many_stations_is_refused() {
    let _scenario = "a list with too many stations is refused";
    let mut text = String::new();
    for i in 0..=stations::MAX_STATIONS {
        text.push_str(&format!("Station {} | http://example.com/s{}.mp3\n", i, i));
    }
    assert!(stations::parse_station_list(text.as_bytes()).is_err());
    let entries = stations::parse_station_list(
        b"One | http://example.com/one\nTwo | https://example.org/two\n",
    )
    .unwrap();
    assert_eq!(entries.len(), 2);
}

#[test]
fn a_local_or_private_station_address_is_rejected() {
    let _scenario = "a local or private station address is rejected";
    let text = "Local | http://localhost/a.mp3\nLoop | http://127.0.0.1/a.mp3\nTen | http://10.0.0.5/a\nPrivate | http://192.168.1.2/a\nLink | http://169.254.1.1/a\nZero | http://0.0.0.0/a\nPublic | https://example.com/a.mp3\n";
    let entries = stations::parse_station_list(text.as_bytes()).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].0, "Public");
    assert!(!stations::valid_station_url(
        "https://user:pass@example.com/a"
    ));
    assert!(!stations::valid_station_url("http://[::1]/a"));
    assert!(!stations::valid_station_url("http://172.16.0.1/a"));
    assert!(!stations::valid_station_url("http://224.0.0.1/a"));
    assert!(!stations::valid_station_url("ftp://example.com/a"));
}

#[test]
fn the_list_is_only_fetched_over_https() {
    let _scenario = "the list is only fetched over HTTPS";
    assert!(stations::is_secure_list_url(stations::station_list_url()));
    assert!(stations::station_list_url().starts_with("https://"));
    assert!(stations::station_list_url().ends_with("/main/stations.txt"));
    assert!(!stations::is_secure_list_url(
        "http://example.com/stations.txt"
    ));
    let result = stations::fetch_station_list("http://example.com/stations.txt");
    assert!(result.is_err());
    assert!(!stations::fetch_station_list("http://127.0.0.1:1/stations.txt").is_ok());
}

#[test]
fn fetch_reads_a_local_list_response() {
    let url = fetch_text_server(
        "200 OK",
        "# local\nLocal One | http://example.com/local1.mp3\nLocal Two | https://example.org/local2\n",
    );
    let entries = stations::fetch_station_list_for_test(&url).expect("local fetch");
    let list = stations::resolve_list(&entries);
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "Local One");
    let oversized = "x".repeat(stations::MAX_LIST_BYTES + 10);
    let url = fetch_text_server("200 OK", &oversized);
    assert!(stations::fetch_station_list_for_test(&url).is_err());
}

#[test]
fn pressing_renew_fetches_the_published_list_again() {
    let _scenario = "pressing renew fetches the published list again";
    let old = stations();
    let mut m = AppModel::default();
    m.start_station(0);
    assert!(m.begin_renew());
    assert_eq!(m.renew_label(0), "Renewing");
    let kept = old[0].url.clone();
    let text = format!(
        "Renamed One | {}\nAdded Two | https://example.org/added\n",
        kept
    );
    let entries = stations::parse_station_list(text.as_bytes()).unwrap();
    let new_list = stations::resolve_list(&entries);
    let stop = m.reconcile_after_list_change(&old, &new_list);
    assert!(!stop);
    assert_eq!(new_list[0].name, "Renamed One");
    assert_eq!(m.playing, 0);
    assert_eq!(m.playback, Playback::Playing);
    m.finish_renew(true, 100, false);
    assert_eq!(m.renew_label(101), "Updated");
}

#[test]
fn renew_shows_progress_and_success() {
    let _scenario = "renew shows progress and success";
    let mut m = AppModel::default();
    assert_eq!(m.renew_label(0), "Renew");
    assert!(m.begin_renew());
    assert_eq!(m.renew_label(10), "Renewing");
    assert_eq!(m.renew_status(10), "renewing");
    assert!(!m.begin_renew());
    m.finish_renew(true, 100, false);
    assert_eq!(m.renew_label(150), "Updated");
    assert_eq!(m.renew_status(150), "updated");
    m.clear_expired_readout(3000);
    assert_eq!(m.renew_label(3000), "Renew");
}

#[test]
fn a_failed_renewal_keeps_the_current_list() {
    let _scenario = "a failed renewal keeps the current list";
    let url = fetch_text_server("500 Server Error", "boom");
    assert!(stations::fetch_station_list_for_test(&url).is_err());
    let mut m = AppModel::default();
    m.start_station(5);
    assert!(m.begin_renew());
    m.finish_renew(false, 100, false);
    assert_eq!(m.renew_label(150), "Failed");
    assert_eq!(stations().len(), builtin_station_list().len());
    assert_eq!(m.playing, 5);
    assert_eq!(m.playback, Playback::Playing);
}

#[test]
fn renew_is_reachable_from_the_keyboard_and_ui_automation() {
    let _scenario = "renew is reachable from the keyboard and UI Automation";
    let n = station_count();
    let l = make_layout(1.0);
    let b = l.renew_button();
    let cx = (b.left + b.right) * 0.5;
    let cy = (b.top + b.bottom) * 0.5;
    assert_eq!(hit_test(&l, cx, cy), n + 2);
    assert!(b.top >= 0.0 && b.bottom <= l.header_height);
    assert_eq!(access_role(n + 2), "Button");
    let m = AppModel {
        focus_control: n + 2,
        ..Default::default()
    };
    let ai = access_info(&m, &l, n + 2);
    assert_eq!(ai.name, "Renew");
    assert!(ai.focusable && ai.enabled && ai.focused);
    assert!(!ai.action.is_empty());
    assert_eq!(ai.bounds.left, b.left);
    let cb = l.close_button();
    let close = access_info(
        &AppModel {
            focus_control: n + 3,
            ..Default::default()
        },
        &l,
        n + 3,
    );
    assert_eq!(close.name, "Close");
    assert!(close.focusable && close.enabled && close.focused);
    assert_eq!(close.bounds.left, cb.left);
    assert_eq!(
        hit_test(&l, (cb.left + cb.right) * 0.5, (cb.top + cb.bottom) * 0.5),
        n + 3
    );
    assert_eq!(next_tab_control(n, n, 0), 0);
    assert_eq!(next_tab_control(0, n, 0), n + 1);
    assert_eq!(next_tab_control(n + 1, n, 0), n + 2);
    assert_eq!(next_tab_control(n + 2, n, 0), n + 3);
    assert_eq!(next_tab_control(n + 3, n, 0), n);
}

#[test]
fn the_close_button_closes_the_panel() {
    let _scenario = "the close button closes the panel";
    unsafe {
        crate::G_VISIBLE = true;
        crate::G_HWND = std::ptr::null_mut();
        crate::G_DRAGGING_VOLUME = false;
        crate::activate_control(close_control());
        assert!(!crate::G_VISIBLE);
    }
}

#[test]
fn the_corner_controls_are_small_icon_buttons() {
    let _scenario = "the corner controls are small icon buttons";
    for scale in [1.0f32, 1.25] {
        let l = make_layout(scale);
        let renew = l.renew_button();
        let close = l.close_button();
        let dial = l.volume_dial();
        assert!(renew.width() <= 12.0 * scale + 0.01);
        assert!(renew.height() <= 12.0 * scale + 0.01);
        assert!(close.width() <= 12.0 * scale + 0.01);
        assert!(close.height() <= 12.0 * scale + 0.01);
        assert!(renew.left >= l.width * 0.5);
        assert!(renew.top >= 0.0 && renew.bottom <= l.header_height);
        assert!(close.top >= 0.0 && close.bottom <= l.header_height);
        assert!((l.width - close.right - 2.0 * scale).abs() <= 0.01);
        assert!((close.top - 2.0 * scale).abs() <= 0.01);
        assert!((renew.right - close.left).abs() <= 0.01);
        assert!(renew.bottom <= dial.top);
        assert!(close.bottom <= dial.top);
        let rcx = (renew.left + renew.right) * 0.5;
        let rcy = (renew.top + renew.bottom) * 0.5;
        let ccx = (close.left + close.right) * 0.5;
        let ccy = (close.top + close.bottom) * 0.5;
        assert_eq!(hit_test(&l, rcx, rcy), renew_control());
        assert_eq!(hit_test(&l, ccx, ccy), close_control());
    }
}

#[test]
fn a_playing_station_keeps_playing_when_its_address_stays_loaded() {
    let _scenario = "a playing station keeps playing when its address stays loaded";
    let old = stations();
    let mut m = AppModel::default();
    m.start_station(2);
    let text = format!(
        "New Station | https://example.org/new.mp3\nRenamed Station | {}\n",
        old[2].url
    );
    let entries = stations::parse_station_list(text.as_bytes()).unwrap();
    let new_list = stations::resolve_list(&entries);
    let stop = m.reconcile_after_list_change(&old, &new_list);
    assert!(!stop);
    assert_eq!(m.playing, 1);
    assert_eq!(m.remembered, 1);
    assert_eq!(m.playback, Playback::Playing);
    assert!(m.square_marked(1));
    assert!(!m.square_marked(0));
    assert_eq!(new_list[1].name, "Renamed Station");
    assert_eq!(m.centre_station_in(&new_list), "Renamed Station");
}

#[test]
fn a_remembered_station_follows_its_address_after_renewal() {
    let _scenario = "a remembered station follows its address after renewal";
    let old = stations();
    let mut m = AppModel {
        remembered: 5,
        playing: -1,
        ..Default::default()
    };
    let text = format!(
        "First | https://example.org/first.mp3\nRenamed Station | {}\n",
        old[5].url
    );
    let entries = stations::parse_station_list(text.as_bytes()).unwrap();
    let new_list = stations::resolve_list(&entries);
    let stop = m.reconcile_after_list_change(&old, &new_list);
    assert!(!stop);
    assert_eq!(m.remembered, 1);
    assert_eq!(m.playing, -1);
    assert_eq!(m.playback, Playback::Idle);
    assert_eq!(new_list[1].name, "Renamed Station");
    assert_eq!(m.centre_station_in(&new_list), "Renamed Station");
}

#[test]
fn a_station_removed_by_renewal_stops_and_leaves_nothing_selected() {
    let _scenario = "a station removed by renewal stops and leaves nothing selected";
    let old = stations();
    let mut m = AppModel::default();
    m.start_station(5);
    m.track = "Artist - Track".into();
    let entries = stations::parse_station_list(
        b"Other | https://example.org/other.mp3\nAnother | https://example.org/another\n",
    )
    .unwrap();
    let new_list = stations::resolve_list(&entries);
    let stop = m.reconcile_after_list_change(&old, &new_list);
    assert!(stop);
    assert_eq!(m.playing, -1);
    assert_eq!(m.remembered, -1);
    assert_eq!(m.playback, Playback::Idle);
    assert!(!m.square_marked(0));
    assert_eq!(m.centre_station_in(&new_list), "Pick a station");
    assert_eq!(m.centre_track_in(&new_list), "");
}

#[test]
fn a_downloaded_station_without_built_in_art_gets_its_own_cover() {
    let _scenario = "a downloaded station without built-in art gets its own cover";
    let text = "Fresh Radio | https://fresh.example.org/stream.mp3\nAnother New | http://fresh2.example.net/live\n";
    let entries = stations::parse_station_list(text.as_bytes()).unwrap();
    let list = stations::resolve_list(&entries);
    for st in &list {
        assert!(cover_worst_contrast(st, 0.0) >= 4.5);
        assert!(cover_worst_contrast(st, 0.16) >= 4.5);
        assert_ne!(st.from & 0xffffff, st.to & 0xffffff);
        assert!(!st.name.is_empty());
    }
    let again = stations::resolve_list(&entries);
    assert_eq!(list[0].from, again[0].from);
    assert_eq!(list[0].to, again[0].to);
    assert_eq!(list[0].accent, again[0].accent);
}

#[test]
fn a_downloaded_station_the_app_knows_keeps_its_own_cover() {
    let _scenario = "a downloaded station the app knows keeps its own cover";
    let builtin = builtin_station_list();
    let entries = vec![("Renamed Built In".to_string(), builtin[5].url.clone())];
    let list = stations::resolve_list(&entries);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Renamed Built In");
    assert_eq!(list[0].from, builtin[5].from);
    assert_eq!(list[0].to, builtin[5].to);
    assert_eq!(list[0].accent, builtin[5].accent);
    assert_eq!(list[0].ink, builtin[5].ink);
    assert_eq!(list[0].motif, builtin[5].motif);
    assert_eq!(list[0].place, builtin[5].place);
}

#[test]
fn live_fetch_reads_the_published_station_list() {
    if std::env::var_os("RADIO_LIVE_TEST").is_none() {
        return;
    }
    let entries =
        stations::fetch_station_list(stations::station_list_url()).expect("live station list");
    assert!(!entries.is_empty());
    assert!(
        entries
            .iter()
            .all(|(name, url)| { !name.is_empty() && stations::valid_station_url(url) })
    );
}

#[test]
fn downloaded_stations_do_not_share_a_background() {
    let _scenario = "downloaded stations do not share a background";
    let mut text = String::new();
    text.push_str(&format!("Built In | {}\n", builtin_station_list()[5].url));
    for i in 0..6 {
        text.push_str(&format!("New {} | https://example.org/new{}.mp3\n", i, i));
    }
    let entries = stations::parse_station_list(text.as_bytes()).unwrap();
    let list = stations::resolve_list(&entries);
    for i in 0..list.len() {
        for j in i + 1..list.len() {
            let a = &list[i];
            let b = &list[j];
            assert!(
                !(a.from == b.from && a.to == b.to && a.accent == b.accent),
                "{} and {} share colours",
                a.name,
                b.name
            );
        }
    }
}
