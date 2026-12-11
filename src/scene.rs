//! The cover drawn on each station's card.
//!
//! A cover is a two-colour wash with one geometric motif at its edge, and an ink
//! colour for the station's name. The 27 stations the app has been tested with
//! have a hand-picked cover each; a station outside that set gets one derived
//! from its address, so every card carries art. The covers are data in this file,
//! not image files: `paint` builds the motif from the card's size every frame.
//!
//! The rules that keep the board readable are tested here: no two known covers
//! are the same, and every name clears a 4.5:1 contrast floor against the colours
//! its cover can put behind it.

use std::sync::OnceLock;

use rune::{Color, LineCap, Path, Shape};

/// The contrast floor for a station's name against its cover, in the WCAG AA
/// sense for normal text.
pub const CONTRAST_FLOOR: f32 = 4.5;

/// The geometric shape a cover draws at its edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Motif {
    /// A filled disc running off a corner.
    Disc,
    /// A sun low over two horizon lines.
    Sun,
    /// Concentric rings around a point off the card.
    Rings,
    /// A row of bars of uneven height along the bottom.
    Bars,
    /// Two soft dune bands across the bottom.
    Dunes,
    /// Two or three peaks along the bottom.
    Peaks,
    /// A grid of dots in a corner.
    Grid,
    /// Rays out of a corner.
    Rays,
    /// Three wide diagonal bands across a corner.
    Bands,
    /// Three shallow waves across the lower half.
    Wave,
    /// Two overlapping rounded blocks in a corner.
    Blocks,
}

/// Where a motif sits on the card. Every placement keeps the middle of the card,
/// where the name sits, calm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Left,
    Right,
    Bottom,
}

/// One station's cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    /// The wash's first colour.
    pub from: Color,
    /// The wash's second colour.
    pub to: Color,
    /// The motif's colour.
    pub accent: Color,
    /// The colour of the station's name.
    pub ink: Color,
    /// The wash's direction in degrees, CSS convention: 0 is bottom to top, 180
    /// is top to bottom.
    pub angle: f32,
    pub motif: Motif,
    pub place: Place,
    /// The strongest alpha the motif uses, as a fraction of the accent.
    pub weight: f32,
}

impl Scene {
    /// The worst contrast a name can meet on this cover: the wash's middle, and
    /// that middle mixed with the accent at the motif's strongest. Whichever is
    /// worse for the ink is the one the floor is held against.
    pub fn worst_contrast(&self) -> f32 {
        let middle = self.from.mix(self.to, 0.5);
        contrast(self.ink, middle).min(contrast(self.ink, middle.mix(self.accent, self.weight)))
    }
}

/// One known station: the fragments that find it, and its cover.
pub struct Known {
    /// Lowercase fragments of the station's title or address, most distinctive
    /// first.
    pub keys: &'static [&'static str],
    pub scene: Scene,
}

