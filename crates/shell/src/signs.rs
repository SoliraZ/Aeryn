//! The signs of quick settings and of the bar, from Phosphor Icons (`res/phosphor`). They stand in for those of the system
//! icon font: a view names a sign as everywhere else, with a constant of `g`, and the painter draws the one listed here.
use crate::ui::g;
use smooth_core::feeds::Sky;

macro_rules! s {
    ($file:literal) => {
        include_str!(concat!("../res/phosphor/", $file, ".svg"))
    };
}

/// Added to a glyph of the font, it names the filled or bold form of its sign.
const SOLID: u32 = 0x100000;
/// Where the signs of the weather begin, which the font has none of.
const SKY: u32 = 0x10f900;

/// The form of a sign for what is on, and for what lies on a filled shape.
pub fn solid(glyph: char) -> char {
    char::from_u32(glyph as u32 + SOLID).unwrap_or(glyph)
}

pub fn sky(s: Sky, day: bool) -> char {
    let i = match s {
        Sky::Clear if day => 0,
        Sky::Clear => 1,
        Sky::Partly if day => 2,
        Sky::Partly | Sky::Cloudy => 3,
        Sky::Fog => 4,
        Sky::Rain => 5,
        Sky::Snow => 6,
        Sky::Storm => 7,
    };
    char::from_u32(SKY + i).unwrap_or(' ')
}

/// The drawing of a glyph, if one stands in for it.
pub fn of(glyph: char) -> Option<&'static str> {
    let code = glyph as u32;
    if let Some(i) = code.checked_sub(SKY) {
        return SKIES.get(i as usize).copied();
    }
    let (code, on) = code.checked_sub(SOLID).map_or((code, false), |c| (c, true));
    SIGNS.iter().find(|s| s.0 as u32 == code).map(|s| if on { s.2 } else { s.1 })
}

/// A glyph of the font, its sign at rest and its sign when filled.
const SIGNS: &[(char, &str, &str)] = &[
    (g::SETTINGS, s!("regular/gear-six"), s!("regular/gear-six")),
    (g::SPEAKER, s!("regular/speaker-hifi"), s!("fill/speaker-hifi-fill")),
    (g::HEADPHONES, s!("regular/headphones"), s!("fill/headphones-fill")),
    (g::BLUETOOTH, s!("regular/bluetooth"), s!("bold/bluetooth-bold")),
    (g::SPEED, s!("regular/gauge"), s!("fill/gauge-fill")),
    (g::VPN, s!("regular/shield-check"), s!("fill/shield-check-fill")),
    (g::QUIET, s!("regular/minus-circle"), s!("fill/minus-circle-fill")),
    (g::FOCUS, s!("regular/target"), s!("bold/target-bold")),
    (g::CONTRAST, s!("regular/circle-half"), s!("fill/circle-half-fill")),
    (g::SELECTION, s!("regular/selection"), s!("regular/selection")),
    (g::PICKER, s!("regular/eyedropper"), s!("fill/eyedropper-fill")),
    (g::MOON, s!("regular/moon-stars"), s!("fill/moon-stars-fill")),
    (g::BRUSH, s!("regular/paint-brush"), s!("fill/paint-brush-fill")),
    (g::AIRPLANE, s!("regular/airplane-tilt"), s!("fill/airplane-tilt-fill")),
    (g::HOTSPOT, s!("regular/broadcast"), s!("bold/broadcast-bold")),
    (g::LEAF, s!("regular/leaf"), s!("fill/leaf-fill")),
    (g::MIC, s!("regular/microphone"), s!("fill/microphone-fill")),
    (g::MIC_OFF, s!("regular/microphone-slash"), s!("fill/microphone-slash-fill")),
    (g::MIC_ON, s!("regular/microphone"), s!("fill/microphone-fill")),
    (g::CAST, s!("regular/screencast"), s!("regular/screencast")),
    (g::SCREEN, s!("regular/monitor"), s!("fill/monitor-fill")),
    (g::ACCESS, s!("regular/person-arms-spread"), s!("regular/person-arms-spread")),
    (g::SUN, s!("regular/sun"), s!("fill/sun-fill")),
    (g::UP, s!("bold/caret-up-bold"), s!("bold/caret-up-bold")),
    (g::DOWN, s!("bold/caret-down-bold"), s!("bold/caret-down-bold")),
    (g::LEFT, s!("bold/caret-left-bold"), s!("bold/caret-left-bold")),
    (g::RIGHT, s!("bold/caret-right-bold"), s!("bold/caret-right-bold")),
    (g::BACK, s!("bold/arrow-left-bold"), s!("bold/arrow-left-bold")),
    ('\u{e72a}', s!("bold/arrow-right-bold"), s!("bold/arrow-right-bold")),
    (g::CHECK, s!("bold/check-bold"), s!("bold/check-bold")),
    (g::CLOSE, s!("bold/x-bold"), s!("bold/x-bold")),
    (g::ADD, s!("bold/plus-bold"), s!("bold/plus-bold")),
    (g::POWER, s!("regular/power"), s!("regular/power")),
    (g::LOCK, s!("regular/lock"), s!("fill/lock-fill")),
    (g::WARNING, s!("regular/warning"), s!("fill/warning-fill")),
    (g::BOLT, s!("regular/lightning"), s!("fill/lightning-fill")),
    (g::USB, s!("regular/usb"), s!("regular/usb")),
    (g::REFRESH, s!("regular/arrows-clockwise"), s!("regular/arrows-clockwise")),
    (g::PLACE, s!("regular/map-pin"), s!("fill/map-pin-fill")),
    (g::HIDE, s!("regular/eye-slash"), s!("regular/eye-slash")),
    (g::SEE, s!("regular/eye"), s!("regular/eye")),
    (g::KEY, s!("regular/key"), s!("fill/key-fill")),
    (g::MUTE, s!("regular/speaker-x"), s!("fill/speaker-x-fill")),
    (g::PIN, s!("regular/push-pin"), s!("fill/push-pin-fill")),
    (g::EDIT, s!("regular/pencil-simple"), s!("regular/pencil-simple")),
    (g::KEYBOARD, s!("regular/keyboard"), s!("fill/keyboard-fill")),
    (g::MOUSE, s!("regular/mouse"), s!("fill/mouse-fill")),
    (g::GAMEPAD, s!("regular/game-controller"), s!("fill/game-controller-fill")),
    (g::PHONE, s!("regular/device-mobile"), s!("fill/device-mobile-fill")),
    (g::CAMERA, s!("regular/camera"), s!("fill/camera-fill")),
    (g::CALENDAR, s!("regular/calendar-blank"), s!("fill/calendar-blank-fill")),
    (g::BELL, s!("regular/bell"), s!("fill/bell-fill")),
    (g::CODE, s!("regular/brackets-curly"), s!("regular/brackets-curly")),
    (g::CPU, s!("regular/cpu"), s!("fill/cpu-fill")),
    (g::MEMORY, s!("regular/memory"), s!("fill/memory-fill")),
    (g::DISK, s!("regular/hard-drive"), s!("fill/hard-drive-fill")),
    (g::MORE, s!("bold/dots-three-bold"), s!("bold/dots-three-bold")),
    (g::DELETE, s!("regular/trash"), s!("regular/trash")),
    (g::PLAY, s!("fill/play-fill"), s!("fill/play-fill")),
    (g::PAUSE, s!("fill/pause-fill"), s!("fill/pause-fill")),
    (g::NEXT, s!("fill/skip-forward-fill"), s!("fill/skip-forward-fill")),
    (g::PREV, s!("fill/skip-back-fill"), s!("fill/skip-back-fill")),
    (g::TIMER, s!("regular/timer"), s!("fill/timer-fill")),
    (g::FOLDER, s!("regular/folder"), s!("fill/folder-fill")),
    (g::COPY, s!("regular/copy"), s!("regular/copy")),
    (g::ETHERNET, s!("regular/network"), s!("bold/network-bold")),
    (g::OFFLINE, s!("regular/globe-x"), s!("bold/globe-x-bold")),
    (g::WIFI[0], s!("regular/wifi-slash"), s!("bold/wifi-slash-bold")),
    (g::WIFI[1], s!("regular/wifi-none"), s!("bold/wifi-none-bold")),
    (g::WIFI[2], s!("regular/wifi-low"), s!("bold/wifi-low-bold")),
    (g::WIFI[3], s!("regular/wifi-medium"), s!("bold/wifi-medium-bold")),
    (g::WIFI[4], s!("regular/wifi-high"), s!("bold/wifi-high-bold")),
    (g::VOLUME[0], s!("regular/speaker-none"), s!("fill/speaker-none-fill")),
    (g::VOLUME[1], s!("regular/speaker-low"), s!("fill/speaker-low-fill")),
    (g::VOLUME[2], s!("regular/speaker-high"), s!("fill/speaker-high-fill")),
    (g::VOLUME[3], s!("regular/speaker-high"), s!("fill/speaker-high-fill")),
];

