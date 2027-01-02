//! Colours: the accent taken from the wallpaper and the palettes built from it.
use crate::tokens::AILUNE;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

pub const fn rgb(hex: u32) -> Color {
    Color { r: ((hex >> 16) & 255) as f32 / 255.0, g: ((hex >> 8) & 255) as f32 / 255.0, b: (hex & 255) as f32 / 255.0, a: 1.0 }
}

impl Color {
    pub const WHITE: Color = rgb(0xffffff);
    pub const BLACK: Color = rgb(0);
    pub const fn alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }
    pub fn mix(self, o: Color, t: f32) -> Color {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Color { r: m(self.r, o.r), g: m(self.g, o.g), b: m(self.b, o.b), a: m(self.a, o.a) }
    }
    pub fn luminance(self) -> f32 {
        let f = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        0.2126 * f(self.r) + 0.7152 * f(self.g) + 0.0722 * f(self.b)
    }
    pub fn contrast(self, o: Color) -> f32 {
        let (a, b) = (self.luminance(), o.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    pub fn hsl(self) -> (f32, f32, f32) {
        let (mx, mn) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        let (l, d) = ((mx + mn) / 2.0, mx - mn);
        if d < 1e-5 {
            return (0.0, 0.0, l);
        }
        let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-5);
        let h = if mx == self.r {
            ((self.g - self.b) / d).rem_euclid(6.0)
        } else if mx == self.g {
            (self.b - self.r) / d + 2.0
        } else {
            (self.r - self.g) / d + 4.0
        };
        (h * 60.0, s.min(1.0), l)
    }
    pub fn from_hsl(h: f32, s: f32, l: f32) -> Color {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let hp = h.rem_euclid(360.0) / 60.0;
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r, g, b) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        Color { r: r + m, g: g + m, b: b + m, a: 1.0 }
    }
    pub fn hex(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02x}{:02x}{:02x}", q(self.r), q(self.g), q(self.b))
    }
    /// As style sheets write it: `rgb(47, 124, 246)`.
    pub fn css_rgb(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("rgb({}, {}, {})", q(self.r), q(self.g), q(self.b))
    }
    /// As style sheets write it: `hsl(217, 92%, 57%)`.
    pub fn css_hsl(self) -> String {
        let (h, s, l) = self.hsl();
        // A hue of 359.6 is a red again.
        format!("hsl({}, {}%, {}%)", h.round() as u32 % 360, (s * 100.0).round() as u32, (l * 100.0).round() as u32)
    }
    pub fn parse(s: &str) -> Option<Color> {
        let h = s.trim().trim_start_matches('#');
        (h.len() == 6).then(|| u32::from_str_radix(h, 16).ok()).flatten().map(rgb)
    }
}

/// The hue covering the most of an image, weighted towards colours that read as colours.
/// `None` for a grey image.
pub fn accent(rgba: &[u8]) -> Option<Color> {
    let h = Hues::of(rgba, 0.0..=1.0);
    let i = (0..36).max_by(|&a, &b| h.smooth(a).total_cmp(&h.smooth(b)))?;
    if h.weight[i] < h.pixels * 0.004 || h.weight[i] == 0.0 {
        return None;
    }
    Some(vivid(h.mean(i)))
}

/// The pixels of an image that read as colours, sorted into 36 hues.
struct Hues {
    /// How colourful the pixels of each hue are, together.
    weight: [f32; 36],
    count: [f32; 36],
    sum: [(f32, f32, f32); 36],
    /// Every pixel of the image that is not see-through.
    pixels: f32,
}

impl Hues {
    /// `light`: only pixels of such a lightness are sorted, all of them are counted.
    fn of(rgba: &[u8], light: RangeInclusive<f32>) -> Hues {
        let mut out = Hues { weight: [0.0; 36], count: [0.0; 36], sum: [(0.0, 0.0, 0.0); 36], pixels: 0.0 };
        for p in rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 128) {
            let c = Color { r: p[0] as f32 / 255.0, g: p[1] as f32 / 255.0, b: p[2] as f32 / 255.0, a: 1.0 };
            let (h, s, l) = c.hsl();
            out.pixels += 1.0;
            let k = s * (1.0 - (2.0 * l - 1.0).abs()).powf(0.7);
            if k < 0.06 || !light.contains(&l) {
                continue;
            }
            let i = (h / 10.0) as usize % 36;
            out.weight[i] += k;
            out.count[i] += 1.0;
            out.sum[i].0 += c.r * k;
            out.sum[i].1 += c.g * k;
            out.sum[i].2 += c.b * k;
        }
        out
    }
    /// A hue with its neighbours, so that a colour on the edge of two is not cut in half.
    fn smooth(&self, i: usize) -> f32 {
        self.weight[i] + 0.6 * (self.weight[(i + 1) % 36] + self.weight[(i + 35) % 36])
    }
    /// The colour of one hue. Only for one with pixels.
    fn mean(&self, i: usize) -> Color {
        let (s, w) = (self.sum[i], self.weight[i]);
        Color { r: s.0 / w, g: s.1 / w, b: s.2 / w, a: 1.0 }
    }
}

/// The hue of a second colour of a picture, for what is lit. It has to be there in earnest and to stand out from the
/// hue of the picture and from those of the panel. `None` for a picture of one colour.
fn second(rgba: &[u8], first: f32, panel: &[f32]) -> Option<f32> {
    // Colours close to black or white are not seen as such.
    let h = Hues::of(rgba, 0.18..=0.9);
    let found: Vec<(f32, f32, f32)> = (0..36)
        .filter(|&i| h.weight[i] > 0.0 && h.smooth(i) >= h.smooth((i + 1) % 36) && h.smooth(i) >= h.smooth((i + 35) % 36))
        .filter_map(|i| {
            // The colour as a whole, with what lies within 25 degrees on either side.
            let (weight, count) = (34..39).map(|d| (i + d) % 36).fold((0.0, 0.0), |(w, n), j| (w + h.weight[j], n + h.count[j]));
            let (share, strength) = (weight / h.pixels, weight / count);
            let hue = h.mean(i).hsl().0;
            let far = apart(first, hue).abs();
            // A few dots are not a colour of the picture, and a pale tint made into an accent would shout.
            let stands_out = share >= 0.03 && strength >= 0.3 && far >= 50.0 && panel.iter().all(|&p| apart(p, hue).abs() >= 20.0);
            // Much of it counts, and so does being far from the first, up to a third of the circle.
            stands_out.then(|| (share * far.min(120.0), far, hue))
        })
        .collect();
    // The shape of a screen cuts the picture in its own way, and two that are about equal would change places often.
    // Of those the one farther from the first is taken, which moves that point to where one is clearly ahead.
    let best = found.iter().map(|f| f.0).fold(0.0, f32::max);
    found.into_iter().filter(|f| f.0 >= best * 0.75).max_by(|a, b| a.1.total_cmp(&b.1)).map(|f| f.2)
}

