#![allow(non_snake_case, unsafe_op_in_unsafe_fn, dead_code)]
use std::ptr::null_mut;

use windows_sys::Win32::Graphics::GdiPlus::*;

use crate::appcore::*;

pub const K_PANEL_SURFACE: u32 = 0xFF11131C;
pub const K_CENTRE_SURFACE: u32 = 0xFF1E222E;
pub const K_LIST_SURFACE: u32 = 0xFF0B0D14;
pub const K_INK: u32 = 0xFFF0F3FA;
pub const K_MUTED_INK: u32 = 0xFFC4CEDC;
pub const K_ACCENT_INK: u32 = 0xFFF6C453;
pub const K_VOLUME_TRACK: u32 = 0xFF55608A;
pub const K_PANEL_LINE: u32 = 0xFF2A2E40;

pub fn dial_accent_for_station(st: &Station) -> u32 {
    for step in 0..=100 {
        let t = step as f32 / 100.0;
        let mixed = mix_colour(st.accent, 0xFFFFFFFF, t);
        if contrast_ratio(mixed, K_VOLUME_TRACK) >= 3.0 {
            return mixed;
        }
    }
    K_ACCENT_INK
}
const K_ROW_RECEDE: f32 = 0.16;

pub unsafe fn colour(argb: u32, alpha: f32) -> u32 {
    let a = (((argb >> 24) & 0xff) as f32 * alpha) as u32;
    (a << 24) | (argb & 0x00ffffff)
}

unsafe fn new_path() -> *mut GpPath {
    let mut p: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut p);
    p
}

unsafe fn rounded_path(r: RectF, radius: f32) -> *mut GpPath {
    let p = new_path();
    let mut d = radius * 2.0;
    if d > r.Width {
        d = r.Width;
    }
    if d > r.Height {
        d = r.Height;
    }
    GdipAddPathArc(p, r.X, r.Y, d, d, 180.0, 90.0);
    GdipAddPathArc(p, r.X + r.Width - d, r.Y, d, d, 270.0, 90.0);
    GdipAddPathArc(p, r.X + r.Width - d, r.Y + r.Height - d, d, d, 0.0, 90.0);
    GdipAddPathArc(p, r.X, r.Y + r.Height - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(p);
    p
}

unsafe fn fill_path(g: *mut GpGraphics, path: *mut GpPath, color: u32) {
    let mut b: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color, &mut b);
    GdipFillPath(g, b as *mut GpBrush, path);
    GdipDeleteBrush(b as *mut GpBrush);
}

unsafe fn stroke_path(g: *mut GpGraphics, path: *mut GpPath, color: u32, width: f32) {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color, width, UnitPixel, &mut pen);
    GdipDrawPath(g, pen, path);
    GdipDeletePen(pen);
}

unsafe fn fill_rect(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, color: u32) {
    let mut b: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color, &mut b);
    GdipFillRectangle(g, b as *mut GpBrush, x, y, w, h);
    GdipDeleteBrush(b as *mut GpBrush);
}

unsafe fn fill_disc(g: *mut GpGraphics, cx: f32, cy: f32, r: f32, color: u32) {
    let mut b: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color, &mut b);
    GdipFillEllipse(g, b as *mut GpBrush, cx - r, cy - r, r * 2.0, r * 2.0);
    GdipDeleteBrush(b as *mut GpBrush);
}

unsafe fn stroke_disc(g: *mut GpGraphics, cx: f32, cy: f32, r: f32, width: f32, color: u32) {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color, width, UnitPixel, &mut pen);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    GdipDrawEllipse(g, pen, cx - r, cy - r, r * 2.0, r * 2.0);
    GdipDeletePen(pen);
}

unsafe fn fill_poly(g: *mut GpGraphics, pts: &[PointF], color: u32) {
    let mut b: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color, &mut b);
    GdipFillPolygon(
        g,
        b as *mut GpBrush,
        pts.as_ptr(),
        pts.len() as i32,
        FillModeAlternate,
    );
    GdipDeleteBrush(b as *mut GpBrush);
}