/// The stations with a hand-picked cover.
///
/// One station per line, so the table reads beside the same table in
/// `design.md`. The comment on each row says what the station plays, and where
/// that came from; `every_cards_name_meets_the_contrast_floor` checks the
/// colours.
#[rustfmt::skip]
pub fn known() -> &'static [Known] {
    static KNOWN: OnceLock<Vec<Known>> = OnceLock::new();
    KNOWN.get_or_init(|| {
        vec![
            // 70s funk/soul crate: soul, electro, hip hop (size-radio.com).
            known_station(&["size radio", "atr1e8aswa5tv"], "#3A160D", "#6E2A0F", "#DA862D", "#FFF4E4", 200.0, Motif::Disc, Place::TopRight, 0.42),
            // Film and television soundtracks (cinemix.us).
            known_station(&["cinemix", "torontocast.com:1190"], "#101218", "#241A28", "#C9A45C", "#FFF6E8", 170.0, Motif::Rays, Place::TopLeft, 0.34),
            // Hit dance music, remixes and DJ sets (zeno.fm).
            known_station(&["dance fm", "cygwwun7a5zuv"], "#2A0F55", "#5C1770", "#FF4FD8", "#FFF0FB", 210.0, Motif::Bars, Place::Bottom, 0.42),
            // freeCodeCamp: instrumental downtempo for coding.
            known_station(&["code radio", "coderadio"], "#0C1A1A", "#102A26", "#3AC990", "#E8FFF4", 190.0, Motif::Grid, Place::TopRight, 0.34),
            // Dance, eurodance, trance, hands-up, 90s to today (generation.dance).
            known_station(&["generation dance", "generationdance"], "#131848", "#2335A0", "#4EB8D1", "#F0FAFF", 220.0, Motif::Rays, Place::BottomLeft, 0.34),
            // Ambient and downtempo beats, chilled (SomaFM groove salad).
            known_station(&["groove salad", "groovesalad"], "#E6EBD9", "#B7C79A", "#6F8A4A", "#1C2A16", 200.0, Motif::Dunes, Place::Bottom, 0.30),
            // Dance, house, deep house, trance (dancewave.online).
            known_station(&["dance wave", "dancewave"], "#06263A", "#0A4E68", "#40B3C2", "#EAFDFF", 190.0, Motif::Wave, Place::Bottom, 0.36),
            // A personal channel on the Russian 101.ru directory.
            known_station(&["101.ru"], "#390D13", "#72161C", "#C08A55", "#FFF0E6", 200.0, Motif::Blocks, Place::BottomRight, 0.40),
            // A private Icecast host that played soul and boogie.
            known_station(&["radioboss", "185.64.76.49"], "#1B1B1F", "#2E2C35", "#C9A227", "#F5F0E2", 180.0, Motif::Disc, Place::Right, 0.34),
            // Mellow seventies album rock (SomaFM left coast 70s).
            known_station(&["left coast", "seventies"], "#F8E9C9", "#E7B25E", "#C4472E", "#2A1A0E", 195.0, Motif::Sun, Place::TopRight, 0.34),
            // Deep ambient, experimental and space music (SomaFM deep space one).
            known_station(&["deep space one", "deepspaceone"], "#060A1C", "#141040", "#8A6CFF", "#EDE9FF", 170.0, Motif::Rings, Place::Right, 0.38),
            // Atmospheric textures with minimal beats (SomaFM drone zone).
            known_station(&["drone zone", "dronezone"], "#232F39", "#37444F", "#95B0BF", "#EFF5F8", 185.0, Motif::Rings, Place::Left, 0.30),
            // Spaced-out ambient and mid-tempo electronica (SomaFM space station).
            known_station(&["space station", "spacestation"], "#091026", "#161D48", "#58B5CD", "#E9F3FF", 200.0, Motif::Grid, Place::BottomLeft, 0.36),
            // Music for hacking, electronic (SomaFM def con radio).
            known_station(&["def con", "defcon"], "#0A0A0B", "#151719", "#75BF2B", "#EFFFE0", 180.0, Motif::Bands, Place::BottomLeft, 0.38),
            // Music from Celtic roots and branches (SomaFM thistle radio).
            known_station(&["thistle"], "#1A2A21", "#2C3D28", "#8FA96B", "#F0F5E8", 200.0, Motif::Dunes, Place::Bottom, 0.34),
            // Indie folk, alt-folk and folk classics (SomaFM folk forward).
            known_station(&["folk forward", "folkfwd"], "#2C221A", "#5A3D22", "#B69666", "#FFF3E0", 205.0, Motif::Peaks, Place::Bottom, 0.40),
            // Progressive house and trance (SomaFM the trip).
            known_station(&["the trip", "thetrip"], "#190B38", "#31196A", "#B06CFF", "#F2ECFF", 200.0, Motif::Rings, Place::Right, 0.38),
            // Instrumental hip hop, future soul, liquid trap (SomaFM fluid).
            known_station(&["fluid"], "#0B282C", "#11464B", "#46BAA0", "#E8FFF8", 195.0, Motif::Wave, Place::Bottom, 0.36),
            // Desi-influenced Asian world beats (SomaFM suburbs of goa).
            known_station(&["suburbs of goa", "suburbsofgoa"], "#2A0D2E", "#6A2434", "#D1924F", "#FFF0E0", 190.0, Motif::Rays, Place::TopRight, 0.38),
            // Reggae, ska and rocksteady classics (SomaFM reggae).
            known_station(&["reggae"], "#0D1F12", "#1E3A1C", "#C2A13E", "#F2FFE8", 200.0, Motif::Bands, Place::BottomRight, 0.40),
            // Bachelor pad, playful exotica, vintage (SomaFM illinois street lounge).
            known_station(&["illinois", "illstreet"], "#E2EFEA", "#A7CEC6", "#E4765E", "#12302C", 195.0, Motif::Blocks, Place::BottomRight, 0.36),
            // NASA and space explorers, ambient electronic (SomaFM mission control).
            known_station(&["mission control", "missioncontrol"], "#0A192C", "#102C4A", "#F3843C", "#E9F2FF", 185.0, Motif::Disc, Place::TopRight, 0.38),
            // Chill, camping and bootleg mixes (SomaFM chillits).
            known_station(&["chillits"], "#231031", "#4A2342", "#E48D6E", "#FFF0F0", 200.0, Motif::Dunes, Place::Bottom, 0.38),
            // Black to doom, thrash to sludge, industrial (SomaFM metal detector).
            known_station(&["metal detector", "somafm.com/metal"], "#0B0B0D", "#1D1416", "#C2283A", "#F5EDED", 180.0, Motif::Peaks, Place::Bottom, 0.42),
            // BAGeL Radio's address is Black Rock FM: eclectic, from the playa.
            known_station(&["bagel", "brfm", "black rock"], "#1B0D23", "#3E1B33", "#E3703A", "#FFF0E8", 200.0, Motif::Sun, Place::Right, 0.40),
            // Americana roots for cowhands and cowpokes (SomaFM boot liquor).
            known_station(&["boot liquor", "bootliquor"], "#241A12", "#3E2C1B", "#C08A4E", "#FFF4E4", 195.0, Motif::Bands, Place::Bottom, 0.38),
            // SomaFM's eclectic holiday mix (xmas in frisko).
            known_station(&["xmas in frisko", "xmasinfrisko"], "#0D2417", "#143320", "#D93A3A", "#F5FFF0", 190.0, Motif::Rays, Place::TopRight, 0.38),
        ]
    })
}