/// Same hue, in the range where it works as an accent on dark and light glass.
pub fn vivid(c: Color) -> Color {
    let (h, s, l) = c.hsl();
    readable(Color::from_hsl(h, s.clamp(0.55, 0.85), l.clamp(0.58, 0.68)))
}
/// Same colour, only lighter where it would be lost on dark glass. A grey one stays grey.
pub fn readable(mut out: Color) -> Color {
    // Blues and violets look darker than their lightness says.
    for _ in 0..16 {
        if out.contrast(rgb(0x131318)) >= 5.0 {
            break;
        }
        out = out.mix(Color::WHITE, 0.08);
    }
    out
}

/// The hues of a wallpaper that has colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    /// Top left, middle, bottom right.
    pub zones: [f32; 3],
    /// The one that covers the most of the whole picture.
    pub hue: f32,
    /// That of what is lit or chosen: a second colour of the picture that stands out from the panel, or else `hue`.
    pub lit: f32,
}

/// A picture whose pixels are on average less colourful than this is a grey one, even with a cast that has a hue.
const GREY: f32 = 0.045;

/// How far the pixels are from grey, on average, 0 to 1. Unlike saturation it stays low in the very dark and very light.
fn colourfulness(rgba: &[u8]) -> f32 {
    let spread = |p: &[u8; 4]| (p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2])) as u64;
    let (sum, n) = rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 128).fold((0, 0u64), |(sum, n), p| (sum + spread(p), n + 1));
    sum as f32 / (n.max(1) * 255) as f32
}

impl Wall {
    pub const fn plain(hue: f32) -> Wall {
        Wall { zones: [hue; 3], hue, lit: hue }
    }
    /// `None` for a picture with little or no colour. A part of it without colour takes the hue of the whole.
    pub fn of(rgba: &[u8], width: usize) -> Option<Wall> {
        if colourfulness(rgba) < GREY {
            return None;
        }
        let hue = accent(rgba)?.hsl().0;
        let height = rgba.len() / 4 / width.max(1);
        let zones = [0.0f32, 0.3, 0.6].map(|from| {
            let span = |n: usize| (n as f32 * from) as usize..(n as f32 * (from + 0.4)) as usize;
            let part: Vec<u8> = span(height).flat_map(|y| &rgba[y * width * 4..][span(width).start * 4..span(width).end * 4]).copied().collect();
            accent(&part).map_or(hue, |c| c.hsl().0)
        });
        let mut wall = Wall { zones, hue, lit: hue };
        let panel = if wall.one_hue() { [hue; 3] } else { zones };
        // Where the panel shows nothing like the first hue, that one stands out from it already.
        if !wall.stands_apart() {
            wall.lit = second(rgba, hue, &panel).unwrap_or(hue);
        }
        Some(wall)
    }
    /// A panel of several hues of which most are far from that of the whole picture.
    fn stands_apart(&self) -> bool {
        let mut far = self.zones.map(|z| apart(z, self.hue).abs());
        far.sort_by(f32::total_cmp);
        !self.one_hue() && far[1] >= 35.0
    }
    /// The three are so close that the panel has one hue, that of the whole.
    fn one_hue(&self) -> bool {
        let [a, b, c] = self.zones;
        [(a, b), (b, c), (a, c)].iter().all(|&(a, b)| apart(a, b).abs() <= 30.0)
    }
}

/// From one hue to another the short way round, -180 to 180.
fn apart(from: f32, to: f32) -> f32 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

/// `ink` or a surface with transparency, as it looks on `below`.
fn over(ink: Color, below: Color) -> Color {
    below.mix(ink.alpha(1.0), ink.a)
}
/// The least contrast of `ink` with any of the colours below it.
fn least(ink: Color, below: &[Color]) -> f32 {
    below.iter().map(|&b| ink.contrast(b)).fold(f32::MAX, f32::min)
}
/// The lightness walked from `l` by `step` until `ink` is readable on all of `below`.
fn shade(h: f32, s: f32, mut l: f32, step: f32, want: f32, below: &[Color]) -> Color {
    while least(Color::from_hsl(h, s, l), below) < want && (0.0..=1.0).contains(&(l + step)) {
        l += step;
    }
    Color::from_hsl(h, s, l)
}

/// `ink` moved towards `end` until it is readable on all of `below`.
fn until(mut ink: Color, end: Color, want: f32, below: &[Color]) -> Color {
    for _ in 0..40 {
        if least(ink, below) >= want {
            break;
        }
        ink = ink.mix(end, 0.06);
    }
    ink
}

/// Oranges and yellows, which darkened for light glass turn brown. A little below the orange of the design, whose hue is
/// 21 to the digit.
fn browns(hue: f32) -> bool {
    (18.0..65.0).contains(&hue)
}

/// The accent of one hue and what is written on it. `marks`: what signs in that colour lie on.
fn accent_of(dark: bool, hue: f32, marks: &[Color]) -> (Color, Color) {
    // Darkening an orange or a yellow of the light look without changing its hue turns it brown.
    let h = if !dark && browns(hue) { 21.0 } else { hue };
    let mut on = Color::from_hsl(h, 0.83, 0.07);
    if dark {
        let mut l = 0.66;
        while Color::from_hsl(h, 1.0, l).contrast(on) < 9.5 && l < 0.9 {
            l += 0.01;
        }
        // A hue far from that of the panel, or a thin tint, asks for more.
        while least(Color::from_hsl(h, 1.0, l), marks) < 3.0 && l < 1.0 {
            l += 0.01;
        }
        return (Color::from_hsl(h, 1.0, l), on);
    }
    let mut l = 0.62;
    while least(Color::from_hsl(h, 0.9, l), marks) < 3.0 && l > 0.2 {
        l -= 0.005;
    }
    // Lighter again for the sake of the ink, as far as the signs allow.
    while on.contrast(Color::from_hsl(h, 0.9, l)) < 4.6 && least(Color::from_hsl(h, 0.9, l + 0.005), marks) >= 3.0 {
        l += 0.005;
    }
    let accent = Color::from_hsl(h, 0.9, l);
    // Then the ink gives way, not the accent.
    let mut dim = 0.07;
    while on.contrast(accent) < 4.5 && dim > 0.0 {
        dim -= 0.005;
        on = Color::from_hsl(h, 0.83, dim);
    }
    if on.contrast(accent) < 4.5 {
        on = Color::WHITE;
    }
    (accent, on)
}