unsafe fn draw_text(
    g: *mut GpGraphics,
    text: &str,
    font: *mut GpFont,
    rect: RectF,
    color: u32,
    wrap: bool,
    left: bool,
) {
    if text.is_empty() {
        return;
    }
    let mut b: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(color, &mut b);
    let mut fmt: *mut GpStringFormat = null_mut();
    GdipCreateStringFormat(0, 0, &mut fmt);
    GdipSetStringFormatAlign(
        fmt,
        if left {
            StringAlignmentNear
        } else {
            StringAlignmentCenter
        },
    );
    GdipSetStringFormatLineAlign(fmt, StringAlignmentCenter);
    GdipSetStringFormatTrimming(fmt, StringTrimmingEllipsisCharacter);
    GdipSetStringFormatFlags(fmt, if wrap { 0 } else { StringFormatFlagsNoWrap });
    let wide: Vec<u16> = text.encode_utf16().collect();
    GdipDrawString(
        g,
        wide.as_ptr(),
        wide.len() as i32,
        font,
        &rect,
        fmt,
        b as *mut GpBrush,
    );
    GdipDeleteStringFormat(fmt);
    GdipDeleteBrush(b as *mut GpBrush);
}

fn anchor_for(place: Place, w: f32, h: f32) -> (f32, f32) {
    let (x, y) = match place {
        Place::TopLeft => (0.06, 0.04),
        Place::TopRight => (0.94, 0.04),
        Place::BottomLeft => (0.08, 0.96),
        Place::BottomRight => (0.92, 0.96),
        Place::Left => (-0.10, 0.50),
        Place::Right => (1.10, 0.50),
        Place::Bottom => (0.50, 1.04),
    };
    (x * w, y * h)
}

fn rotated_square(center: (f32, f32), width: f32, height: f32, degrees: f32) -> [PointF; 4] {
    let rad = degrees * std::f32::consts::PI / 180.0;
    let (s, c) = (rad.sin(), rad.cos());
    let hx = width * 0.5;
    let hy = height * 0.5;
    let corners = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut out = [PointF { X: 0.0, Y: 0.0 }; 4];
    for i in 0..4 {
        let x = corners[i].0 * hx;
        let y = corners[i].1 * hy;
        out[i] = PointF {
            X: center.0 + x * c - y * s,
            Y: center.1 + x * s + y * c,
        };
    }
    out
}