/// The cover for a station, by its title and address.
///
/// A station the app was built with gets its own; anything else gets one derived
/// from its address, so a playlist of strangers still shows a board of covers
/// and never a bare box.
pub fn for_station(title: &str, address: &str) -> Scene {
    let haystack = format!("{title} {address}").to_lowercase();
    for known in known() {
        if known.keys.iter().any(|key| haystack.contains(key)) {
            return known.scene;
        }
    }
    derived(address)
}

/// A cover for a station nobody has drawn yet: the address picks a hue, a motif,
/// a placement and an angle, so the same station looks the same every session.
fn derived(address: &str) -> Scene {
    let hash = hash(address);
    let base = derived_bases()[(hash % 12) as usize];
    Scene {
        motif: MOTIFS[((hash >> 8) % 11) as usize],
        place: PLACES[((hash >> 16) % 7) as usize],
        angle: ANGLES[((hash >> 24) % 5) as usize],
        weight: 0.30,
        ..base
    }
}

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

const ANGLES: [f32; 5] = [170.0, 185.0, 195.0, 200.0, 210.0];

/// Dark washes for stations with no hand-picked cover, drawn from the known
/// covers so every one already clears the contrast floor with white ink.
#[rustfmt::skip]
fn derived_bases() -> &'static [Scene] {
    static BASES: OnceLock<Vec<Scene>> = OnceLock::new();
    BASES.get_or_init(|| {
        vec![
            scene("#3A160D", "#6E2A0F", "#DA862D", "#FFF4E4", 200.0, Motif::Disc, Place::TopRight, 0.30),
            scene("#2A0F55", "#5C1770", "#FF4FD8", "#FFF0FB", 210.0, Motif::Bars, Place::Bottom, 0.30),
            scene("#0C1A1A", "#102A26", "#3AC990", "#E8FFF4", 190.0, Motif::Grid, Place::TopRight, 0.30),
            scene("#131848", "#2335A0", "#4EB8D1", "#F0FAFF", 220.0, Motif::Rays, Place::BottomLeft, 0.30),
            scene("#231031", "#4A2342", "#E48D6E", "#FFF0F0", 200.0, Motif::Dunes, Place::Bottom, 0.30),
            scene("#0D1F12", "#1E3A1C", "#C2A13E", "#F2FFE8", 200.0, Motif::Bands, Place::BottomRight, 0.30),
            scene("#390D13", "#72161C", "#C08A55", "#FFF0E6", 200.0, Motif::Blocks, Place::BottomRight, 0.30),
            scene("#0A192C", "#102C4A", "#F3843C", "#E9F2FF", 185.0, Motif::Disc, Place::TopRight, 0.30),
            scene("#1B0D23", "#3E1B33", "#E3703A", "#FFF0E8", 200.0, Motif::Sun, Place::Right, 0.30),
            scene("#232F39", "#37444F", "#95B0BF", "#EFF5F8", 185.0, Motif::Rings, Place::Left, 0.30),
            scene("#2C221A", "#5A3D22", "#B69666", "#FFF3E0", 205.0, Motif::Peaks, Place::Bottom, 0.30),
            scene("#0B0B0D", "#1D1416", "#C2283A", "#F5EDED", 180.0, Motif::Peaks, Place::Bottom, 0.30),
        ]
    })
}