/// The filled shapes of an orange or a yellow in the light look, and what is written on them. Dark enough to show on
/// light glass it would be brown, so it stays bright and an edge in the accent shows where it ends.
const ORANGE: (Color, Color) = (rgb(0xed5b0c), rgb(0x211203));

/// How strong a wash is where it begins, and about where it ends.
pub const WASH: [f32; 2] = [0.21, 0.07];

/// How much of the glass is colour, for the setting of the tint. The rest lets through what is behind: 70 % at the
/// default, half at the most transparent, hardly anything at the other end.
pub fn body(strength: f32) -> f32 {
    let s = strength.clamp(0.3, 0.95);
    if s <= 0.62 {
        0.5 + (s - 0.3) / 0.32 * 0.2
    } else {
        0.7 + (s - 0.62) / 0.33 * 0.27
    }
}

/// The same where nothing is meant to shine through: the plain panel, no transparency in Windows, and saved power.
fn opaque_body(strength: f32) -> f32 {
    1.0 - (1.0 - strength.clamp(0.3, 0.95)) * 0.2
}

/// The most of white in the dark, and of black in the light, that glass lets into what is on the screen. With more, the
/// words on it could not be read.
const LET_THROUGH: (f32, f32) = (0.3, 0.195);

/// In the dark, the most light the tint of the glass may have over what is brightest behind it. A hue that would give
/// more, such as a yellow, is made darker: the white words on it, and the nearly white grey ones, stay readable without
/// holding back what is behind.
const LIT: f32 = 0.108;

/// The brightest thing in the dark, or darkest in the light, that glass with this much colour may show behind it.
/// Anything beyond is held back to this grey.
fn held_back(dark: bool, body: f32) -> Color {
    let through = if dark { LET_THROUGH.0 } else { LET_THROUGH.1 };
    let most = (through / (1.0 - body).max(1e-3)).min(1.0);
    let v = if dark { most } else { 1.0 - most };
    Color { r: v, g: v, b: v, a: 1.0 }
}

/// The power that takes a channel of a colour to the light it gives, near enough.
pub const GAMMA: f32 = 2.2;

/// In the dark, the most a colour behind the glass keeps of its brightness, as a grey of the same light would be
/// written. A strong colour lets more through the tint than that grey, so it stays under `behind` by this much. Where
/// white itself may show, nothing is dimmed.
pub fn dimmed_to(behind: Color) -> f32 {
    if behind.r >= 1.0 {
        1.0
    } else {
        behind.r * 0.85
    }
}

/// Hold a blurred picture to `behind` of a palette, as the live glass does with what is behind it. In the dark the
/// three channels of a pixel that is too bright are dimmed by one factor, so that it keeps its hue; in the light every
/// channel that is too dark is raised.
pub fn hold(bgra: &mut [u8], dark: bool, behind: Color) {
    let (to, floor) = (dimmed_to(behind), (behind.r * 255.0).round() as u8);
    let light: [f32; 256] = std::array::from_fn(|i| (i as f32 / 255.0).powf(GAMMA));
    for p in bgra.as_chunks_mut::<4>().0 {
        if dark {
            let y = 0.072 * light[p[0] as usize] + 0.715 * light[p[1] as usize] + 0.213 * light[p[2] as usize];
            let k = to * (y * 0.999 + 0.001).powf(-1.0 / GAMMA);
            if k < 1.0 {
                p[..3].iter_mut().for_each(|c| *c = (*c as f32 * k).round() as u8);
            }
        } else {
            p[..3].iter_mut().for_each(|c| *c = (*c).max(floor));
        }
    }
}

/// The colours of a contrast theme of Windows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contrast {
    pub window: Color,
    pub text: Color,
    pub highlight: Color,
    pub highlight_text: Color,
    pub link: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub text: Color,
    pub dim: Color,
    pub faint: Color,
    pub card: Color,
    /// Buttons and the empty part of sliders, rings and switches.
    pub track: Color,
    /// What fields and pickers sit in.
    pub well: Color,
    pub raised: Color,
    /// The round behind a sign that is off.
    pub badge: Color,
    /// Under the pointer.
    pub glow: Color,
    pub line: Color,
    /// On, or a measure. For signs, lines and washes.
    pub accent: Color,
    /// A shape filled with the accent, what is written on it, and the edge it needs where the fill alone would be
    /// lost on the glass.
    pub fill: Color,
    pub on_accent: Color,
    pub fill_edge: Option<Color>,
    /// The accent where it can be read as small words, the colour of the text where not.
    pub accent_text: Color,
    /// The chosen value and the main action.
    pub chosen: Color,
    pub on_chosen: Color,
    /// Glass tint of a panel, from its start to its end at 165 degrees.
    pub tint: [Color; 3],
    /// The same for an island of the bar, which has one colour.
    pub island: Color,
    /// The opaque fallback when Windows' transparency effects are off.
    pub solid: Color,
    /// The brightest thing in the dark, or darkest in the light, that the glass shows behind it.
    pub behind: Color,
    /// The border of the glass, top and bottom.
    pub rim: (Color, Color),
    /// Set in a contrast theme: shapes get this outline, because a faint fill does not show them there.
    pub edge: Option<Color>,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
    /// The same for a sign or an outline, which need less contrast than words and so stay red.
    pub alert: Color,
}