unsafe fn draw_motif(
    g: *mut GpGraphics,
    st: &Station,
    w: f32,
    h: f32,
    scale: f32,
    accent: u32,
    weight_in: f32,
) {
    let weight = weight_in.clamp(0.0, 0.9);
    let (ax, ay) = anchor_for(st.place, w, h);
    match st.motif {
        Motif::Disc => {
            let radius = w.min(h) * 0.60;
            fill_disc(g, ax, ay, radius * 1.30, colour(accent, weight * 0.28));
            fill_disc(g, ax, ay, radius, colour(accent, weight));
            stroke_disc(
                g,
                ax,
                ay,
                radius * 1.55,
                1.3 * scale,
                colour(accent, weight * 0.45),
            );
        }
        Motif::Sun => {
            let radius = w.min(h) * 0.34;
            fill_disc(g, ax, ay, radius * 1.7, colour(accent, weight * 0.22));
            fill_disc(g, ax, ay, radius, colour(accent, weight));
            fill_rect(
                g,
                0.0,
                h * 0.74,
                w,
                1.1 * scale,
                colour(accent, weight * 0.55),
            );
            fill_rect(
                g,
                0.0,
                h * 0.82,
                w,
                1.1 * scale,
                colour(accent, weight * 0.35),
            );
        }
        Motif::Rings => {
            for ring in 0..4 {
                let radius = (30.0 + ring as f32 * 26.0) * (w / 176.0);
                let opacity = 1.0 - ring as f32 * 0.20;
                stroke_disc(
                    g,
                    ax,
                    ay,
                    radius,
                    1.3 * scale,
                    colour(accent, weight * opacity),
                );
            }
            let dot = (w * 0.012).max(2.0 * scale);
            fill_disc(g, ax, ay, dot, colour(accent, weight));
        }
        Motif::Bars => {
            let heights = [0.26f32, 0.42, 0.60, 0.34, 0.68, 0.48, 0.30];
            let bar = w * 0.050;
            let gap = (w * 0.84 - bar * 7.0) / 6.0;
            for (i, &height_factor) in heights.iter().enumerate() {
                let x = w * 0.08 + i as f32 * (bar + gap);
                let height = height_factor * h;
                let path = rounded_path(
                    RectF {
                        X: x,
                        Y: h - height,
                        Width: bar,
                        Height: height,
                    },
                    bar * 0.5,
                );
                fill_path(g, path, colour(accent, weight));
                GdipDeletePath(path);
            }
        }
        Motif::Dunes => {
            let front = new_path();
            GdipAddPathBezier(
                front,
                0.0,
                h * 0.70,
                w * 0.25,
                h * 0.56,
                w * 0.44,
                h * 0.84,
                w * 0.64,
                h * 0.68,
            );
            GdipAddPathBezier(
                front,
                w * 0.64,
                h * 0.68,
                w * 0.84,
                h * 0.52,
                w * 0.92,
                h * 0.60,
                w,
                h * 0.64,
            );
            GdipAddPathLine(front, w, h * 0.64, w, h);
            GdipAddPathLine(front, w, h, 0.0, h);
            GdipClosePathFigure(front);
            fill_path(g, front, colour(accent, weight));
            GdipDeletePath(front);
            let back = new_path();
            GdipAddPathBezier(
                back,
                0.0,
                h * 0.85,
                w * 0.30,
                h * 0.73,
                w * 0.54,
                h * 0.95,
                w * 0.80,
                h * 0.81,
            );
            GdipAddPathBezier(
                back,
                w * 0.80,
                h * 0.81,
                w * 0.90,
                h * 0.76,
                w * 0.95,
                h * 0.77,
                w,
                h * 0.79,
            );
            GdipAddPathLine(back, w, h * 0.79, w, h);
            GdipAddPathLine(back, w, h, 0.0, h);
            GdipClosePathFigure(back);
            fill_path(g, back, colour(accent, weight * 0.6));
            GdipDeletePath(back);
        }
        Motif::Peaks => {
            fill_poly(
                g,
                &[
                    PointF { X: 0.0, Y: h },
                    PointF {
                        X: w * 0.30,
                        Y: h * 0.44,
                    },
                    PointF { X: w * 0.62, Y: h },
                ],
                colour(accent, weight),
            );
            fill_poly(
                g,
                &[
                    PointF { X: w * 0.46, Y: h },
                    PointF {
                        X: w * 0.72,
                        Y: h * 0.54,
                    },
                    PointF { X: w, Y: h },
                ],
                colour(accent, weight * 0.6),
            );
            fill_poly(
                g,
                &[
                    PointF { X: w * 0.16, Y: h },
                    PointF {
                        X: w * 0.30,
                        Y: h * 0.44,
                    },
                    PointF { X: w * 0.44, Y: h },
                ],
                colour(accent, weight * 0.4),
            );
        }
        Motif::Grid => {
            let step = w * 0.076;
            let dot = (w * 0.011).max(1.5 * scale);
            let low = matches!(st.place, Place::BottomRight | Place::Bottom);
            for row in 0..3 {
                for col in 0..5 {
                    let x = (if low { w * 0.10 } else { w * 0.50 }) + col as f32 * step;
                    let y = (if low { h * 0.56 } else { h * 0.10 }) + row as f32 * step;
                    let opacity = 1.0 - row as f32 * 0.22;
                    fill_disc(g, x, y, dot, colour(accent, weight * opacity));
                }
            }
        }
        Motif::Rays => {
            for ray in 0..10 {
                let angle = (-55.0 + ray as f32 * 12.0) * std::f32::consts::PI / 180.0;
                let length = w * 1.15;
                let ex = ax + angle.cos() * length;
                let ey = ay + angle.sin() * length;
                let opacity = if ray % 2 == 0 { weight } else { weight * 0.55 };
                let mut pen: *mut GpPen = null_mut();
                GdipCreatePen1(colour(accent, opacity), 1.3 * scale, UnitPixel, &mut pen);
                GdipSetPenStartCap(pen, LineCapRound);
                GdipSetPenEndCap(pen, LineCapRound);
                GdipDrawLine(g, pen, ax, ay, ex, ey);
                GdipDeletePen(pen);
            }
            fill_disc(g, ax, ay, w.min(h) * 0.10, colour(accent, weight * 0.4));
        }
        Motif::Bands => {
            for band in 0..3 {
                let offset = band as f32 * w * 0.18;
                let opacity = weight * (1.0 - band as f32 * 0.22);
                let mut pen: *mut GpPen = null_mut();
                GdipCreatePen1(colour(accent, opacity), w * 0.075, UnitPixel, &mut pen);
                GdipSetPenStartCap(pen, LineCapFlat);
                GdipSetPenEndCap(pen, LineCapFlat);
                GdipDrawLine(
                    g,
                    pen,
                    -w * 0.15 + offset,
                    h * 1.02,
                    w * 0.55 + offset,
                    -h * 0.04,
                );
                GdipDeletePen(pen);
            }
        }
        Motif::Wave => {
            for line in 0..3 {
                let base = h * (0.62 + line as f32 * 0.11);
                let amplitude = h * 0.055;
                let period = w * 0.32;
                let mut pts: [PointF; 65] = [PointF { X: 0.0, Y: 0.0 }; 65];
                for (step, pt) in pts.iter_mut().enumerate() {
                    let x = step as f32 / 64.0 * w;
                    let y = base
                        + (x / period * 2.0 * std::f32::consts::PI + line as f32).sin() * amplitude;
                    *pt = PointF { X: x, Y: y };
                }
                let mut pen: *mut GpPen = null_mut();
                GdipCreatePen1(
                    colour(accent, weight * (1.0 - line as f32 * 0.20)),
                    1.3 * scale,
                    UnitPixel,
                    &mut pen,
                );
                GdipSetPenLineJoin(pen, LineJoinRound);
                GdipDrawLines(g, pen, pts.as_ptr(), 65);
                GdipDeletePen(pen);
            }
        }
        Motif::Blocks => {
            let size = w.min(h) * 0.34;
            let q1 = rotated_square(
                (ax - size * 0.2, ay - size * 0.2),
                size * 1.9,
                size * 1.9,
                -8.0,
            );
            fill_poly(g, &q1, colour(accent, weight * 0.45));
            let q2 = rotated_square((ax, ay), size * 1.6, size * 1.6, 10.0);
            fill_poly(g, &q2, colour(accent, weight));
        }
    }
}