/// FNV-1a over the address. Any stable hash will do; this one is four lines and
/// has no dependency.
fn hash(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The motif, drawn over the wash, in the card's own points.
pub fn paint(scene: Scene, [w, h]: [f32; 2]) -> Shape {
    let accent = scene.accent;
    let weight = scene.weight.clamp(0.0, 0.9);
    let [ax, ay] = anchor(scene.place, w, h);
    let mut shape = Shape::new();

    match scene.motif {
        Motif::Disc => {
            let radius = w.min(h) * 0.60;
            shape = shape
                .fill(disc([ax, ay], radius * 1.30), accent.alpha(weight * 0.28))
                .fill(disc([ax, ay], radius), accent.alpha(weight))
                .stroke_with(
                    disc([ax, ay], radius * 1.55),
                    true,
                    1.3,
                    LineCap::Round,
                    accent.alpha(weight * 0.45),
                );
        }
        Motif::Sun => {
            let radius = w.min(h) * 0.34;
            shape = shape
                .fill(disc([ax, ay], radius * 1.7), accent.alpha(weight * 0.22))
                .fill(disc([ax, ay], radius), accent.alpha(weight))
                .rect([0.0, h * 0.74, w, 1.1], accent.alpha(weight * 0.55))
                .rect([0.0, h * 0.82, w, 1.1], accent.alpha(weight * 0.35));
        }
        Motif::Rings => {
            for ring in 0..4 {
                let radius = (30.0 + ring as f32 * 26.0) * (w / 176.0);
                let opacity = weight * (1.0 - ring as f32 * 0.20);
                shape = shape.stroke_with(
                    disc([ax, ay], radius),
                    true,
                    1.3,
                    LineCap::Round,
                    accent.alpha(opacity),
                );
            }
            let dot = (w * 0.012).max(2.0);
            shape = shape.fill(disc([ax, ay], dot), accent.alpha(weight));
        }
        Motif::Bars => {
            let heights = [0.26, 0.42, 0.60, 0.34, 0.68, 0.48, 0.30];
            let bar = w * 0.050;
            let gap = (w * 0.84 - bar * heights.len() as f32) / (heights.len() - 1) as f32;
            for (index, portion) in heights.iter().enumerate() {
                let x = w * 0.08 + index as f32 * (bar + gap);
                let height = portion * h;
                let opacity = weight;
                shape = shape.rounded_rect(
                    [x, h - height, bar, height],
                    bar / 2.0,
                    accent.alpha(opacity),
                );
            }
        }
        Motif::Dunes => {
            let front = Path::new()
                .move_to([0.0, h * 0.70])
                .cubic_to(
                    [w * 0.25, h * 0.56],
                    [w * 0.44, h * 0.84],
                    [w * 0.64, h * 0.68],
                )
                .cubic_to([w * 0.84, h * 0.52], [w * 0.92, h * 0.60], [w, h * 0.64])
                .line_to([w, h])
                .line_to([0.0, h])
                .close();
            let back = Path::new()
                .move_to([0.0, h * 0.85])
                .cubic_to(
                    [w * 0.30, h * 0.73],
                    [w * 0.54, h * 0.95],
                    [w * 0.80, h * 0.81],
                )
                .cubic_to([w * 0.90, h * 0.76], [w * 0.95, h * 0.77], [w, h * 0.79])
                .line_to([w, h])
                .line_to([0.0, h])
                .close();
            shape = shape
                .fill_path(&front, accent.alpha(weight))
                .fill_path(&back, accent.alpha(weight * 0.6));
        }
        Motif::Peaks => {
            shape = shape
                .fill(
                    vec![[0.0, h], [w * 0.30, h * 0.44], [w * 0.62, h]],
                    accent.alpha(weight),
                )
                .fill(
                    vec![[w * 0.46, h], [w * 0.72, h * 0.54], [w, h]],
                    accent.alpha(weight * 0.6),
                )
                .fill(
                    vec![[w * 0.16, h], [w * 0.30, h * 0.44], [w * 0.44, h]],
                    accent.alpha(weight * 0.4),
                );
        }
        Motif::Grid => {
            let step = w * 0.076;
            let dot = (w * 0.011).max(1.5);
            let low = matches!(scene.place, Place::BottomRight | Place::Bottom);
            for row in 0..3 {
                for column in 0..5 {
                    let x = if low { w * 0.10 } else { w * 0.50 } + column as f32 * step;
                    let y = if low { h * 0.56 } else { h * 0.10 } + row as f32 * step;
                    let opacity = weight * (1.0 - row as f32 * 0.22);
                    shape = shape.fill(disc([x, y], dot), accent.alpha(opacity));
                }
            }
        }
        Motif::Rays => {
            for ray in 0..10 {
                let angle = (-55.0 + ray as f32 * 12.0).to_radians();
                let length = w * 1.15;
                let end = [ax + angle.cos() * length, ay + angle.sin() * length];
                let opacity = if ray % 2 == 0 { weight } else { weight * 0.55 };
                shape = shape.line([ax, ay], end, 1.3, LineCap::Round, accent.alpha(opacity));
            }
            shape = shape.fill(disc([ax, ay], w.min(h) * 0.10), accent.alpha(weight * 0.4));
        }
        Motif::Bands => {
            for band in 0..3 {
                let offset = band as f32 * w * 0.18;
                shape = shape.line(
                    [-w * 0.15 + offset, h * 1.02],
                    [w * 0.55 + offset, -h * 0.04],
                    w * 0.075,
                    LineCap::Butt,
                    accent.alpha(weight * (1.0 - band as f32 * 0.22)),
                );
            }
        }
        Motif::Wave => {
            for line in 0..3 {
                let base = h * (0.62 + line as f32 * 0.11);
                let amplitude = h * 0.055;
                let period = w * 0.32;
                let points: Vec<[f32; 2]> = (0..=64)
                    .map(|step| {
                        let x = step as f32 / 64.0 * w;
                        let y = base
                            + (x / period * std::f32::consts::TAU + line as f32).sin() * amplitude;
                        [x, y]
                    })
                    .collect();
                shape = shape.stroke(
                    points,
                    1.3,
                    accent.alpha(weight * (1.0 - line as f32 * 0.20)),
                );
            }
        }
        Motif::Blocks => {
            let size = w.min(h) * 0.34;
            shape = shape
                .fill(
                    rotated_rect(
                        [ax - size * 0.2, ay - size * 0.2],
                        size * 1.9,
                        size * 1.9,
                        -8.0,
                    ),
                    accent.alpha(weight * 0.45),
                )
                .fill(
                    rotated_rect([ax, ay], size * 1.6, size * 1.6, 10.0),
                    accent.alpha(weight),
                );
        }
    }
    shape
}

/// A filled circle, as a polygon: 40 points is smooth at any card size.
fn disc(center: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    const POINTS: usize = 40;
    (0..POINTS)
        .map(|index| {
            let angle = index as f32 / POINTS as f32 * std::f32::consts::TAU;
            [
                center[0] + radius * angle.cos(),
                center[1] + radius * angle.sin(),
            ]
        })
        .collect()
}

/// A square centred on `center`, turned by `degrees`.
fn rotated_rect(center: [f32; 2], width: f32, height: f32, degrees: f32) -> Vec<[f32; 2]> {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let half = [width / 2.0, height / 2.0];
    [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .iter()
        .map(|[x, y]| {
            let [x, y] = [x * half[0], y * half[1]];
            [center[0] + x * cos - y * sin, center[1] + x * sin + y * cos]
        })
        .collect()
}

/// Where a motif's centre sits, in the card's points. A corner placement sits
/// just off the corner, so the motif runs off the card rather than floating in it.
fn anchor(place: Place, w: f32, h: f32) -> [f32; 2] {
    let (x, y) = match place {
        Place::TopLeft => (0.06, 0.04),
        Place::TopRight => (0.94, 0.04),
        Place::BottomLeft => (0.08, 0.96),
        Place::BottomRight => (0.92, 0.96),
        Place::Left => (-0.10, 0.50),
        Place::Right => (1.10, 0.50),
        Place::Bottom => (0.5, 1.04),
    };
    [x * w, y * h]
}

/// The WCAG contrast ratio between two colours.
pub fn contrast(a: Color, b: Color) -> f32 {
    let (light, dark) = if a.luminance() > b.luminance() {
        (a.luminance(), b.luminance())
    } else {
        (b.luminance(), a.luminance())
    };
    (light + 0.05) / (dark + 0.05)
}

/// A known station's row.
#[allow(clippy::too_many_arguments)]
fn known_station(
    keys: &'static [&'static str],
    from: &str,
    to: &str,
    accent: &str,
    ink: &str,
    angle: f32,
    motif: Motif,
    place: Place,
    weight: f32,
) -> Known {
    Known {
        keys,
        scene: scene(from, to, accent, ink, angle, motif, place, weight),
    }
}

#[allow(clippy::too_many_arguments)]
fn scene(
    from: &str,
    to: &str,
    accent: &str,
    ink: &str,
    angle: f32,
    motif: Motif,
    place: Place,
    weight: f32,
) -> Scene {
    Scene {
        from: colour(from),
        to: colour(to),
        accent: colour(accent),
        ink: colour(ink),
        angle,
        motif,
        place,
        weight,
    }
}

/// A colour written in the table. A malformed literal is a bug in this file, and
/// the first frame says so rather than painting the wrong cover.
fn colour(hex: &str) -> Color {
    rune::color::hex(hex).expect("a cover colour is written as #rrggbb")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: every known station has a background of its own
    #[test]
    fn every_known_station_has_a_background_of_its_own() {
        let mut seen: Vec<(String, String, String, Motif, Place)> = Vec::new();
        for known in known() {
            let scene = for_station(known.keys[0], "");
            let id = (
                scene.from.hex(),
                scene.to.hex(),
                scene.accent.hex(),
                scene.motif,
                scene.place,
            );
            assert!(
                !seen.contains(&id),
                "{} reuses the cover of an earlier station",
                known.keys[0]
            );
            seen.push(id);
        }
        assert_eq!(seen.len(), 27, "the table lost a station");
    }

    #[test]
    fn each_key_finds_its_own_station() {
        for known in known() {
            for key in known.keys {
                let scene = for_station(key, "");
                assert_eq!(
                    scene.accent.hex(),
                    known.scene.accent.hex(),
                    "{key} does not find its own cover"
                );
            }
        }
    }

    /// Scenario: a station the app was not built with still gets a background
    #[test]
    fn a_station_the_app_was_not_built_with_still_gets_a_background() {
        let first = for_station("A Stranger", "https://example.test/live");
        let again = for_station("A Stranger", "https://example.test/live");
        assert_eq!(
            first.from.hex(),
            again.from.hex(),
            "the cover is not stable"
        );
        assert_eq!(first.motif, again.motif);
        assert_ne!(first.from.hex(), first.to.hex(), "the wash is flat");

        let mut distinct = std::collections::HashSet::new();
        for step in 0..24 {
            let scene = for_station("Stranger", &format!("https://example.test/{step}"));
            distinct.insert((scene.from.hex(), scene.motif, scene.place));
        }
        assert!(
            distinct.len() > 12,
            "unknown stations land on the same few covers: {}",
            distinct.len()
        );
    }

    /// Scenario: every card's name meets the contrast floor
    #[test]
    fn every_cards_name_meets_the_contrast_floor() {
        for known in known() {
            let worst = known.scene.worst_contrast();
            assert!(
                worst >= CONTRAST_FLOOR,
                "{} is {worst:.2}:1, below {CONTRAST_FLOOR}",
                known.keys[0]
            );
        }
        for step in 0..48 {
            let scene = for_station("Stranger", &format!("https://example.test/{step}"));
            let worst = scene.worst_contrast();
            assert!(
                worst >= CONTRAST_FLOOR,
                "a derived cover at {step} is {worst:.2}:1"
            );
        }
    }

    #[test]
    fn every_motif_draws_at_any_card_size() {
        for motif in MOTIFS {
            let scene = scene(
                "#101218",
                "#241A28",
                "#C9A45C",
                "#FFF6E8",
                180.0,
                motif,
                Place::TopRight,
                0.38,
            );
            for size in [[176.0, 92.0], [40.0, 20.0]] {
                assert!(!paint(scene, size).is_empty(), "{motif:?} draws nothing");
            }
        }
    }
}