impl Palette {
    /// The colours of one screen. `wall`: `None` for a wallpaper without colour. `picked`: an accent chosen by hand,
    /// which stands in for that of the wallpaper while the panels keep its hues. `opaque`: nothing is meant to shine
    /// through the panels.
    pub fn new(dark: bool, wall: Option<Wall>, picked: Option<Color>, strength: f32, opaque: bool) -> Self {
        let mut look = match (dark, wall) {
            (false, _) => AILUNE.light,
            (true, Some(_)) => AILUNE.dark,
            (true, None) => AILUNE.grey,
        };
        let (mut text, mut chosen, mut on_chosen) = (look.text, look.chosen, look.on_chosen);
        let (panel, island) = match wall {
            Some(w) => {
                let one = w.one_hue();
                let zones = if one { [w.hue; 3] } else { w.zones };
                let between = zones[0] + apart(zones[0], zones[1]) / 2.0;
                let panel: [(f32, f32); 3] = match (dark, one) {
                    (true, false) => [(0.5, 0.15), (0.5, 0.11), (0.5, 0.11)],
                    (true, true) => [(0.68, 0.19), (0.68, 0.15), (0.68, 0.12)],
                    (false, _) => [(0.6, 0.95); 3],
                };
                let island = match (dark, one) {
                    (true, false) => (0.5, 0.10),
                    (true, true) => (0.7, 0.14),
                    (false, _) => (0.5, 0.95),
                };
                if dark {
                    chosen = Color::from_hsl(w.lit, 0.8, 0.94);
                    on_chosen = Color::from_hsl(w.lit, 0.83, 0.07);
                } else {
                    text = Color::from_hsl(zones[1], 0.35, 0.09);
                    chosen = Color::from_hsl(zones[1], 0.4, 0.16);
                }
                (std::array::from_fn(|i| Color::from_hsl(zones[i], panel[i].0, panel[i].1)), Color::from_hsl(between, island.0, island.1))
            }
            None if dark => (look.panel, look.island),
            // The design has no light look without colour: an off-white, with near black for what is chosen.
            None => {
                (text, chosen, on_chosen) = (rgb(0x1c1a18), rgb(0x2a2622), AILUNE.grey.chosen);
                for s in [&mut look.card, &mut look.raised, &mut look.track, &mut look.badge] {
                    *s = Color::BLACK.alpha(s.a);
                }
                ([rgb(0xf4f3f1); 3], rgb(0xf1f0ee))
            }
        };
        // On dark glass the surfaces are fainter, so that white words stay readable on them with white behind.
        if dark && !opaque {
            (look.card, look.raised, look.track, look.badge) = (look.card.alpha(0.055), look.raised.alpha(0.1), look.track.alpha(0.075), look.badge.alpha(0.065));
        }
        // What can show: the opaque panel, and the glass with the brightest or darkest thing behind it.
        let body = if opaque { opaque_body(strength) } else { body(strength) };
        let behind = match (opaque, dark) {
            (false, _) => held_back(dark, body),
            (true, true) => Color::WHITE,
            (true, false) => Color::BLACK,
        };
        let dim_enough = |mut c: Color| {
            while dark && !opaque && over(c.alpha(body), behind).luminance() > LIT && c.luminance() > 0.001 {
                c = c.mix(Color::BLACK, 0.03);
            }
            c
        };
        let (panel, island) = (panel.map(dim_enough), dim_enough(island));
        let grounds: Vec<Color> = panel.iter().chain([&island]).flat_map(|&p| [p, behind.mix(p, body)]).collect();
        let on = |surface: Color| grounds.iter().map(move |&g| over(surface, g));
        // Small grey words lie on cards and in fields; on the brighter `raised` surfaces stands the text itself.
        let words: Vec<Color> = grounds.iter().copied().chain([look.card, look.track, look.badge].into_iter().flat_map(on)).collect();
        let marks: Vec<Color> = grounds.iter().copied().chain(on(look.card)).collect();
        let secondary = match (dark, wall) {
            (true, Some(w)) => shade(w.hue, 0.15, 0.78, 0.01, 4.6, &words),
            (true, None) => shade(40.0, 0.04, 0.76, 0.01, 4.6, &words),
            (false, Some(w)) => shade(if w.one_hue() { w.hue } else { w.zones[1] }, 0.12, 0.32, -0.01, 4.6, &words),
            (false, None) => shade(0.0, 0.0, 0.32, -0.01, 4.6, &words),
        };
        // The hue the accent is made of, if it is made of one.
        let hue = match picked {
            Some(c) => (c.hsl().1 >= 0.1).then(|| c.hsl().0),
            None => wall.map(|w| w.lit),
        };
        let (accent, on_accent) = match (picked, wall) {
            // A grey one has no hue to go by.
            (Some(c), _) if c.hsl().1 < 0.1 => {
                let c = until(c, if dark { Color::WHITE } else { Color::BLACK }, 3.0, &marks);
                // A middle grey takes neither the near black nor white, but always black.
                let ink = [rgb(0x101014), Color::WHITE].into_iter().find(|i| c.contrast(*i) >= 4.5);
                (c, ink.unwrap_or(Color::BLACK))
            }
            (Some(c), _) => accent_of(dark, c.hsl().0, &marks),
            (None, Some(w)) => accent_of(dark, w.lit, &marks),
            (None, None) if dark => (look.accent, look.on_accent),
            (None, None) => (chosen, on_chosen),
        };
        let (fill, on_accent, fill_edge) = match hue {
            Some(h) if !dark && browns(h) => (ORANGE.0, ORANGE.1, Some(accent)),
            _ => (accent, on_accent, None),
        };
        let readable_on = |c| until(c, if dark { Color::WHITE } else { Color::BLACK }, 4.5, &marks);
        let faded = |line: Color, top: f32| (line.alpha(top), line.alpha(top * 0.3));
        Self {
            dark,
            text,
            dim: secondary,
            faint: secondary,
            card: look.card,
            track: look.track,
            well: look.track,
            raised: look.raised,
            badge: look.badge,
            glow: if dark { Color::WHITE.alpha(0.065) } else { Color::BLACK.alpha(0.045) },
            line: if dark { Color::WHITE.alpha(0.09) } else { Color::BLACK.alpha(0.08) },
            accent,
            fill,
            on_accent,
            fill_edge,
            accent_text: if least(accent, &words) >= 4.5 { accent } else { text },
            chosen,
            on_chosen,
            tint: panel.map(|c| c.alpha(body)),
            island: island.alpha(body),
            solid: panel[1],
            behind,
            rim: faded(Color::WHITE, if dark { 0.06 } else { 0.5 }),
            edge: None,
            // Lighter or darker where a panel of the same colour would swallow them.
            good: readable_on(if dark { rgb(0x4ade80) } else { rgb(0x166534) }),
            warn: readable_on(if dark { rgb(0xfbbf24) } else { rgb(0x92400e) }),
            bad: readable_on(look.alert),
            alert: until(look.alert, if dark { Color::WHITE } else { Color::BLACK }, 3.0, &grounds),
        }
    }
    /// The same for an island of the bar.
    pub fn for_island(self) -> Self {
        Self { tint: [self.island; 3], solid: self.island.alpha(1.0), ..self }
    }
    /// Another colour, such as that of an album cover, the way the accent of this look would be made of it.
    pub fn accented(&self, c: Color) -> Color {
        let (end, back) = if self.dark { (Color::WHITE, Color::BLACK) } else { (Color::BLACK, Color::WHITE) };
        let panel: Vec<Color> = self.tint.iter().chain([&self.island]).flat_map(|&t| [t.alpha(1.0), over(t, self.behind)]).collect();
        let marks: Vec<Color> = panel.iter().copied().chain(panel.iter().map(|&g| over(self.card, g))).collect();
        // It also lies on a wash of itself, which moves with it.
        let washed = |c: Color| panel.iter().flat_map(move |&g| WASH.map(|a| over(c.alpha(a), g)));
        let shows = |c: Color| least(c, &marks.iter().copied().chain(washed(c)).collect::<Vec<_>>()) >= 3.0;
        let mut out = if c.hsl().1 < 0.1 { c } else { accent_of(self.dark, c.hsl().0, &marks).0 };
        for _ in 0..40 {
            if shows(out) {
                break;
            }
            out = out.mix(end, 0.06);
        }
        // A wash of a very bright colour, or a very dark one, takes the words on it with it.
        for _ in 0..40 {
            let next = out.mix(back, 0.06);
            if least(self.text, &washed(out).collect::<Vec<_>>()) >= 4.5 || !shows(next) {
                break;
            }
            out = next;
        }
        out
    }
    /// Only the colours of the theme, and nothing that lets the desktop shine through.
    pub fn contrast(c: Contrast) -> Self {
        // People can put together themes of their own, also ones where the highlight is lost on the background.
        let (accent, on_accent) = if c.highlight.contrast(c.window) >= 3.0 { (c.highlight, c.highlight_text) } else { (c.text, c.window) };
        let warn = if c.link.contrast(c.window) >= 4.5 { c.link } else { c.text };
        Self {
            dark: c.window.luminance() < c.text.luminance(),
            text: c.text,
            dim: c.text,
            faint: c.text,
            card: c.window,
            track: c.window.mix(c.text, 0.25),
            well: c.window,
            raised: c.window,
            badge: c.window,
            glow: accent.alpha(0.3),
            line: c.text,
            accent,
            fill: accent,
            on_accent,
            fill_edge: None,
            accent_text: if accent.contrast(c.window) >= 4.5 { accent } else { c.text },
            chosen: accent,
            on_chosen: on_accent,
            tint: [c.window; 3],
            island: c.window,
            solid: c.window,
            behind: c.window,
            rim: (c.text, c.text),
            edge: Some(c.text),
            good: c.text,
            warn,
            bad: warn,
            alert: warn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn written_for_style_sheets() {
        for (c, in_rgb, in_hsl) in [(0x2f7cf6, "rgb(47, 124, 246)", "hsl(217, 92%, 57%)"), (0xffffff, "rgb(255, 255, 255)", "hsl(0, 0%, 100%)"), (0xff0001, "rgb(255, 0, 1)", "hsl(0, 100%, 50%)")] {
            assert_eq!((rgb(c).css_rgb().as_str(), rgb(c).css_hsl().as_str()), (in_rgb, in_hsl));
        }
    }
    #[test]
    fn hsl_round_trip() {
        for c in [0x336699, 0xffcc00, 0x10ff80, 0x7f7f7f, 0xd76689] {
            let (h, s, l) = rgb(c).hsl();
            assert_eq!(Color::from_hsl(h, s, l).hex(), rgb(c).hex());
        }
    }
    #[test]
    fn a_dull_colour_becomes_readable_and_keeps_its_hue() {
        let c = readable(rgb(0x7b797d));
        assert!(c.contrast(rgb(0x131318)) >= 5.0);
        assert!(c.hsl().1 < 0.1, "grey stays grey");
        assert!(readable(Color::BLACK).contrast(rgb(0x131318)) >= 5.0);
        assert_eq!(readable(Color::WHITE), Color::WHITE);
    }
    #[test]
    fn accent_follows_the_image() {
        let img = |hex: u32, n: usize| [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255].repeat(n);
        let mut px = img(0x808080, 600);
        px.extend(img(0xd05070, 300));
        px.extend(img(0x3060c0, 100));
        let (h, ..) = accent(&px).unwrap().hsl();
        assert!(!(20.0..=330.0).contains(&h), "{h}");
        assert_eq!(accent(&img(0x404040, 100)), None);
        assert_eq!(accent(&[]), None);
    }
    /// Every kind of wallpaper: one hue, three of them, and none.
    fn walls() -> impl Iterator<Item = Option<Wall>> {
        (0..360)
            .step_by(5)
            .flat_map(|h| {
                let h = h as f32;
                let three = Wall { zones: [h, (h + 110.0) % 360.0, (h + 220.0) % 360.0], hue: h, lit: h };
                // A second colour across the circle from the panel.
                let two = Wall { lit: (h + 180.0) % 360.0, ..Wall::plain(h) };
                [Some(Wall::plain(h)), Some(three), Some(two)]
            })
            .chain([None])
    }
    /// What is really on the screen: the tint of the glass over the brightest or darkest thing behind it, or the
    /// opaque panel, and a surface on that.
    fn grounds(p: &Palette, tint: &[Color], surfaces: &[Option<Color>]) -> Vec<Color> {
        let glass = tint.iter().flat_map(|&t| [over(t, p.behind), t.alpha(1.0)]);
        glass.flat_map(|g| surfaces.iter().map(move |s| s.map_or(g, |s| over(s, g)))).collect()
    }
    fn panel_and_island(p: &Palette) -> [Color; 4] {
        [p.tint[0], p.tint[1], p.tint[2], p.island]
    }

    /// WCAG AA: 4.5 for small text, 3 for signs, on glass wherever the tint is set, and on opaque panels at the
    /// default.
    #[test]
    fn words_are_readable_on_every_wallpaper() {
        let mut low = [[f32::MAX; 4]; 2];
        let settings = [(0.3, false), (0.45, false), (0.62, false), (0.62, true), (0.8, false), (0.95, false)];
        for (wall, (strength, opaque)) in walls().flat_map(|w| settings.map(move |s| (w, s))) {
            for dark in [true, false] {
                let p = Palette::new(dark, wall, None, strength, opaque);
                let words = grounds(&p, &panel_and_island(&p), &[None, Some(p.card), Some(p.track)]);
                let raised = grounds(&p, &panel_and_island(&p), &[Some(p.raised)]);
                assert!(least(p.text, &raised) >= 4.5, "{wall:?} dark {dark} at {strength} {opaque} on raised: {}", least(p.text, &raised));
                for (what, ink) in [("text", p.text), ("dim", p.dim), ("faint", p.faint), ("accent text", p.accent_text)] {
                    assert!(least(ink, &words) >= 4.5, "{wall:?} dark {dark} {what}: {}", least(ink, &words));
                }
                // A tile that is on is washed in the accent, and its words are in the colour of the text.
                let washed = grounds(&p, &panel_and_island(&p), &[Some(p.accent.alpha(0.16))]);
                assert!(least(p.text, &washed) >= 4.5, "{wall:?} dark {dark} on an accent wash: {}", least(p.text, &washed));
                // Warnings are words too, and so is what says that something was copied.
                let cards = grounds(&p, &panel_and_island(&p), &[None, Some(p.card)]);
                for (what, ink) in [("warn", p.warn), ("bad", p.bad), ("good", p.good)] {
                    assert!(least(ink, &cards) >= 4.5, "{wall:?} dark {dark} {what}: {}", least(ink, &cards));
                }
                assert!(least(p.accent, &cards) >= 3.0, "{wall:?} dark {dark} accent: {}", least(p.accent, &cards));
                assert!(p.on_accent.contrast(p.fill) >= 4.5, "{wall:?} dark {dark}: {}", p.on_accent.contrast(p.fill));
                assert!(p.on_chosen.contrast(p.chosen) >= 4.5, "{wall:?} dark {dark}: {}", p.on_chosen.contrast(p.chosen));
                let n = &mut low[dark as usize];
                for (low, k) in n.iter_mut().zip([least(p.faint, &words), least(p.accent, &cards), p.on_accent.contrast(p.fill), least(p.text, &words)]) {
                    *low = low.min(k);
                }
            }
        }
        println!("least [secondary, accent on card, ink on accent, text]: light {:?} dark {:?}", low[0], low[1]);
    }

    /// Accents and covers of every hue, and greys.
    fn colours() -> Vec<Color> {
        let greys = [0x000000, 0x595959, 0x888888, 0xbbbbbb, 0xffffff].map(rgb);
        let pastel = [0x7aa2f7, 0xfacc15, 0x4ade80, 0xf472b6].map(rgb);
        (0..360).step_by(30).map(|h| Color::from_hsl(h as f32, 0.9, 0.5)).chain(greys).chain(pastel).collect()
    }
    /// The signs of an accent, also with the glass as thin or as thick as it can be set.
    fn check_accent(p: &Palette, what: &str) {
        let cards = grounds(p, &panel_and_island(p), &[None, Some(p.card)]);
        assert!(least(p.accent, &cards) >= 3.0, "{what}: {}", least(p.accent, &cards));
        assert!(p.on_accent.contrast(p.fill) >= 4.5, "{what} ink: {}", p.on_accent.contrast(p.fill));
        // A fill that differs from the accent has the accent as its edge, which shows where it ends.
        assert_eq!(p.fill_edge, (p.fill != p.accent).then_some(p.accent), "{what}");
    }

    #[test]
    fn orange_and_yellow_fill_bright_in_the_light_look() {
        for hue in (0..360).step_by(5) {
            for dark in [true, false] {
                let wall = Wall { lit: hue as f32, ..Wall::plain(280.0) };
                let p = Palette::new(dark, Some(wall), None, 0.62, false);
                let picked = Palette::new(dark, Some(Wall::plain(280.0)), Some(Color::from_hsl(hue as f32, 0.9, 0.5)), 0.62, false);
                for p in [p, picked] {
                    if !dark && (20..65).contains(&hue) {
                        assert_eq!((p.fill.hex().as_str(), p.on_accent.hex().as_str()), ("#ed5b0c", "#211203"), "{hue}");
                        assert_eq!(p.fill_edge, Some(p.accent), "{hue}");
                    } else if dark || !(18..=65).contains(&hue) {
                        assert_eq!((p.fill, p.fill_edge), (p.accent, None), "{hue} dark {dark}");
                    }
                }
            }
        }
        let grey = Palette::new(false, None, None, 0.62, false);
        assert_eq!((grey.fill, grey.fill_edge), (grey.accent, None));
    }

    #[test]
    fn the_orange_of_the_design_is_inside_the_bounds() {
        let light = |c: Color| Palette::new(false, Some(Wall::plain(280.0)), Some(c), 0.62, false);
        for (hue, bright) in [(17.9, false), (18.0, true), (20.9, true), (21.0, true)] {
            let p = light(Color::from_hsl(hue, 0.9, 0.5));
            assert_eq!(p.fill_edge.is_some(), bright, "{hue}");
        }
        for c in [0xe8590c, 0xff5900] {
            assert_eq!(light(rgb(c)).fill.hex(), "#ed5b0c", "{c:06x}");
        }
        // A red keeps its own hue.
        let red = light(rgb(0xdc2626));
        assert_eq!((red.fill, red.fill_edge), (red.accent, None));
        assert!(apart(red.accent.hsl().0, 0.0).abs() < 1.0, "{}", red.accent.hex());
    }

    #[test]
    fn a_chosen_accent_keeps_the_panel_and_stays_readable() {
        for wall in walls() {
            for dark in [true, false] {
                for strength in [0.3, 0.62, 0.95] {
                    let own = Palette::new(dark, wall, None, strength, false);
                    check_accent(&own, &format!("{wall:?} dark {dark} at {strength}"));
                    for c in colours() {
                        let c = if dark { readable(c) } else { c };
                        let p = Palette::new(dark, wall, Some(c), strength, false);
                        assert_eq!((p.tint, p.chosen), (own.tint, own.chosen));
                        check_accent(&p, &format!("{c:?} on {wall:?} dark {dark} at {strength}"));
                    }
                }
            }
        }
    }

    #[test]
    fn glass_lets_through_thirty_percent_and_the_plain_panel_stays_as_it_was() {
        for (at, glass, opaque) in [(0.3, 0.5, 0.86), (0.62, 0.7, 0.924), (0.95, 0.97, 0.99)] {
            let a = |opaque| Palette::new(true, None, None, at, opaque).tint[0].a;
            assert!((a(false) - glass).abs() < 1e-5 && (a(true) - opaque).abs() < 1e-5, "{at}: {} {}", a(false), a(true));
        }
        let (dark, light) = (Palette::new(true, None, None, 0.62, false), Palette::new(false, None, None, 0.62, false));
        // At the default nothing is held back in the dark. Only a thinner tint holds back what is brightest.
        assert!(dark.behind == Color::WHITE && (light.behind.r - 0.35).abs() < 1e-5);
        let dark = Palette::new(true, None, None, 0.3, false);
        assert!((dark.behind.r - 0.6).abs() < 1e-5);
        // Only what is brighter than that in the dark, or darker in the light, is held back; alpha stays.
        let mut px = [60, 200, 255, 255];
        hold(&mut px, true, dark.behind);
        assert_eq!(px, [38, 125, 160, 255]);
        // Dimmed as a whole, not cut channel by channel: an orange stays an orange.
        let hue = |p: [u8; 4]| rgb(u32::from_be_bytes([0, p[2], p[1], p[0]])).hsl().0;
        assert!((hue(px) - hue([60, 200, 255, 255])).abs() < 2.0);
        // What is dim already passes as it is.
        let mut low = [60, 30, 90, 255];
        hold(&mut low, true, dark.behind);
        assert_eq!(low, [60, 30, 90, 255]);
        px = [200, 100, 20, 255];
        hold(&mut px, false, light.behind);
        assert_eq!(px, [200, 100, 89, 255]);
        // Nothing is held back of what is behind a panel that is meant to be opaque.
        for dark in [true, false] {
            let mut px = [255, 128, 0, 255];
            hold(&mut px, dark, Palette::new(dark, None, None, 0.62, true).behind);
            assert_eq!(px, [255, 128, 0, 255]);
        }
    }

    /// The palettes are made for a grey behind the glass. No colour, once dimmed, may be brighter on it than that.
    #[test]
    fn no_dimmed_colour_is_brighter_through_the_glass_than_the_grey_the_palette_counts_with() {
        let steps = [0u8, 26, 51, 77, 102, 128, 153, 179, 204, 230, 255];
        let every: Vec<u8> = (0..11 * 11 * 11).flat_map(|i| [steps[i / 121], steps[i / 11 % 11], steps[i % 11], 255]).collect();
        for strength in [0.3, 0.45, 0.62, 0.8, 0.95] {
            for wall in walls() {
                let p = Palette::new(true, wall, None, strength, false);
                let mut px = every.clone();
                hold(&mut px, true, p.behind);
                for t in panel_and_island(&p) {
                    let grey = over(t, p.behind).luminance();
                    for c in px.as_chunks::<4>().0 {
                        let seen = over(t, rgb(u32::from_be_bytes([0, c[2], c[1], c[0]]))).luminance();
                        assert!(seen + 0.05 <= (grey + 0.05) * 1.002, "{c:?} on {wall:?} at {strength}: {seen} over {grey}");
                    }
                }
            }
        }
    }

    /// The player: a wash in the colour of the cover, with the bar and the words on it.
    #[test]
    fn the_colour_of_a_cover_shows_on_its_wash() {
        for wall in walls() {
            for dark in [true, false] {
                let p = Palette::new(dark, wall, None, 0.62, false);
                for cover in colours() {
                    let tint = p.accented(cover);
                    let washes = WASH.map(|a| Some(tint.alpha(a)));
                    let below = grounds(&p, &panel_and_island(&p), &[None, Some(p.card), washes[0], washes[1]]);
                    assert!(least(tint, &below) >= 3.0, "{cover:?} on {wall:?} dark {dark}: {}", least(tint, &below));
                    let washed = grounds(&p, &panel_and_island(&p), &washes);
                    assert!(least(p.text, &washed) >= 4.5, "{cover:?} on {wall:?} dark {dark} words: {}", least(p.text, &washed));
                    // The icons beside them are grey.
                    assert!(least(p.dim, &washed) >= 3.0, "{cover:?} on {wall:?} dark {dark} icons: {}", least(p.dim, &washed));
                }
            }
        }
    }

    #[test]
    fn the_panel_follows_the_three_parts_of_the_wallpaper() {
        let hues = |p: Palette| p.tint.map(|c| c.hsl().0.round());
        let three = Wall { zones: [10.0, 130.0, 250.0], hue: 130.0, lit: 130.0 };
        assert_eq!(hues(Palette::new(true, Some(three), None, 0.62, false)), [10.0, 130.0, 250.0]);
        // Within 30 degrees, also across the red: one hue, that of the whole.
        let close = Wall { zones: [350.0, 10.0, 0.0], hue: 5.0, lit: 5.0 };
        assert_eq!(hues(Palette::new(true, Some(close), None, 0.62, false)), [5.0; 3]);
        let grey = Palette::new(true, None, None, 0.62, true);
        assert_eq!((grey.tint[0].alpha(1.0), grey.accent, grey.chosen), (rgb(0x1a1a1c), rgb(0xf4ead9), rgb(0xf4ead9)));
    }

    #[test]
    fn each_part_of_a_picture_has_its_own_hue() {
        // Red on the left, green in the middle, blue on the right.
        let row: Vec<u8> = (0..30).flat_map(|x| [if x < 10 { 220 } else { 30 }, if (10..20).contains(&x) { 220 } else { 30 }, if x >= 20 { 220 } else { 30 }, 255]).collect();
        let wall = Wall::of(&row.repeat(30), 30).unwrap();
        assert_eq!(wall.zones.map(f32::round), [0.0, 120.0, 240.0]);
        assert_eq!(Wall::of(&[128, 128, 128, 255].repeat(100), 10), None);
        assert_eq!(Wall::of(&[255; 400], 10), None);
        assert_eq!(Wall::of(&[], 0), None);
    }
    /// A square picture of stripes in these colours.
    fn striped(colours: &[u32]) -> Option<Wall> {
        let row: Vec<u8> = (0..30)
            .flat_map(|x| {
                let c = colours[x * colours.len() / 30];
                [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
            })
            .collect();
        Wall::of(&row.repeat(30), 30)
    }

    #[test]
    fn a_grey_picture_with_a_cast_has_no_colour() {
        // Columns of one blue, 128 of 255 from grey, among plain grey ones: two of 30 are under the threshold, three over.
        let blue = |n: usize| striped(&std::array::from_fn::<u32, 30, _>(|i| if i < n { 0x4080c0 } else { 0x808080 }));
        assert_eq!(blue(2), None);
        assert!(blue(3).is_some());
        // Fog with a blue cast in places, such as a pale sculpture before a grey wall: a hue, but hardly any colour.
        assert_eq!(striped(&[0x8e8e8e, 0x68787f, 0xb4b4b4]), None);
        assert!(accent(&[0x68, 0x78, 0x7f, 255].repeat(100)).is_some());
    }

    #[test]
    fn a_sober_picture_keeps_its_hue() {
        let forest = striped(&[0x12261a, 0x1c3420, 0x0a100c]).unwrap();
        assert!((100.0..160.0).contains(&forest.hue), "{}", forest.hue);
        let sand = striped(&[0xc2b280, 0xd6c696, 0xa89870]).unwrap();
        assert!((30.0..60.0).contains(&sand.hue), "{}", sand.hue);
    }

    /// The hue lit on a picture of stripes, and that of its panel, both to the nearest degree.
    fn lit(colours: &[(u32, usize)]) -> (f32, f32) {
        let shares: Vec<u32> = colours.iter().flat_map(|&(c, n)| std::iter::repeat_n(c, n)).collect();
        // Spread all over the picture, so that no part of the panel is of the second colour.
        let stripes: Vec<u32> = (0..shares.len()).map(|x| shares[x * 37 % shares.len()]).collect();
        let row: Vec<u8> = stripes.iter().flat_map(|&c| [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]).collect();
        let wall = Wall::of(&row.repeat(stripes.len()), stripes.len()).unwrap();
        (wall.lit.round(), wall.hue.round())
    }
    const PURPLE: u32 = 0x8a1a7a;
    const ORANGE: u32 = 0xff8a30;

    #[test]
    fn a_second_colour_is_lit() {
        let (second, hue) = lit(&[(PURPLE, 70), (ORANGE, 30)]);
        assert_eq!((second, hue), (26.0, 309.0));
        // The accent and what is chosen take it, the panel and the grey words do not.
        let two = Wall { lit: second, ..Wall::plain(hue) };
        let (p, one) = (Palette::new(true, Some(two), None, 0.62, false), Palette::new(true, Some(Wall::plain(hue)), None, 0.62, false));
        assert_eq!((p.accent.hsl().0.round(), p.chosen.hsl().0.round()), (26.0, 26.0));
        assert_eq!((p.tint, p.dim), (one.tint, one.dim));
        // A colour chosen by hand stands before it.
        let picked = Palette::new(true, Some(two), Some(rgb(0x4ade80)), 0.62, false);
        assert_eq!(picked.accent.hsl().0.round(), rgb(0x4ade80).hsl().0.round());
    }

    #[test]
    fn without_a_second_colour_the_first_is_lit() {
        for picture in [
            // One colour.
            vec![(PURPLE, 100)],
            // A neighbour of it, which does not stand out.
            vec![(PURPLE, 60), (0x5a1a8a, 40)],
            // A few dots.
            vec![(PURPLE, 98), (ORANGE, 2)],
            // A pale tint, and a colour so dark that it reads as black.
            vec![(PURPLE, 60), (0xb8a898, 40)],
            vec![(PURPLE, 60), (0x2a1400, 40)],
        ] {
            let (second, hue) = lit(&picture);
            assert_eq!(second, hue, "{picture:06x?}");
        }
    }

    #[test]
    fn of_two_second_colours_the_larger_is_lit() {
        assert_eq!(lit(&[(PURPLE, 60), (0x20a060, 12), (ORANGE, 28)]).0, 26.0);
        assert_eq!(lit(&[(PURPLE, 60), (0x20a060, 28), (ORANGE, 12)]).0, 150.0);
    }

    #[test]
    fn of_two_about_as_large_the_farther_one_is_lit() {
        // The orange covers more, the green is farther from the purple: first a little ahead for the orange, then for the green.
        for (green, orange) in [(18, 22), (22, 18)] {
            assert_eq!(lit(&[(PURPLE, 60), (0x20a060, green), (ORANGE, orange)]).0, 150.0);
        }
    }

    #[test]
    fn a_first_colour_that_the_panel_does_not_show_stays_lit() {
        const SIDE: usize = 100;
        // Each part the panel takes its hues from has a colour of its own, and the orange covers most of what is between.
        let colour = |x: usize, y: usize| match (x, y) {
            (0..40, 0..40) => PURPLE,
            (30..70, 30..70) => 0x1a3a8a,
            (60.., 60..) => 0x8a1a2a,
            (70.., ..30) => 0x20a060,
            _ => ORANGE,
        };
        let pixels: Vec<u8> = (0..SIDE * SIDE).map(|i| colour(i % SIDE, i / SIDE)).flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]).collect();
        let wall = Wall::of(&pixels, SIDE).unwrap();
        assert_eq!(wall.hue.round(), 26.0);
        assert!(!wall.one_hue() && wall.zones.iter().all(|&z| apart(z, wall.hue).abs() >= 30.0), "{:?}", wall.zones);
        assert_eq!(wall.lit, wall.hue);
        // There is a second colour to take, were the first one of the panel.
        assert_eq!(second(&pixels, wall.hue, &wall.zones).map(f32::round), Some(150.0));
    }

    #[test]
    fn a_contrast_theme_stays_readable() {
        let theme = |[window, text, highlight, highlight_text, link]: [u32; 5]| Contrast {
            window: rgb(window),
            text: rgb(text),
            highlight: rgb(highlight),
            highlight_text: rgb(highlight_text),
            link: rgb(link),
        };
        // The four that come with Windows 11.
        for t in [
            [0x2d3236, 0xffffff, 0xa1bfde, 0x212d3b, 0x70ebde],
            [0x000000, 0xffffff, 0xd6b4fd, 0x2b2b2b, 0x8080ff],
            [0x202020, 0xffffff, 0x8ee3f0, 0x263b50, 0x75e9fc],
            [0xfffaef, 0x3d3d3d, 0x903909, 0xfff5e3, 0x1c5e75],
        ] {
            let p = Palette::contrast(theme(t));
            assert_eq!((p.text, p.solid, p.accent), (rgb(t[1]), rgb(t[0]), rgb(t[2])), "colours of the theme, not ours");
            for ink in [p.text, p.dim, p.faint, p.good, p.warn, p.bad] {
                assert!(ink.contrast(p.solid) >= 4.5, "{t:x?}: {}", ink.contrast(p.solid));
            }
            assert!(p.text.contrast(p.track) >= 4.5 && p.on_accent.contrast(p.accent) >= 4.5, "{t:x?}");
            assert!([p.tint[0], p.tint[2], p.island, p.rim.0, p.rim.1, p.card, p.track].iter().all(|c| c.a == 1.0), "nothing shines through");
        }
        // One made by hand, with a highlight and links nobody could see.
        let p = Palette::contrast(theme([0x000000, 0xffffff, 0x101010, 0x202020, 0x000033]));
        assert_eq!((p.accent, p.on_accent, p.warn), (Color::WHITE, Color::BLACK, Color::WHITE));
    }
}