unsafe fn draw_cover(
    g: *mut GpGraphics,
    rect: RectF,
    st: &Station,
    recede: bool,
    scale: f32,
    clip_path: *mut GpPath,
) {
    let mut state = 0u32;
    GdipSaveGraphics(g, &mut state);
    if !clip_path.is_null() {
        GdipSetClipPath(g, clip_path, CombineModeIntersect);
    } else {
        GdipSetClipRect(
            g,
            rect.X,
            rect.Y,
            rect.Width,
            rect.Height,
            CombineModeIntersect,
        );
    }
    GdipTranslateWorldTransform(g, rect.X, rect.Y, MatrixOrderAppend);
    let w = rect.Width;
    let h = rect.Height;
    let from = if recede {
        mix_colour(st.from, K_LIST_SURFACE, K_ROW_RECEDE)
    } else {
        st.from
    };
    let to = if recede {
        mix_colour(st.to, K_LIST_SURFACE, K_ROW_RECEDE)
    } else {
        st.to
    };
    let accent = if recede {
        mix_colour(st.accent, K_LIST_SURFACE, K_ROW_RECEDE)
    } else {
        st.accent
    };
    let rad = st.angle * std::f32::consts::PI / 180.0;
    let dx = rad.sin();
    let dy = -rad.cos();
    let cx = w * 0.5;
    let cy = h * 0.5;
    let half = (dx.abs() * w + dy.abs() * h) * 0.5;
    let p1 = PointF {
        X: cx - dx * half,
        Y: cy - dy * half,
    };
    let p2 = PointF {
        X: cx + dx * half,
        Y: cy + dy * half,
    };
    let mut grad: *mut GpLineGradient = null_mut();
    GdipCreateLineBrush(&p1, &p2, from, to, WrapModeTile, &mut grad);
    GdipFillRectangle(g, grad as *mut GpBrush, 0.0, 0.0, w, h);
    GdipDeleteBrush(grad as *mut GpBrush);
    draw_motif(g, st, w, h, scale, accent, st.weight);
    GdipRestoreGraphics(g, state);
}