const SKIES: [&str; 8] = [
    s!("fill/sun-fill"),
    s!("fill/moon-fill"),
    s!("fill/cloud-sun-fill"),
    s!("fill/cloud-fill"),
    s!("fill/cloud-fog-fill"),
    s!("fill/cloud-rain-fill"),
    s!("fill/cloud-snow-fill"),
    s!("fill/cloud-lightning-fill"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sign_of_the_bar_and_of_quick_settings_is_drawn() {
        let mut missing = Vec::new();
        for source in [include_str!("views/bar.rs"), include_str!("views/quick.rs")] {
            for (at, _) in source.match_indices("g::") {
                // Not the end of a longer word.
                if source[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let named = &source[at + 3..];
                let name: String = named.chars().take_while(|c| c.is_ascii_uppercase() || *c == '_').collect();
                if !name.is_empty() && !listed(&name) && !missing.contains(&name) {
                    missing.push(name);
                }
            }
        }
        assert!(missing.is_empty(), "{missing:?}");
    }

    /// Whether the list above has a line for a constant of `g`.
    fn listed(name: &str) -> bool {
        include_str!("signs.rs").split("\n    (g::").skip(1).any(|row| row.strip_prefix(name).is_some_and(|rest| rest.starts_with([',', '['])))
    }

    #[test]
    fn a_sign_has_a_drawing_and_a_filled_one() {
        for &(glyph, rest, on) in SIGNS {
            assert_eq!((of(glyph), of(solid(glyph))), (Some(rest), Some(on)));
            assert!([rest, on].iter().all(|svg| svg.contains(" d=\"")));
        }
        for s in [Sky::Clear, Sky::Partly, Sky::Cloudy, Sky::Fog, Sky::Rain, Sky::Snow, Sky::Storm] {
            assert!(of(sky(s, true)).is_some() && of(sky(s, false)).is_some());
        }
        assert_eq!(of('a'), None);
    }
}
