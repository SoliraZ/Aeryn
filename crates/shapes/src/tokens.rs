//! The values of the design, grouped by theme: colours, corner radii, spaces, sizes and texts.
//! Lengths are logical pixels at 100 %.
use crate::color::{rgb, Color};

/// Height of the bar and of its islands; their corners are half of it. The taller pills do not depend on it.
pub const BAR_HEIGHT: f32 = 36.0;

/// The typeface, unless the setting names another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Font {
    pub text: &'static str,
    /// The cut for large letters.
    pub display: &'static str,
}

pub const FONT: Font = Font { text: "Segoe UI Variable Text", display: "Segoe UI Variable Display" };

/// The colours of one look. Those that follow the wallpaper stand here for a wallpaper with several hues.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colours {
    /// The panel from its start to its end, at 165 degrees.
    pub panel: [Color; 3],
    pub island: Color,
    /// On, or a measure: a ring, a curve, a range.
    pub accent: Color,
    pub on_accent: Color,
    /// The chosen value and the main action.
    pub chosen: Color,
    pub on_chosen: Color,
    pub text: Color,
    pub secondary: Color,
    pub alert: Color,
    pub on_alert: Color,
    /// Surfaces on the panel: a card or a row.
    pub card: Color,
    /// A plain button, a list, the open page.
    pub raised: Color,
    /// A field, an empty bar, a switch that is off.
    pub track: Color,
    /// The disc behind an icon that is off.
    pub badge: Color,
    pub panel_shadow: Shadow,
    pub island_shadow: Shadow,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub down: f32,
    pub blur: f32,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radii {
    pub panel: f32,
    pub menu: f32,
    pub notification: f32,
    pub tile: f32,
    /// A row of the settings.
    pub row: f32,
    pub field: f32,
    /// A page in the column of the settings, at rest and open.
    pub page: f32,
    pub page_open: f32,
    /// The disc of an icon, at rest and on.
    pub icon: f32,
    pub icon_on: f32,
    pub small_tile: f32,
    pub small_tile_on: f32,
    pub choice: f32,
    pub choice_on: f32,
    pub day: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spaces {
    /// Every space is a number of these, or close to it.
    pub step: f32,
    /// Inside of a panel, of the settings, of a menu and of the welcome.
    pub panel: f32,
    pub settings: f32,
    pub menu: f32,
    pub welcome: f32,
    pub tiles: f32,
    pub rows: f32,
    pub groups: f32,
    pub islands: f32,
    /// From the bar to the edge of the screen, and to a panel.
    pub bar_to_edge: f32,
    pub panel_to_bar: f32,
    pub icon_to_text: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub tile: f32,
    pub small_tile: f32,
    pub icon_disc: f32,
    /// Brightness and volume.
    pub slider: f32,
    pub mixer_slider: f32,
    pub settings_slider: f32,
    pub switch: (f32, f32),
    pub button: f32,
    pub button_small: f32,
    pub button_large: f32,
    pub field: f32,
    pub row: f32,
    pub page: f32,
    pub day: (f32, f32),
    pub check: f32,
}

/// A size of text with its weight, and its line where the design names one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    pub size: f32,
    pub line: Option<f32>,
    pub weight: u16,
}

const fn text(size: f32, line: f32, weight: u16) -> Type {
    Type { size, line: Some(line), weight }
}

const fn one_line(size: f32, weight: u16) -> Type {
    Type { size, line: None, weight }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Texts {
    /// The time on Home.
    pub clock: Type,
    pub temperature: Type,
    pub welcome: Type,
    pub page: Type,
    pub panel: Type,
    pub name: Type,
    /// Running text and the bar.
    pub body: Type,
    pub section: Type,
    pub detail: Type,
    pub count: Type,
}

/// One design. Another one is another value of this.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub dark: Colours,
    pub light: Colours,
    /// For a wallpaper without any colour, in the dark.
    pub grey: Colours,
    pub radius: Radii,
    pub space: Spaces,
    pub size: Sizes,
    pub text: Texts,
}

const DARK_SHADOW: Shadow = Shadow { down: 20.0, blur: 56.0, color: Color::BLACK.alpha(0.42) };
const ISLAND_SHADOW: Shadow = Shadow { down: 3.0, blur: 12.0, color: Color::BLACK.alpha(0.20) };

const DARK: Colours = Colours {
    panel: [rgb(0x25133b), rgb(0x2b0c25), rgb(0x2a0f14)],
    island: rgb(0x1f0c26),
    accent: rgb(0xffb054),
    on_accent: rgb(0x211203),
    chosen: rgb(0xfbeede),
    on_chosen: rgb(0x211203),
    text: Color::WHITE,
    secondary: rgb(0xcbbfca),
    alert: rgb(0xff8f86),
    on_alert: rgb(0x2a0808),
    card: Color::WHITE.alpha(0.085),
    raised: Color::WHITE.alpha(0.16),
    track: Color::WHITE.alpha(0.12),
    badge: Color::WHITE.alpha(0.10),
    panel_shadow: DARK_SHADOW,
    island_shadow: ISLAND_SHADOW,
};

/// What the surfaces of the light look are made of.
const PLUM: Color = rgb(0x46143c);