unsafe fn icon_pen(color: u32, width: f32) -> *mut GpPen {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(color, width, UnitPixel, &mut pen);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    pen
}

unsafe fn draw_icon_focus(g: *mut GpGraphics, card: RectF, scale: f32, focused: bool) {
    if !focused {
        return;
    }
    let inner = RectF {
        X: card.X + 1.4 * scale,
        Y: card.Y + 1.4 * scale,
        Width: card.Width - 2.8 * scale,
        Height: card.Height - 2.8 * scale,
    };
    let fpath = rounded_path(inner, 3.0 * scale);
    stroke_path(g, fpath, colour(K_ACCENT_INK, 0.75), 1.1 * scale);
    GdipDeletePath(fpath);
}

unsafe fn draw_arrow_head(
    g: *mut GpGraphics,
    cx: f32,
    cy: f32,
    rad: f32,
    angle_deg: f32,
    scale: f32,
    color: u32,
) {
    let a = angle_deg * std::f32::consts::PI / 180.0;
    let (s, c) = a.sin_cos();
    let px = cx + rad * c;
    let py = cy + rad * s;
    let tx = -s;
    let ty = c;
    let nx = -ty;
    let ny = tx;
    let head = 2.2 * scale;
    let half = 1.55 * scale;
    let tip = PointF {
        X: px + tx * head,
        Y: py + ty * head,
    };
    let b1 = PointF {
        X: px + nx * half,
        Y: py + ny * half,
    };
    let b2 = PointF {
        X: px - nx * half,
        Y: py - ny * half,
    };
    fill_poly(g, &[tip, b1, b2], color);
}

unsafe fn draw_renew_icon(g: *mut GpGraphics, card: RectF, scale: f32, color: u32) {
    let cx = card.X + card.Width * 0.5;
    let cy = card.Y + card.Height * 0.5;
    let rad = 2.8 * scale;
    let pen = icon_pen(color, 1.2 * scale);
    let x = cx - rad;
    let y = cy - rad;
    let d = rad * 2.0;
    GdipDrawArc(g, pen, x, y, d, d, 205.0, 125.0);
    GdipDrawArc(g, pen, x, y, d, d, 25.0, 125.0);
    GdipDeletePen(pen);
    draw_arrow_head(g, cx, cy, rad, 330.0, scale, color);
    draw_arrow_head(g, cx, cy, rad, 150.0, scale, color);
}

unsafe fn draw_check_icon(g: *mut GpGraphics, card: RectF, scale: f32, color: u32) {
    let cx = card.X + card.Width * 0.5;
    let cy = card.Y + card.Height * 0.5;
    let pen = icon_pen(color, 1.3 * scale);
    GdipDrawLine(
        g,
        pen,
        cx - 3.0 * scale,
        cy + 0.2 * scale,
        cx - 0.9 * scale,
        cy + 2.3 * scale,
    );
    GdipDrawLine(
        g,
        pen,
        cx - 0.9 * scale,
        cy + 2.3 * scale,
        cx + 3.2 * scale,
        cy - 2.3 * scale,
    );
    GdipDeletePen(pen);
}

unsafe fn draw_fail_icon(g: *mut GpGraphics, card: RectF, scale: f32, color: u32) {
    let cx = card.X + card.Width * 0.5;
    let cy = card.Y + card.Height * 0.5;
    let pen = icon_pen(color, 1.3 * scale);
    GdipDrawLine(g, pen, cx, cy - 3.0 * scale, cx, cy + 0.5 * scale);
    GdipDeletePen(pen);
    fill_disc(g, cx, cy + 2.4 * scale, 0.9 * scale, color);
}

unsafe fn draw_close_icon(g: *mut GpGraphics, card: RectF, scale: f32, color: u32) {
    let pad = 3.0 * scale;
    let pen = icon_pen(color, 1.3 * scale);
    GdipDrawLine(
        g,
        pen,
        card.X + pad,
        card.Y + pad,
        card.X + card.Width - pad,
        card.Y + card.Height - pad,
    );
    GdipDrawLine(
        g,
        pen,
        card.X + card.Width - pad,
        card.Y + pad,
        card.X + pad,
        card.Y + card.Height - pad,
    );
    GdipDeletePen(pen);
}

pub unsafe fn render_popup(
    model: &AppModel,
    now_ms: u64,
    layout: &Layout,
    bgra: *mut u32,
    width: i32,
    height: i32,
) {
    if bgra.is_null() || width <= 0 || height <= 0 {
        return;
    }
    std::ptr::write_bytes(bgra as *mut u8, 0, width as usize * height as usize * 4);
    let scale = width as f32 / 340.0;
    let mut bitmap: *mut GpBitmap = null_mut();
    GdipCreateBitmapFromScan0(
        width,
        height,
        width * 4,
        925707,
        bgra as *const u8,
        &mut bitmap,
    );
    let mut g: *mut GpGraphics = null_mut();
    GdipGetImageGraphicsContext(bitmap as *mut GpImage, &mut g);
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    GdipSetTextRenderingHint(g, TextRenderingHintAntiAliasGridFit);
    GdipSetTextContrast(g, 4);

    fill_rect(g, 0.0, 0.0, width as f32, height as f32, K_PANEL_SURFACE);

    let stations = stations();
    let n = stations.len() as i32;
    let mut station: i32 = if model.playing >= 0 {
        model.playing
    } else {
        model.remembered
    };
    if !(0..n).contains(&station) {
        station = -1;
    }
    let dial_accent = if station >= 0 {
        dial_accent_for_station(&stations[station as usize])
    } else {
        K_ACCENT_INK
    };
    let header = layout.header();
    let dial = layout.volume_dial();
    let head_h = layout.header_height;
    let station_name = model.centre_station();
    let track = model.centre_track();
    let status = model.centre_status(now_ms);
    let mut name_colour = K_INK;
    let mut track_colour = K_MUTED_INK;
    let mut status_colour = K_ACCENT_INK;
    if station >= 0 {
        let st = &stations[station as usize];
        draw_cover(
            g,
            RectF {
                X: 0.0,
                Y: 0.0,
                Width: header.width(),
                Height: head_h,
            },
            st,
            false,
            scale,
            null_mut(),
        );
        name_colour = st.ink;
        track_colour = st.ink;
        status_colour = st.ink;
    } else {
        fill_rect(g, 0.0, 0.0, header.width(), head_h, K_CENTRE_SURFACE);
    }
    if model.focus_control == n {
        let mut pen: *mut GpPen = null_mut();
        GdipCreatePen1(colour(name_colour, 0.85), 1.5 * scale, UnitPixel, &mut pen);
        GdipDrawLine(
            g,
            pen,
            14.0 * scale,
            head_h - 2.0 * scale,
            header.width() - 14.0 * scale,
            head_h - 2.0 * scale,
        );
        GdipDeletePen(pen);
    }

    let mut family: *mut GpFontFamily = null_mut();
    let family_name: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
    GdipCreateFontFamilyFromName(family_name.as_ptr(), null_mut(), &mut family);
    let mut heading: *mut GpFont = null_mut();
    GdipCreateFont(family, 16.0 * scale, FontStyleBold, UnitPixel, &mut heading);
    let mut body: *mut GpFont = null_mut();
    GdipCreateFont(family, 11.5 * scale, FontStyleRegular, UnitPixel, &mut body);
    let mut status_font: *mut GpFont = null_mut();
    GdipCreateFont(
        family,
        10.5 * scale,
        if station >= 0 { 2 } else { 0 },
        UnitPixel,
        &mut status_font,
    );
    let tx = 18.0 * scale;
    let tw = dial.left - 12.0 * scale - tx;
    draw_text(
        g,
        &station_name,
        heading,
        RectF {
            X: tx,
            Y: 16.0 * scale,
            Width: tw,
            Height: 28.0 * scale,
        },
        colour(name_colour, 1.0),
        false,
        true,
    );
    draw_text(
        g,
        &track,
        body,
        RectF {
            X: tx,
            Y: 48.0 * scale,
            Width: tw,
            Height: 24.0 * scale,
        },
        colour(track_colour, 1.0),
        false,
        true,
    );
    draw_text(
        g,
        &status,
        status_font,
        RectF {
            X: tx,
            Y: 78.0 * scale,
            Width: tw,
            Height: 22.0 * scale,
        },
        colour(status_colour, 1.0),
        false,
        true,
    );

    // Circular volume dial.
    {
        let cx = (dial.left + dial.right) * 0.5;
        let cy = (dial.top + dial.bottom) * 0.5;
        let dial_w = dial.width();
        let disc_r = dial_w * (29.0 / 60.0);
        let ring_r = dial_w * (22.0 / 60.0);
        let ring_w = 5.0 * scale;
        fill_disc(g, cx, cy, disc_r, K_PANEL_SURFACE);
        let mut track_pen: *mut GpPen = null_mut();
        GdipCreatePen1(K_VOLUME_TRACK, ring_w, UnitPixel, &mut track_pen);
        GdipDrawEllipse(
            g,
            track_pen,
            cx - ring_r,
            cy - ring_r,
            ring_r * 2.0,
            ring_r * 2.0,
        );
        GdipDeletePen(track_pen);
        let shown = model.volume.clamp(0, 100);
        if shown > 0 {
            let mut fill: *mut GpPen = null_mut();
            GdipCreatePen1(dial_accent, ring_w, UnitPixel, &mut fill);
            GdipSetPenStartCap(fill, LineCapRound);
            GdipSetPenEndCap(fill, LineCapRound);
            if shown >= 100 {
                GdipDrawEllipse(
                    g,
                    fill,
                    cx - ring_r,
                    cy - ring_r,
                    ring_r * 2.0,
                    ring_r * 2.0,
                );
            } else {
                GdipDrawArc(
                    g,
                    fill,
                    cx - ring_r,
                    cy - ring_r,
                    ring_r * 2.0,
                    ring_r * 2.0,
                    -90.0,
                    360.0 * shown as f32 / 100.0,
                );
            }
            GdipDeletePen(fill);
        }
        let angle = (-90.0 + 360.0 * shown as f32 / 100.0) * std::f32::consts::PI / 180.0;
        let kx = cx + angle.cos() * ring_r;
        let ky = cy + angle.sin() * ring_r;
        let knob_r = 3.2 * scale;
        fill_disc(g, kx, ky, knob_r, K_INK);
        let mut knob_edge: *mut GpPen = null_mut();
        GdipCreatePen1(dial_accent, 2.0 * scale, UnitPixel, &mut knob_edge);
        GdipDrawEllipse(
            g,
            knob_edge,
            kx - knob_r,
            ky - knob_r,
            knob_r * 2.0,
            knob_r * 2.0,
        );
        GdipDeletePen(knob_edge);
        if model.focus_control == n + 1 {
            let fr = dial_w * 0.5;
            let mut focus: *mut GpPen = null_mut();
            GdipCreatePen1(dial_accent, 1.5 * scale, UnitPixel, &mut focus);
            GdipDrawEllipse(g, focus, cx - fr, cy - fr, fr * 2.0, fr * 2.0);
            GdipDeletePen(focus);
        }
        let mut dial_font: *mut GpFont = null_mut();
        GdipCreateFont(
            family,
            12.0 * scale,
            FontStyleBold,
            UnitPixel,
            &mut dial_font,
        );
        let percent = format!("{}%", shown);
        draw_text(
            g,
            &percent,
            dial_font,
            RectF {
                X: cx - ring_r,
                Y: cy - 12.0 * scale,
                Width: ring_r * 2.0,
                Height: 24.0 * scale,
            },
            K_INK,
            false,
            false,
        );
        GdipDeleteFont(dial_font);
    }

    // Quiet borderless Renew and Close icons in the top-right corner.
    {
        let idle = colour(name_colour, 0.58);
        let active = colour(name_colour, 0.82);
        let renew_r = layout.renew_button();
        let renew_card = RectF {
            X: renew_r.left,
            Y: renew_r.top,
            Width: renew_r.width(),
            Height: renew_r.height(),
        };
        draw_icon_focus(g, renew_card, scale, model.focus_control == n + 2);
        let result_shown = now_ms < model.renew_until_ms;
        match model.renew_state {
            RenewState::Renewing => draw_renew_icon(g, renew_card, scale, active),
            RenewState::Updated if result_shown => draw_check_icon(g, renew_card, scale, active),
            RenewState::Failed if result_shown => draw_fail_icon(g, renew_card, scale, active),
            _ => draw_renew_icon(g, renew_card, scale, idle),
        }
        let close_r = layout.close_button();
        let close_card = RectF {
            X: close_r.left,
            Y: close_r.top,
            Width: close_r.width(),
            Height: close_r.height(),
        };
        draw_icon_focus(g, close_card, scale, model.focus_control == n + 3);
        draw_close_icon(g, close_card, scale, idle);
    }

    // Station list.
    let list = layout.list();
    fill_rect(
        g,
        list.left,
        list.top,
        list.width(),
        list.height(),
        K_LIST_SURFACE,
    );
    let mut saved = 0u32;
    GdipSaveGraphics(g, &mut saved);
    GdipSetClipRect(
        g,
        list.left,
        list.top,
        list.width(),
        list.height(),
        CombineModeIntersect,
    );
    let mut first = (layout.scroll / layout.row_height).floor() as i32;
    if first < 0 {
        first = 0;
    }
    let mut row_font: *mut GpFont = null_mut();
    GdipCreateFont(
        family,
        11.5 * scale,
        FontStyleBold,
        UnitPixel,
        &mut row_font,
    );
    for i in first..n {
        let r = layout.row_rect(i);
        if r.top >= list.bottom {
            break;
        }
        if r.bottom <= list.top {
            continue;
        }
        let marked = model.square_marked(i);
        let focused = model.focus_control == i;
        let st = &stations[i as usize];
        let gap = 2.0 * scale;
        let card = RectF {
            X: r.left + 8.0 * scale,
            Y: r.top + gap,
            Width: r.width() - 14.0 * scale,
            Height: r.height() - 2.0 * gap,
        };
        let path = rounded_path(card, 7.0 * scale);
        draw_cover(g, card, st, !marked, scale, path);
        if marked {
            stroke_path(g, path, st.ink, 2.0 * scale);
        }
        if focused {
            let inner = RectF {
                X: card.X + 3.0 * scale,
                Y: card.Y + 3.0 * scale,
                Width: card.Width - 6.0 * scale,
                Height: card.Height - 6.0 * scale,
            };
            let fpath = rounded_path(inner, 5.0 * scale);
            stroke_path(g, fpath, K_ACCENT_INK, 1.5 * scale);
            GdipDeletePath(fpath);
        }
        draw_text(
            g,
            &st.name,
            row_font,
            RectF {
                X: card.X + 14.0 * scale,
                Y: card.Y,
                Width: card.Width - 22.0 * scale,
                Height: card.Height,
            },
            colour(st.ink, 1.0),
            false,
            true,
        );
        GdipDeletePath(path);
    }
    GdipDeleteFont(row_font);
    GdipRestoreGraphics(g, saved);

    // Scrollbar thumb.
    if layout.max_scroll() > 0.0 {
        let sx = list.right - layout.scrollbar + 3.0 * scale;
        let sw = 4.0 * scale;
        let top = list.top + 5.0 * scale;
        let track_h = list.height() - 10.0 * scale;
        let thumb_h = (32.0 * scale)
            .max(layout.view_height() * layout.view_height() / layout.content_height());
        let denom = layout.max_scroll();
        let pos = if denom > 0.0 {
            layout.scroll / denom * (track_h - thumb_h)
        } else {
            0.0
        };
        let thumb = rounded_path(
            RectF {
                X: sx,
                Y: top + pos,
                Width: sw,
                Height: thumb_h,
            },
            sw * 0.5,
        );
        fill_path(g, thumb, 0x96C4CEDC);
        GdipDeletePath(thumb);
    }

    // Edge.
    let mut edge: *mut GpPen = null_mut();
    GdipCreatePen1(K_PANEL_LINE, 1.0, UnitPixel, &mut edge);
    GdipDrawRectangle(g, edge, 0.5, 0.5, width as f32 - 1.0, height as f32 - 1.0);
    GdipDeletePen(edge);

    GdipDeleteFont(heading);
    GdipDeleteFont(body);
    GdipDeleteFont(status_font);
    GdipDeleteFontFamily(family);
    GdipDeleteGraphics(g);
    GdipDisposeImage(bitmap as *mut GpImage);
}