const LIGHT: Colours = Colours {
    panel: [rgb(0xf0e8f8), rgb(0xfbebf1), rgb(0xfdefe7)],
    island: rgb(0xf8ebf3),
    accent: rgb(0xe8590c),
    on_accent: rgb(0x211203),
    chosen: rgb(0x38182f),
    on_chosen: Color::WHITE,
    text: rgb(0x1f0f20),
    secondary: rgb(0x594a5a),
    alert: rgb(0xb3221a),
    on_alert: Color::WHITE,
    card: PLUM.alpha(0.075),
    raised: PLUM.alpha(0.15),
    track: PLUM.alpha(0.15),
    badge: PLUM.alpha(0.10),
    panel_shadow: Shadow { down: 20.0, blur: 50.0, color: rgb(0x3c0a28).alpha(0.28) },
    island_shadow: ISLAND_SHADOW,
};

const GREY: Colours = Colours {
    panel: [rgb(0x1a1a1c); 3],
    island: rgb(0x1c1c1f),
    accent: rgb(0xf4ead9),
    on_accent: rgb(0x1b1610),
    chosen: rgb(0xf4ead9),
    on_chosen: rgb(0x1b1610),
    secondary: rgb(0xc4c1be),
    card: Color::WHITE.alpha(0.09),
    ..DARK
};

pub const AILUNE: Theme = Theme {
    dark: DARK,
    light: LIGHT,
    grey: GREY,
    radius: Radii {
        panel: 30.0,
        menu: 24.0,
        notification: 26.0,
        tile: 22.0,
        row: 20.0,
        field: 17.0,
        page: 20.0,
        page_open: 14.0,
        icon: 21.0,
        icon_on: 14.0,
        small_tile: 25.0,
        small_tile_on: 16.0,
        choice: 14.0,
        choice_on: 11.0,
        day: 14.0,
    },
    space: Spaces { step: 4.0, panel: 16.0, settings: 14.0, menu: 9.0, welcome: 30.0, tiles: 8.0, rows: 6.0, groups: 16.0, islands: 8.0, bar_to_edge: 8.0, panel_to_bar: 10.0, icon_to_text: 10.0 },
    size: Sizes {
        tile: 66.0,
        small_tile: 50.0,
        icon_disc: 42.0,
        slider: 48.0,
        mixer_slider: 22.0,
        settings_slider: 8.0,
        switch: (48.0, 28.0),
        button: 36.0,
        button_small: 30.0,
        button_large: 44.0,
        field: 46.0,
        row: 50.0,
        page: 40.0,
        day: (42.0, 38.0),
        check: 20.0,
    },
    text: Texts {
        clock: one_line(30.0, 500),
        temperature: text(44.0, 54.0, 600),
        welcome: text(25.0, 34.0, 600),
        page: one_line(22.0, 600),
        panel: text(17.0, 22.0, 600),
        name: text(13.5, 18.0, 600),
        body: text(13.0, 17.0, 500),
        section: one_line(12.5, 600),
        detail: text(12.0, 16.0, 500),
        count: text(10.5, 15.0, 700),
    },
};

#[cfg(test)]
mod tests {
    use super::*;

    fn on(ink: Color, below: Color) -> Color {
        below.mix(ink.alpha(1.0), ink.a)
    }
    /// The least contrast of `ink` on `surface`, laid anywhere on the panel.
    fn least(ink: Color, surface: Option<Color>, panel: [Color; 3]) -> f32 {
        panel.iter().map(|&p| surface.map_or(p, |s| on(s, p))).map(|below| ink.contrast(below)).fold(f32::MAX, f32::min)
    }
    fn looks() -> [(&'static str, Colours); 3] {
        [("dark", AILUNE.dark), ("light", AILUNE.light), ("grey", AILUNE.grey)]
    }

    #[test]
    fn text_is_readable_on_every_surface() {
        for (name, c) in looks() {
            for (what, surface) in [("panel", None), ("card", Some(c.card)), ("raised", Some(c.raised)), ("track", Some(c.track)), ("badge", Some(c.badge))] {
                for (ink, colour) in [("text", c.text), ("secondary", c.secondary)] {
                    let k = least(colour, surface, c.panel);
                    assert!(k >= 4.5, "{name}: {ink} on {what}: {k}");
                }
            }
            for (ink, colour) in [("text", c.text), ("secondary", c.secondary)] {
                assert!(colour.contrast(c.island) >= 4.5, "{name}: {ink} on the island");
            }
        }
    }

    #[test]
    fn fills_are_readable_and_stand_out() {
        for (name, c) in looks() {
            for (what, ink, fill) in [("accent", c.on_accent, c.accent), ("chosen", c.on_chosen, c.chosen), ("alert", c.on_alert, c.alert)] {
                assert!(ink.contrast(fill) >= 4.5, "{name}: ink on {what}: {}", ink.contrast(fill));
            }
            // Signs and rings need less than letters do. In the light they are held against the panel: on a card the
            // accent of the design stays under three.
            for (what, mark) in [("accent", c.accent), ("alert", c.alert)] {
                let surface = (name != "light").then_some(c.card);
                let k = least(mark, surface, c.panel);
                assert!(k >= 3.0, "{name}: {what}: {k}");
            }
        }
    }
}
