//! Quick settings: what the status island grows into.
use super::bar::{battery_color, device_color, device_glyph, net_glyph, percent, volume_glyph};
use crate::signs;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::{Align, TextStyle};
use smooth_core::config::{Theme, Tile};
use smooth_core::i18n::{pair, tr};
use smooth_core::{rect, Rect};
use smooth_platform::drives::Drive;
use smooth_platform::net::{Bluetooth, Wifi};
use smooth_platform::power::Mode;
use smooth_platform::vpn;
use std::rc::Rc;

const W: f32 = 384.0;
const PAD: f32 = 16.0;
const TRAY_COLS: usize = 7;
/// A column of the main page, and what is between two of them on a low screen.
const COLUMN: f32 = W - PAD * 2.0;
const BETWEEN: f32 = 20.0;
/// Below the last row, and above it.
const END: f32 = 12.0;
const FOOT: f32 = 36.0;
const BAR: f32 = 48.0;
/// The mixer needs this much, also where there are hardly any tiles.
const MIXER: f32 = 135.0;
/// As little as the small tiles are squeezed to before they are left as they are.
const LEAST: f32 = 73.0;
/// The name under a small tile.
const NAME: f32 = 12.0;
const SMALLEST: f32 = 10.0;
const LINE: f32 = 16.0;
const SMALL_COLS: usize = 4;
/// The head of a page with the gap below it, and a row of its list with the next gap.
const HEAD: f32 = 44.0;
const ROW: f32 = 58.0;
const PITCH: f32 = ROW + 8.0;
/// What a row of the list of networks grows by for each thing to do under it.
const MORE: f32 = 46.0;
/// The pages of Wi-Fi and Bluetooth are as high as the main one usually is.
const PAGE_HIGH: f32 = 488.0;
const SESSION: f32 = 56.0;
/// Where Windows has its Bluetooth devices, and pairs new ones.
const DEVICES: &str = "ms-settings:bluetooth";

/// The icons in the quick settings themselves.
fn tray(st: &State) -> Vec<usize> {
    if st.cfg.bar.tray_arrow {
        vec![]
    } else {
        st.tray_icons()
    }
}
/// All that can be pinned, and last those that are hidden.
fn every_tray(st: &State) -> Vec<usize> {
    let hidden = |i: &usize| st.tray[*i].available() && st.cfg.bar.tray_hidden.contains(&st.tray[*i].pin_key);
    st.tray_icons().into_iter().chain((0..st.tray.len()).filter(hidden)).collect()
}

fn tray_label(st: &State, i: usize) -> String {
    let tip = &st.tray[i].tip;
    if tip.is_empty() {
        tr("App in the background").to_string()
    } else {
        tip.replace(['\r', '\n'], " ")
    }
}

pub(super) fn toggle_pin(key: String) -> Act {
    Act::Set(Rc::new(move |cfg| cfg.bar.toggle_tray_pin(&key)))
}

pub(super) fn toggle_hidden(key: String) -> Act {
    Act::Set(Rc::new(move |cfg| cfg.bar.toggle_tray_hidden(&key)))
}

pub(super) fn tray_icon(ui: &mut Ui, i: usize, q: Rect) {
    let (tip, key) = (tray_label(ui.st, i), ui.st.tray[i].pin_key.clone());
    if ui.st.tray_drag.as_ref().is_some_and(|d| d.key == key) {
        // It hangs on the pointer, and this is where it would go.
        ui.p.fill(q.center(26.0, 26.0), 9.0, ui.c.track);
    } else {
        ui.picture(&IconRef::File(format!("tray:{i}")), q.center(16.0, 16.0));
    }
    let s = ui.spot(q, &tip, 11.0, Act::Tray(i));
    s.alt = Act::TrayMenu(i);
    s.tip = Some(tip);
    s.drag = Some(key);
}
fn tray_rows(ui: &mut Ui, a: &mut Rect, icons: &[usize], cols: usize) {
    for row in icons.chunks(cols) {
        for (i, r) in row.iter().zip(a.cut_top(42.0).columns(cols, 0.0)) {
            tray_icon(ui, *i, r.center(38.0, 38.0));
        }
    }
}
/// How many of `n` stand next to each other behind the arrow: one row, or a block that is wider than high with as few gaps as can be.
fn across(n: usize) -> usize {
    if n <= 5 {
        return n.max(1);
    }
    (3..=6usize).filter(|c| (2..*c).contains(&n.div_ceil(*c))).min_by_key(|c| (n.next_multiple_of(*c) - n, n.div_ceil(*c))).unwrap_or(6)
}
#[test]
fn icons_behind_the_arrow_take_no_more_room_than_they_need() {
    let shape = |n: usize| (across(n), n.div_ceil(across(n)));
    assert_eq!([0, 1, 5, 6, 7, 11, 16, 20, 40].map(shape), [(1, 0), (1, 1), (5, 1), (3, 2), (4, 2), (6, 2), (6, 3), (5, 4), (6, 7)]);
    assert!((6..25).all(|n| n % across(n) != 1), "none is alone in the last row");
}
pub fn tray_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = super::bar::other_tray(st, ctx).len().max(1);
    (across(n) as f32 * 42.0 + 14.0, n.div_ceil(across(n)) as f32 * 42.0 + 14.0)
}
pub fn tray_panel(ui: &mut Ui) {
    let icons = super::bar::other_tray(ui.st, ui.ctx);
    let mut a = ui.p.area().inset(7.0, 7.0);
    tray_rows(ui, &mut a, &icons, across(icons.len()));
}
fn brightness(st: &State, ctx: Ctx) -> Option<&smooth_platform::power::Screen> {
    let all = || st.screens.first().filter(|_| st.cfg.quick.all_screens);
    st.screens.iter().find(|s| s.monitor == ctx.monitor).or_else(all)
}

#[test]
fn brightness_never_controls_a_different_screen() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    st.screens.push(smooth_platform::power::Screen { monitor: 2, level: 0.5 });
    assert!(brightness(&st, ctx).is_none());
    st.screens.push(smooth_platform::power::Screen { monitor: 1, level: 0.3 });
    assert_eq!(brightness(&st, ctx).unwrap().level, 0.3);
    // Unless it is there for all of them.
    st.screens.pop();
    st.cfg.quick.all_screens = true;
    assert_eq!(brightness(&st, ctx).unwrap().level, 0.5);
}

#[test]
fn one_click_does_not_cut_the_connection() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    let net = |ssid: &str, connected| Wifi { ssid: ssid.into(), secure: true, known: connected, connected, ..Default::default() };
    let (home, other) = (net("home", true), net("other", false));
    assert!(matches!(click(&st, &home), Some(Act::Network(s)) if s == "home"));
    assert!(matches!(click(&st, &other), Some(Act::Connect(s, true)) if s == "other"));
    st.wifi_open = Some("home".into());
    assert!(opened(&st, &home) && !opened(&st, &other));
    st.net.joining = Some("other".into());
    assert!(click(&st, &other).is_none());

    // A password is hidden until somebody wants to see it, and nothing else ever is.
    assert!(st.masked(Field::WifiPassword) && !st.masked(Field::Search));
    st.wifi_show = true;
    assert!(!st.masked(Field::WifiPassword));

    // One that could not be joined can be forgotten, if there is something to forget.
    (st.net.joining, st.net.failed) = (None, Some("other".into()));
    assert!(!opened(&st, &other));
    let saved = Wifi { known: true, ..other };
    assert!(opened(&st, &saved));
    st.net.joining = Some("other".into());
    assert!(!opened(&st, &saved));
}

/// How tiles look and what they are called.
pub fn tile(t: Tile) -> (char, &'static str) {
    match t {
        Tile::Network => (g::WIFI[4], tr("Network")),
        Tile::Bluetooth => (g::BLUETOOTH, "Bluetooth"),
        Tile::Sound => (g::SPEAKER, tr("Sound")),
        Tile::Power => (g::SPEED, tr("Power")),
        Tile::Vpn => (g::VPN, "VPN"),
        Tile::Quiet => (g::QUIET, tr("Do not disturb")),
        Tile::Focus => (g::FOCUS, tr("Focus")),
        Tile::Theme => (g::CONTRAST, tr("Ailune theme")),
        Tile::Screenshot => (g::SELECTION, tr("Screenshot")),
        Tile::ColourPicker => (g::PICKER, tr("Colour picker")),
        Tile::NightLight => (g::MOON, tr("Night light")),
        Tile::DarkMode => (g::BRUSH, tr("Windows dark")),
        Tile::Airplane => (g::AIRPLANE, tr("Airplane mode")),
        Tile::Hotspot => (g::HOTSPOT, tr("Hotspot")),
        Tile::BatterySaver => (g::LEAF, tr("Battery saver")),
        Tile::Microphones => (g::MIC_OFF, tr("Mute microphones")),
        Tile::Cast => (g::CAST, tr("Cast")),
        Tile::Project => (g::SCREEN, tr("Project")),
        Tile::Accessibility => (g::ACCESS, tr("Accessibility")),
    }
}
/// Where a right click leads: to the page Windows has for it, or else to the list of tiles.
fn page(t: Tile) -> Act {
    let page = match t {
        Tile::Network => "ms-settings:network",
        Tile::Bluetooth => DEVICES,
        Tile::Sound | Tile::Microphones => "ms-settings:sound",
        Tile::Power => "ms-settings:powersleep",
        Tile::Vpn => vpn::PAGE,
        Tile::NightLight => "ms-settings:nightlight",
        Tile::DarkMode => "ms-settings:personalization-colors",
        Tile::Airplane => smooth_platform::net::AIRPLANE_PAGE,
        Tile::Hotspot => smooth_platform::hotspot::PAGE,
        Tile::BatterySaver => "ms-settings:batterysaver",
        Tile::Project => "ms-settings:display",
        Tile::Accessibility => "ms-settings:easeofaccess",
        _ => return Act::Open(What::Settings(Page::Quick)),
    };
    Act::Url(page.into())
}
/// Whether this computer has any use for it.
pub fn useful(st: &State, t: Tile) -> bool {
    t != Tile::BatterySaver || st.battery.is_some()
}
/// Those of one kind that are shown, in their order.
fn tiles(st: &State, wide: bool) -> Vec<Tile> {
    st.cfg.quick.tiles.iter().copied().filter(|t| t.wide() == wide && useful(st, *t)).collect()
}
/// Those that only lead somewhere: plain signs, below those that switch something.
fn leads(t: Tile) -> bool {
    matches!(t, Tile::Screenshot | Tile::ColourPicker | Tile::Cast | Tile::Project | Tile::Accessibility)
}
/// The rows of small tiles: what switches, then what leads further, each in the chosen order.
fn small_rows(st: &State, sh: &Shared, dark: bool) -> Vec<Vec<Tile>> {
    let (out, switches): (Vec<_>, Vec<_>) = tiles(st, false).into_iter().partition(|t| leads(*t));
    // There are only five that lead further. They stand in one row, unless a language has a word too long for that.
    let room = cells(out.len()).1;
    let cols = if out.iter().all(|t| fits(sh, small_name(st, dark, *t), room)) { out.len().max(1) } else { SMALL_COLS };
    switches.chunks(SMALL_COLS).chain(out.chunks(cols)).map(<[Tile]>::to_vec).collect()
}
/// What stands under a small tile.
fn small_name(st: &State, dark: bool, t: Tile) -> &'static str {
    match t {
        Tile::Quiet => tr("Quiet"),
        Tile::Theme if dark => tr("Ailune dark"),
        Tile::Theme => tr("Ailune light"),
        Tile::Microphones if st.sound.quiet == Some(true) => tr("Muted"),
        Tile::Microphones => tr("Microphone"),
        _ => tile(t).1,
    }
}
/// How many cells a row of so many is divided into, and how wide the name in one may be.
fn cells(row: usize) -> (usize, f32) {
    let n = row.max(SMALL_COLS);
    // Names reach into the gaps between the cells.
    (n, (COLUMN - 8.0 * (n as f32 - 1.0)) / n as f32 + 6.0)
}
/// Whether no word of the name has to be cut apart in that room, in the smallest letters.
fn fits(sh: &Shared, name: &str, room: f32) -> bool {
    anywhere(name) || name.split_whitespace().all(|w| sh.measure(w, SMALLEST, 600, None).0 <= room)
}
/// Chinese and Japanese can be broken anywhere.
fn anywhere(name: &str) -> bool {
    name.chars().any(|c| ('\u{2e80}'..'\u{a000}').contains(&c))
}
/// The size of such a name and how many lines it takes. A word that is too long gets smaller letters: it is not cut apart.
fn name_fit(sh: &Shared, name: &str, room: f32) -> (f32, usize) {
    let wide = |s: &str| sh.measure(s, NAME, 600, None).0;
    let (room, longest) = (room, name.split_whitespace().map(wide).fold(0.0, f32::max));
    let size = if anywhere(name) || longest <= room { NAME } else { (NAME * (room - 1.0) / longest).max(SMALLEST) };
    // As it will be laid out, which is not always as its width would have it.
    let high = sh.measure(name, size, 600, Some(room)).1;
    (size, if high > size * 2.0 { 2 } else { 1 })
}
fn row_height(st: &State, sh: &Shared, dark: bool, row: &[Tile]) -> f32 {
    let room = cells(row.len()).1;
    let lines = row.iter().map(|t| name_fit(sh, small_name(st, dark, *t), room).1).max().unwrap_or(1);
    let above = if row.first().is_some_and(|t| leads(*t)) { 28.0 } else { 57.0 };
    above + lines as f32 * LINE
}
/// The gap above a row: more where the switches end.
fn row_gap(above: &[Tile], row: &[Tile]) -> f32 {
    if above.first().is_some_and(|t| !leads(*t)) && row.first().is_some_and(|t| leads(*t)) {
        18.0
    } else {
        12.0
    }
}
fn grid_height(st: &State, sh: &Shared, dark: bool) -> f32 {
    let rows = small_rows(st, sh, dark);
    let gaps: f32 = rows.windows(2).map(|w| row_gap(&w[0], &w[1])).sum();
    rows.iter().map(|r| row_height(st, sh, dark, r)).sum::<f32>() + gaps
}
/// Groups of one column, with what is between them. Those that are empty take no room.
fn stacked(groups: &[f32]) -> f32 {
    let all: Vec<f32> = groups.iter().copied().filter(|h| *h > 0.0).collect();
    all.iter().sum::<f32>() + all.len().saturating_sub(1) as f32 * PAD
}
/// So many of one height.
fn rows(n: usize, h: f32, gap: f32) -> f32 {
    n as f32 * h + n.saturating_sub(1) as f32 * gap
}

/// How the main page is laid out.
struct Sheet {
    /// A second column, on a screen that is too low for one.
    two: bool,
    /// The icons in the background stand there, because the first one has no room for them.
    tray_right: bool,
    /// The place of the small tiles, which the mixer takes, and whether they do not all fit into it.
    grid: f32,
    scrolls: bool,
    height: f32,
}
fn sheet(st: &State, sh: &Shared, ctx: Ctx) -> Sheet {
    let dark = st.palette(ctx.monitor).dark;
    let wide = rows(tiles(st, true).len().div_ceil(2), 66.0, 8.0);
    let bars = rows(1 + brightness(st, ctx).is_some() as usize, BAR, 8.0);
    let tiles = grid_height(st, sh, dark);
    let drives = rows(drives(st).len(), 52.0, 8.0);
    let tray = match tray(st).len().div_ceil(TRAY_COLS) {
        0 => 0.0,
        n => 38.0 + rows(n, 44.0, 8.0),
    };
    let frame = PAD + END + FOOT + END;
    let room = crate::layout::room(st, ctx);
    // Decided without the mixer: opening it does not move anything.
    let two = stacked(&[wide, bars, tiles, drives, tray]) + frame > room && ctx.w - 24.0 >= W * 2.0 + BETWEEN - PAD * 2.0 && (tiles > 0.0 || drives > 0.0 || tray > 0.0);
    let grid = if st.mixer { tiles.max(MIXER) } else { tiles };
    // The icons are never squeezed: where the first column is too high with them and the second has the room, they go there.
    let avail = room - frame;
    let tray_right = two && tray > 0.0 && stacked(&[wide, bars, tray]) > avail && stacked(&[tiles.min(LEAST), drives, tray]) <= avail;
    // What stands in the column of the small tiles, and what in the other.
    let beside = |grid: f32| if tray_right { stacked(&[grid, drives, tray]) } else { stacked(&[grid, drives]) };
    let other = if tray_right { stacked(&[wide, bars]) } else { stacked(&[wide, bars, tray]) };
    let column = |grid: f32| if two { beside(grid) } else { stacked(&[wide, bars, grid, drives, tray]) };
    // A low screen has no room for all of them at once. Only the column with the small tiles can give.
    let fits = if column(grid) > avail { (grid - (column(grid) - avail)).max(grid.min(LEAST)) } else { grid };
    let high = if two { other.max(column(fits)) } else { column(fits) };
    Sheet { two, tray_right, grid: fits, scrolls: fits < grid - 0.5, height: (frame + high).min(room) }
}

/// The drives that can be pulled out. With more of them there would be no room for the rest.
fn drives(st: &State) -> &[Drive] {
    let n = if st.cfg.quick.drives { st.drives.len().min(4) } else { 0 };
    &st.drives[..n]
}
pub fn size(st: &State, sh: &Shared, ctx: Ctx, q: Quick) -> (f32, f32) {
    let h = match q {
        Quick::Main => {
            let s = sheet(st, sh, ctx);
            return (if s.two { W * 2.0 + BETWEEN - PAD * 2.0 } else { W }, s.height);
        }
        Quick::Wifi | Quick::Bluetooth => PAGE_HIGH,
        Quick::Vpn => (PAD * 2.0 + HEAD + (st.net.vpns.len() as f32 * PITCH).max(150.0) + 46.0).min(PAGE_HIGH),
        Quick::Tray => (PAD * 2.0 + HEAD + every_tray(st).len().max(1) as f32 * 46.0).min(500.0),
        Quick::Sound => (PAD * 2.0 + HEAD + sound_height(st)).min(620.0),
        Quick::Power => {
            let above = if st.battery.is_some() { 84.0 } else { 0.0 } + if st.mode.is_some() { 28.0 + 42.0 + 12.0 } else { 0.0 };
            PAD * 2.0 + HEAD + above + 28.0 + (st.plans.len() as f32 * PITCH).min(4.0 * PITCH) + 44.0
        }
    };
    (W, h.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui, q: Quick) {
    let a = ui.p.area().inset(PAD, PAD);
    match q {
        Quick::Main => main(ui),
        Quick::Tray => {
            let mut a = a;
            head(ui, &mut a, tr("Show on the bar"), None);
            let n = every_tray(ui.st).len();
            if n == 0 {
                ui.center(tr("No tray icons"), a, 13.0, 400, ui.c.dim);
            } else {
                ui.out.body = Some((a, n as f32 * 46.0));
            }
        }
        Quick::Wifi => wifi(ui, a),
        Quick::Bluetooth => bluetooth(ui, a),
        Quick::Vpn => {
            let mut a = a;
            head(ui, &mut a, "VPN", None);
            ui.button(a.cut_bottom(36.0), Some(g::SETTINGS), tr("Windows settings"), Kind::Normal, page(Tile::Vpn));
            a.cut_bottom(10.0);
            let n = ui.st.net.vpns.len();
            if n == 0 {
                ui.empty(a, g::VPN, tr("No VPN is set up"), "");
            } else {
                ui.out.body = Some((a, n as f32 * PITCH));
            }
        }
        Quick::Sound => {
            let mut a = a;
            head(ui, &mut a, tr("Sound"), None);
            let st = ui.st;
            ui.out.body = Some((a, sound_height(st)));
        }
        Quick::Power => power(ui, a),
    }
}

fn head(ui: &mut Ui, a: &mut Rect, title: &str, on: Option<(bool, Act)>) {
    let mut h = a.cut_top(32.0);
    a.cut_top(HEAD - 32.0);
    let c = ui.c;
    let back = h.cut_left(28.0);
    ui.p.icon(g::BACK, back, 14.0, c.text);
    ui.spot(back.center(32.0, 32.0), tr("Back"), 16.0, Act::Open(What::Quick(Quick::Main))).tip = Some(tr("Back").into());
    h.cut_left(8.0);
    if let Some((on, act)) = on {
        let r = h.cut_right(48.0);
        let r = r.center(48.0, 28.0);
        let q = switch(ui, r, on);
        ui.spot(r, title, q, act).role = Role::Toggle(on);
    }
    ui.text(title, h, 17.0, 600, c.text);
}

/// Round when off, squarer and with a check when on. Returns how round it is.
fn switch(ui: &Ui, r: Rect, on: bool) -> f32 {
    let c = ui.c;
    if on {
        ui.lit(r, 10.0);
        let knob = rect(r.right() - 23.0, r.y + 5.0, 18.0, 18.0);
        ui.p.fill(knob, 6.0, c.on_accent);
        ui.p.icon(g::CHECK, knob, 11.0, c.fill);
        10.0
    } else {
        ui.plate(r, 14.0, c.track);
        ui.p.circle(r.x + 14.0, r.cy(), 9.0, c.dim);
        14.0
    }
}

/// The round behind the sign of a row; squarer and in the accent for what is connected or chosen.
fn disc(ui: &Ui, r: Rect, glyph: char, on: bool, ink: Option<smooth_core::color::Color>) {
    let c = ui.c;
    if on {
        ui.lit(r, 14.0);
    } else {
        ui.plate(r, 21.0, c.badge);
    }
    ui.p.icon(if on { signs::solid(glyph) } else { glyph }, r, 19.0, ink.unwrap_or(if on { c.on_accent } else { c.text }));
}

/// The two lines of a row: a name, and how things stand.
fn names(ui: &Ui, r: Rect, name: &str, sub: &str, col: smooth_core::color::Color) {
    if sub.is_empty() {
        ui.text(name, r, 13.5, 600, ui.c.text);
    } else {
        ui.text(name, rect(r.x, r.cy() - 17.0, r.w, 18.0), 13.5, 600, ui.c.text);
        ui.text(sub, rect(r.x, r.cy() + 1.0, r.w, 16.0), 12.0, 400, col);
    }
}

/// A row to choose one of several from: a check in the chosen one, an empty ring in the others.
fn choice(ui: &mut Ui, r: Rect, glyph: char, label: &str, on: bool, act: Act) {
    let c = ui.c;
    ui.plate(r, 20.0, c.card);
    let mut a = r.inset(8.0, 0.0);
    let i = a.cut_left(42.0).center(42.0, 42.0);
    disc(ui, i, glyph, on, None);
    a.cut_left(10.0);
    let mark = a.cut_right(30.0).center(20.0, 20.0);
    if on {
        ui.lit(mark, 7.0);
        ui.p.icon(g::CHECK, mark, 11.0, c.on_accent);
    } else {
        ui.p.stroke(mark.center(19.0, 19.0), 9.5, 1.5, c.dim);
    }
    names(ui, a, label, "", c.dim);
    ui.spot(r, label, 20.0, act).role = Role::Radio(on);
}

/// A wide tile: the left part switches, the arrow leads further.
#[allow(clippy::too_many_arguments)]
fn wide(ui: &mut Ui, r: Rect, t: Tile, glyph: char, title: &str, sub: &str, on: bool, act: Act, more: Option<Act>) {
    let c = ui.c;
    ui.plate(r, 22.0, c.card);
    // Some have nothing to switch and only lead further.
    let role = if matches!(act, Act::Open(_) | Act::Url(_)) { Role::Button } else { Role::Toggle(on) };
    let s = ui.spot(r, &pair(title, sub), 22.0, act);
    s.role = role;
    s.alt = page(t);
    let mut a = r.inset(10.0, 0.0);
    // Round at rest, squarer and in the accent when on.
    let i = a.cut_left(42.0).center(42.0, 42.0);
    if on {
        ui.lit(i, 14.0);
    } else {
        ui.plate(i, 21.0, c.badge);
    }
    ui.p.icon(if on { signs::solid(glyph) } else { glyph }, i, 20.0, if on { c.on_accent } else { c.text });
    a.cut_left(10.0);
    if let Some(m) = more {
        let b = a.cut_right(18.0);
        ui.p.icon(g::RIGHT, b, 11.0, c.dim);
        // The sign has no shape of its own: a round around it lights up, not the end of the tile.
        let round = b.center(28.0, 28.0);
        ui.spot(rect(b.x - 6.0, r.y, r.right() - b.x + 6.0, r.h), &pair(title, tr("more")), 14.0, m).face = Some((round, 14.0));
    }
    ui.text(title, rect(a.x, a.cy() - 17.0, a.w, 18.0), 13.5, 600, c.text);
    ui.text(sub, rect(a.x, a.cy() + 1.0, a.w, 16.0), 12.0, 400, c.dim);
}

/// A small tile with its name below: a pill for what is on or off, a plain sign for what leads further.
fn small(ui: &mut Ui, r: Rect, t: Tile, glyph: char, label: &str, on: Option<bool>, act: Act) {
    let c = ui.c;
    let lit = on == Some(true);
    let mut a = r;
    // What lights up is the pill, without the name.
    let face;
    if leads(t) {
        // There is no pill: a low one of the same width takes the sign in its middle.
        face = (rect(r.x, r.y, r.w, 28.0), 14.0);
        ui.p.icon(glyph, rect(a.x, a.y + 3.0, a.w, 22.0), 20.0, c.text);
        a.cut_top(28.0);
    } else {
        let pill = a.cut_top(50.0);
        face = (pill, if lit { 16.0 } else { 25.0 });
        if lit {
            ui.lit(pill, face.1);
        } else {
            ui.plate(pill, face.1, c.card);
        }
        ui.p.icon(if lit { signs::solid(glyph) } else { glyph }, pill, 20.0, if lit { c.on_accent } else { c.text });
        a.cut_top(7.0);
    }
    // The cell is as wide as the row has room for, and the name reaches a little beyond it.
    let room = r.w + 6.0;
    let (size, lines) = name_fit(ui.p.shared(), label, room);
    let (weight, ink) = if lit { (600, c.text) } else { (400, c.dim) };
    let style = TextStyle { size, weight, align: Align::Center, color: ink, wrap: lines > 1 };
    ui.p.text(label, rect(a.x - 3.0, a.y, room, lines as f32 * LINE), style);
    let s = ui.spot(r, if t == Tile::Quiet { tr("Do not disturb") } else { label }, face.1, act);
    s.face = Some(face);
    s.alt = page(t);
    if let Some(v) = on {
        s.role = Role::Toggle(v);
    }
}

pub fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::Efficiency => tr("Efficiency"),
        Mode::Balanced => tr("Balanced"),
        Mode::Performance => tr("Performance"),
    }
}

fn wide_tile(ui: &mut Ui, r: Rect, t: Tile) {
    let st = ui.st;
    let n = &st.net;
    let open = |q: Quick| Act::Open(What::Quick(q));
    match t {
        Tile::Network => {
            let wifi_name = n.wifi_name.as_deref().filter(|s| !s.is_empty());
            let name = wifi_name.or_else(|| (!n.name.is_empty()).then_some(n.name.as_str())).unwrap_or(tr("Not connected"));
            match n.wifi {
                Some(on) if n.wireless || wifi_name.is_some() || n.name.is_empty() => {
                    let glyph = if on {
                        if n.wireless {
                            net_glyph(st)
                        } else {
                            g::WIFI[n.bars.min(4) as usize]
                        }
                    } else {
                        g::WIFI[0]
                    };
                    wide(ui, r, t, glyph, "Wi-Fi", if on { name } else { tr("Off") }, on, Act::Wifi(!on), Some(open(Quick::Wifi)))
                }
                w => {
                    let act = if w.is_some() { open(Quick::Wifi) } else { page(t) };
                    wide(ui, r, t, net_glyph(st), tr("Network"), name, n.online, act, w.map(|_| open(Quick::Wifi)))
                }
            }
        }
        Tile::Bluetooth => {
            let on = n.bluetooth.unwrap_or(false);
            // Of several the one that needs charging first.
            let device = n.devices.iter().filter(|d| d.connected).min_by_key(|d| d.battery.unwrap_or(u8::MAX));
            let device = device.map(|d| d.battery.map_or(d.name.clone(), |v| format!("{} · {}", smooth_core::i18n::percent(v), d.name)));
            let sub = match &device {
                _ if n.bluetooth.is_none() => tr("Not available"),
                _ if !on => tr("Off"),
                Some(d) => d,
                None => tr("On"),
            };
            wide(ui, r, t, g::BLUETOOTH, "Bluetooth", sub, on, Act::Bluetooth(!on), n.bluetooth.map(|_| open(Quick::Bluetooth)));
        }
        Tile::Sound => {
            let out = st.sound.devices.iter().find(|d| d.id == st.sound.device);
            let glyph = if out.is_some_and(|d| d.headphones) { g::HEADPHONES } else { g::SPEAKER };
            wide(ui, r, t, glyph, tr("Sound"), out.map_or(tr("No output"), |d| &d.name), !st.sound.muted && out.is_some(), Act::Mute, Some(open(Quick::Sound)));
        }
        Tile::Power => {
            let plan = st.mode.map(mode_name).or(st.plans.iter().find(|p| p.active).map(|p| p.name.as_str())).unwrap_or("");
            let saver = st.battery.is_some_and(|b| b.saver) || st.mode == Some(Mode::Efficiency);
            wide(ui, r, t, if saver { g::LEAF } else { g::SPEED }, tr("Power"), plan, saver, open(Quick::Power), Some(open(Quick::Power)));
        }
        Tile::Vpn => {
            let on = n.vpns.iter().find(|v| v.connected);
            let sub = match &n.dialing {
                Some((_, connect)) => under_way(*connect),
                None => on.map_or(tr("Not connected"), |v| &v.name),
            };
            wide(ui, r, t, g::VPN, "VPN", sub, on.is_some(), dial(st), Some(open(Quick::Vpn)));
        }
        _ => {}
    }
}

fn small_tile(ui: &mut Ui, r: Rect, t: Tile) {
    let (st, dark) = (ui.st, ui.c.dark);
    let (mut glyph, name) = (tile(t).0, small_name(st, dark, t));
    let (on, act) = match t {
        Tile::Quiet => (Some(st.cfg.alerts.do_not_disturb), Act::Set(Rc::new(|c| c.alerts.do_not_disturb ^= true))),
        Tile::Focus => {
            let on = st.timer.as_ref().is_some_and(|t| t.focus);
            (Some(on), if on { Act::TimerStop } else { Act::Focus })
        }
        Tile::Theme => (Some(dark), Act::Set(Rc::new(move |c| c.look.theme = if dark { Theme::Light } else { Theme::Dark }))),
        Tile::Screenshot => (None, Act::Url("ms-screenclip:".into())),
        Tile::ColourPicker => (None, Act::ColorPicker),
        Tile::NightLight => (st.night, st.night.map_or(page(t), |on| Act::Night(!on))),
        Tile::DarkMode => (Some(st.all_dark), Act::AllDark(!st.all_dark)),
        Tile::Airplane => (st.net.airplane, st.net.airplane.map_or(page(t), |on| Act::Airplane(!on))),
        Tile::Hotspot => (st.net.hotspot, st.net.hotspot.map_or(page(t), |on| Act::Hotspot(!on))),
        // Windows lets nobody else switch it.
        Tile::BatterySaver => (st.battery.map(|b| b.saver), page(t)),
        Tile::Microphones => {
            glyph = if st.sound.quiet == Some(true) { g::MIC_OFF } else { g::MIC };
            (st.sound.quiet, st.sound.quiet.map_or(page(t), |on| Act::Quiet(!on)))
        }
        Tile::Cast => (None, Act::Url("ms-settings-connectabledevices:devicediscovery".into())),
        Tile::Project => (None, Act::Url(smooth_platform::util::system("DisplaySwitch.exe"))),
        Tile::Accessibility => (None, page(t)),
        _ => return,
    };
    small(ui, r, t, glyph, name, on, act);
}

fn small_tiles(ui: &mut Ui, mut a: Rect) {
    let (st, dark) = (ui.st, ui.c.dark);
    let mut above: Vec<Tile> = vec![];
    for row in small_rows(st, ui.p.shared(), dark) {
        if !above.is_empty() {
            a.cut_top(row_gap(&above, &row));
        }
        let h = row_height(st, ui.p.shared(), dark, &row);
        for (t, r) in row.iter().zip(a.cut_top(h).columns(cells(row.len()).0, 8.0)) {
            small_tile(ui, r, *t);
        }
        above = row;
    }
}

/// Where the pointer is on a bar of that width, as a value: the handle, a little before the end of the fill, stays under it.
pub(crate) fn bar_value(x: f32, w: f32) -> f32 {
    // The very start of the bar is nothing.
    if x < 8.0 {
        0.0
    } else {
        ((x + THUMB) / w).min(1.0)
    }
}
const THUMB: f32 = 10.0;

#[test]
fn the_handle_of_a_bar_stays_under_the_pointer() {
    for x in [8.0, 100.0, 235.0, 320.0] {
        assert!((bar_value(x, 336.0) * 336.0 - THUMB - x).abs() < 0.01);
    }
    assert_eq!((bar_value(0.0, 336.0), bar_value(336.0, 336.0), bar_value(-5.0, 336.0)), (0.0, 1.0, 0.0));
}

/// A bar for brightness or volume, with its name and what it is set to. What is written changes its colour where the fill
/// passes behind it.
fn bar(ui: &mut Ui, r: Rect, v: f32, glyph: char, name: &str, value: &str, slide: Slide) -> usize {
    let c = ui.c;
    let v = v.clamp(0.0, 1.0);
    let full = r.w * v;
    ui.plate(r, 17.0, c.track);
    let mut rest = r;
    let done = rest.cut_left(full);
    if full >= 34.0 {
        ui.p.fill(done, 17.0, c.chosen);
        ui.p.fill(rect(done.right() - 34.0, r.y, 34.0, r.h), 9.0, c.chosen);
    } else if full > 0.0 {
        ui.p.clip(done);
        ui.p.fill(r, 17.0, c.chosen);
        ui.p.unclip();
    }
    for (part, ink) in [(done, c.on_chosen), (rest, c.text)] {
        ui.p.clip(part);
        let mut q = r.inset(16.0, 0.0);
        ui.p.icon(signs::solid(glyph), q.cut_left(20.0), 18.0, ink);
        q.cut_left(10.0);
        if ui.st.cfg.quick.percent {
            let w = ui.p.measure(value, 14.0, 600) + 2.0;
            ui.right(value, q.cut_right(w), 14.0, 600, ink);
            q.cut_right(10.0);
        }
        ui.text(name, q, 14.0, 600, ink);
        ui.p.unclip();
    }
    // Not over the sign.
    if full >= 52.0 {
        ui.p.fill(rect(done.right() - THUMB - 1.5, r.y + 15.0, 3.0, 18.0), 1.5, c.on_chosen.alpha(0.55));
    }
    let s = ui.spot(r, name, 17.0, Act::Slide(slide));
    s.role = Role::Slider;
    s.glow = None;
    s.face = Some((r, 17.0));
    s.value = v;
    ui.out.spots.len() - 1
}

fn main(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let s = sheet(st, ui.p.shared(), ui.ctx);
    let mut a = ui.p.area().inset(PAD, 0.0);
    a.cut_top(PAD);
    a.cut_bottom(END);
    let row = a.cut_bottom(FOOT);
    a.cut_bottom(END);
    let (mut left, mut right) = (a, a);
    if s.two {
        left = right.cut_left(COLUMN);
        right.cut_left(BETWEEN);
    }
    // The next group of a column, with the gap between it and the one above.
    let next = |a: &mut Rect, used: &mut bool, h: f32| {
        if std::mem::replace(used, true) {
            a.cut_top(PAD);
        }
        a.cut_top(h)
    };
    let mut used = false;

    let all = tiles(st, true);
    if !all.is_empty() {
        let mut area = next(&mut left, &mut used, rows(all.len().div_ceil(2), 66.0, 8.0));
        for pair in all.chunks(2) {
            // One without a neighbour has the row for itself.
            for (t, r) in pair.iter().zip(area.cut_top(66.0).columns(pair.len(), 8.0)) {
                wide_tile(ui, r, *t);
            }
            area.cut_top(8.0);
        }
    }

    let screen = brightness(st, ui.ctx);
    let mut bars = next(&mut left, &mut used, rows(1 + screen.is_some() as usize, BAR, 8.0));
    if let Some(screen) = screen {
        bar(ui, bars.cut_top(BAR), screen.level, g::SUN, tr("Brightness"), &percent(screen.level), Slide::Brightness(screen.monitor));
        bars.cut_top(8.0);
    }
    let mut volume = bars.cut_top(BAR);
    let button = volume.cut_right(BAR);
    volume.cut_right(8.0);
    let loud = if st.sound.muted { 0.0 } else { st.sound.volume };
    let value = if st.sound.muted { tr("Muted").to_string() } else { percent(loud) };
    let at = bar(ui, volume, loud, volume_glyph(st), tr("Volume"), &value, Slide::Volume);
    ui.out.spots[at].alt = Act::Open(What::Quick(Quick::Sound));

    let label = tr("Volume mixer");
    if st.mixer {
        ui.lit(button, 17.0);
    } else {
        ui.plate(button, 24.0, c.card);
    }
    ui.p.icon(if st.mixer { g::UP } else { g::DOWN }, button, 13.0, if st.mixer { c.on_accent } else { c.text });
    let toggle = ui.spot(button, label, if st.mixer { 17.0 } else { 24.0 }, Act::Mixer);
    toggle.role = Role::Toggle(st.mixer);
    toggle.tip = Some(label.into());

    // On a low screen the small tiles and the drives stand beside what is above.
    let mut beside = false;
    let (col, u) = if s.two { (&mut right, &mut beside) } else { (&mut left, &mut used) };
    // The mixer takes the place of the small tiles, so the volume control and the tray stay under the pointer.
    if s.grid > 0.0 {
        let mut area = next(col, u, s.grid);
        if st.mixer {
            ui.text(label, area.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            ui.out.body = Some((area, session_height(st)));
        } else if s.scrolls {
            let whole = grid_height(st, ui.p.shared(), c.dark);
            ui.out.body = Some((area, whole));
        } else {
            small_tiles(ui, area);
        }
    }
    if !drives(st).is_empty() {
        let mut area = next(col, u, rows(drives(st).len(), 52.0, 8.0));
        for d in drives(st) {
            drive(ui, area.cut_top(52.0), d);
            area.cut_top(8.0);
        }
    }

    let icons = tray(st);
    if !icons.is_empty() {
        // In one column it follows whatever came last.
        let (col, u) = if s.tray_right { (&mut right, &mut beside) } else { (&mut left, &mut used) };
        let mut col = next(col, u, 38.0 + rows(icons.len().div_ceil(TRAY_COLS), 44.0, 8.0));
        let mut heading = col.cut_top(30.0).inset(4.0, 0.0);
        col.cut_top(8.0);
        let label = tr("Pin icons");
        let width = ui.p.measure(label, 13.0, 600) + 40.0;
        ui.button(heading.cut_right(width), Some(g::PIN), label, Kind::Normal, Act::Open(What::Quick(Quick::Tray)));
        ui.text(tr("In the background"), heading, 12.5, 600, c.dim);
        for row in icons.chunks(TRAY_COLS) {
            for (i, r) in row.iter().zip(col.cut_top(44.0).columns(TRAY_COLS, 8.0)) {
                ui.plate(r, 17.0, c.card);
                tray_icon(ui, *i, r);
                ui.out.spots.last_mut().unwrap().glow = Some(17.0);
            }
            col.cut_top(8.0);
        }
    }
    foot(ui, row);
}

/// The battery, who is listening, and the ways to lock, to the settings and to switch off.
fn foot(ui: &mut Ui, mut row: Rect) {
    let (st, c) = (ui.st, ui.c);
    // The last sign lines up with the edge of the tiles.
    row.w += 6.0;
    for (glyph, name, act) in
        [(g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))), (g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))), (g::LOCK, tr("Lock"), Act::Session(Session::Lock))]
    {
        let r = row.cut_right(36.0);
        ui.p.icon(glyph, r, 18.0, c.text);
        ui.spot(r, name, 18.0, act).tip = Some(name.into());
    }
    row.cut_left(4.0);
    if let Some(b) = &st.battery {
        if b.percent <= 10 && !b.plugged {
            ui.p.icon(g::WARNING, row.cut_left(18.0), 15.0, c.alert);
            row.cut_left(4.0);
        }
        capsule(ui, row.cut_left(26.0).center(26.0, 13.0), b.percent, battery_color(b, &c, c.text));
        // Never by the colour alone.
        if b.saver {
            ui.p.icon(signs::solid(g::LEAF), row.cut_left(16.0), 12.0, c.warn);
        }
        if b.charging || b.plugged {
            ui.p.icon(signs::solid(g::BOLT), row.cut_left(16.0), 12.0, c.text);
        }
        row.cut_left(7.0);
        let value = smooth_core::i18n::percent(b.percent);
        let w = ui.p.measure(&value, 12.5, 700) + 2.0;
        ui.text(&value, row.cut_left(w), 12.5, 700, c.text);
        if let Some(m) = b.minutes {
            let left = smooth_core::i18n::span(m as i64 * 60);
            row.cut_left(6.0);
            let w = ui.p.measure(&left, 12.5, 400) + 2.0;
            ui.text(&left, row.cut_left(w), 12.5, 400, c.dim);
        }
        row.cut_left(14.0);
    }
    if let Some(m) = st.in_use.microphone.first() {
        ui.p.icon(signs::solid(g::MIC_ON), row.cut_left(16.0), 14.0, c.accent);
        row.cut_left(6.0);
        let name = st.app_name(m);
        let whole = tr("{} is listening").replace("{}", &name);
        // Next to the battery there is often only room for the name.
        ui.text(if ui.p.measure(&whole, 12.5, 400) <= row.w { &whole } else { &name }, row, 12.5, 400, c.dim);
    }
}

/// A battery, filled as far as it is charged.
pub(super) fn capsule(ui: &Ui, r: Rect, percent: u8, col: smooth_core::color::Color) {
    let mut r = r;
    // The small one of the last row, and the large one of the page about the battery.
    let radius = (r.h * 0.3).min(9.0);
    let (w, h) = if r.h > 20.0 { (4.0, 11.0) } else { (2.0, 5.0) };
    let nub = r.cut_right(w);
    // What is not charged has to show, or an empty battery is none.
    let rest = ui.c.text.alpha(0.3);
    ui.plate(r, radius, rest);
    ui.p.fill(rect(nub.x, nub.cy() - h / 2.0, w, h), 1.0, rest);
    let full = (r.w * f32::from(percent.min(100)) / 100.0).max(3.0);
    ui.p.fill(rect(r.x, r.y, full, r.h), radius, col);
}

/// A click opens it, the button lets go of it.
fn drive(ui: &mut Ui, r: Rect, d: &Drive) {
    let c = ui.c;
    let (name, going) = (d.name(), ui.st.ejecting.contains(&d.number));
    let free = || d.free().map(|n| tr("{} free").replace("{}", &bytes(n))).unwrap_or_default();
    let sub = if going { tr("Ejecting…").into() } else { free() };
    ui.plate(r, 20.0, c.card);
    let mut q = r.inset(10.0, 0.0);
    let i = q.cut_left(42.0).center(42.0, 42.0);
    ui.plate(i, 21.0, c.badge);
    ui.p.icon(g::USB, i, 18.0, c.text);
    q.cut_left(10.0);
    let label = tr("Eject");
    let b = q.cut_right(ui.p.measure(label, 12.0, 600) + 24.0);
    let b = b.center(b.w, 28.0);
    q.cut_right(8.0);
    ui.text(&name, if sub.is_empty() { q } else { rect(q.x, q.cy() - 17.0, q.w, 18.0) }, 13.5, 600, c.text);
    ui.text(&sub, rect(q.x, q.cy() + 1.0, q.w, 16.0), 12.0, 400, c.dim);
    if let Some(first) = d.disks.first().filter(|_| !going) {
        ui.spot(r, &name, 20.0, Act::Url(format!("{}:\\", first.letter))).detail = sub;
        ui.plate(b, 10.0, c.track);
        ui.center(label, b, 12.0, 600, c.text);
        ui.spot(b, &pair(label, name), 10.0, Act::Eject(d.number));
    }
}

/// What the battery is doing, in words.
pub fn battery(b: &smooth_platform::power::Battery) -> String {
    if b.charging {
        tr("Charging").to_string()
    } else if b.plugged {
        tr("Plugged in").to_string()
    } else {
        b.minutes.map_or(tr("On battery").to_string(), |m| tr("{} left").replace("{}", &smooth_core::i18n::span(m as i64 * 60)))
    }
}

fn wifi(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.wifi.unwrap_or(false);
    head(ui, &mut a, "Wi-Fi", st.net.wifi.map(|on| (on, Act::Wifi(!on))));
    let mut foot = a.cut_bottom(36.0);
    if on {
        let refresh = foot.cut_left(132.0);
        foot.cut_left(8.0);
        if st.net.scanning {
            ui.button(refresh, None, tr("Refreshing…"), Kind::Quiet, Act::None).glow = None;
        } else {
            ui.button(refresh, Some(g::REFRESH), tr("Refresh"), Kind::Normal, Act::RefreshWifi);
        }
    }
    ui.button(foot, None, tr("Network settings"), Kind::Normal, Act::Url("ms-settings:network-wifi".into()));
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::WIFI[0], tr("Wi-Fi is off"), "");
    } else if st.net.blocked {
        ui.empty(rect(a.x, a.y, a.w, a.h - 40.0), g::PLACE, tr("Windows hides the network list"), tr("Allow location access for desktop apps"));
        ui.button(rect(a.cx() - 90.0, a.bottom() - 110.0, 180.0, 34.0), None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-location".into()));
    } else if st.net.networks.is_empty() {
        ui.empty(a, g::WIFI[4], tr("Looking for networks…"), "");
    } else {
        let ask = st.wifi_ask.as_deref().is_some_and(|ssid| st.net.networks.iter().any(|w| w.ssid == ssid));
        let more = ask as usize + st.net.networks.iter().filter(|w| opened(st, w)).count();
        ui.out.body = Some((a, st.net.networks.len() as f32 * PITCH + more as f32 * MORE));
    }
}

/// What a click on a paired device does. Only headphones and speakers can be asked, and one that was asked is left alone
/// until it has answered. Windows knows more about the others.
fn device(st: &State, d: &Bluetooth) -> Option<Act> {
    match st.net.asked(d) {
        Some(a) if !a.failed => None,
        _ if d.audio => Some(Act::Device(d.container, !d.connected)),
        _ => Some(Act::Url(DEVICES.into())),
    }
}

/// Whether there are buttons under a network: when the one in use was clicked, and when a saved one could not be joined.
/// Its password may have changed, and Windows asks for the new one only after the old one is forgotten.
fn opened(st: &State, w: &Wifi) -> bool {
    let is = |n: &Option<String>| n.as_deref() == Some(&w.ssid);
    !is(&st.net.joining) && if w.connected { is(&st.wifi_open) } else { w.known && is(&st.net.failed) }
}

/// What a click on a network does. The one in use is not given up before somebody has seen what the button says,
/// and one that is being joined is left alone.
fn click(st: &State, w: &Wifi) -> Option<Act> {
    match () {
        _ if st.net.joining.as_deref() == Some(&w.ssid) => None,
        _ if w.connected => Some(Act::Network(w.ssid.clone())),
        _ => Some(Act::Connect(w.ssid.clone(), w.secure && !w.known)),
    }
}

/// What a click on the tile does: with a single VPN there is nothing to choose.
fn dial(st: &State) -> Act {
    let all = &st.net.vpns;
    match (all.iter().find(|v| v.connected), all.as_slice()) {
        _ if st.net.dialing.is_some() => Act::Open(What::Quick(Quick::Vpn)),
        (Some(v), _) => Act::Vpn(v.name.clone(), false),
        (_, [v]) => Act::Vpn(v.name.clone(), true),
        (_, []) => page(Tile::Vpn),
        _ => Act::Open(What::Quick(Quick::Vpn)),
    }
}

fn bluetooth(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.bluetooth.unwrap_or(false);
    head(ui, &mut a, "Bluetooth", st.net.bluetooth.map(|on| (on, Act::Bluetooth(!on))));
    let foot = a.cut_bottom(36.0);
    ui.button(foot, Some(g::ADD), tr("Devices"), Kind::Normal, Act::Url(DEVICES.into()));
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::BLUETOOTH, tr("Bluetooth is off"), "");
    } else if st.net.devices.is_empty() {
        ui.empty(a, g::BLUETOOTH, tr("No paired devices"), "");
    } else {
        ui.out.body = Some((a, st.net.devices.len() as f32 * PITCH));
    }
}

fn power(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    head(ui, &mut a, tr("Power"), None);
    if let Some(b) = &st.battery {
        let mut r = a.cut_top(72.0);
        a.cut_top(12.0);
        ui.plate(r, 20.0, c.card);
        r = r.inset(18.0, 0.0);
        let col = battery_color(b, &c, c.text);
        capsule(ui, r.cut_left(56.0).center(56.0, 30.0), b.percent, col);
        r.cut_left(16.0);
        let value = smooth_core::i18n::percent(b.percent);
        ui.text(&value, rect(r.x, r.cy() - 21.0, r.w, 22.0), 17.0, 600, c.text);
        ui.text(&battery(b), rect(r.x, r.cy() + 2.0, r.w, 18.0), 12.0, 400, c.dim);
        if b.percent <= 10 && !b.plugged {
            ui.p.icon(g::WARNING, r.cut_right(24.0), 18.0, c.alert);
        }
        if b.saver {
            ui.p.icon(g::LEAF, r.cut_right(24.0), 18.0, c.warn);
        }
    }
    if let Some(m) = st.mode {
        ui.text(tr("Mode"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        modes(ui, a.cut_top(42.0), m);
        a.cut_top(12.0);
    }
    ui.text(tr("Plan"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
    ui.button(a.cut_bottom(36.0), None, tr("Power settings"), Kind::Normal, Act::Url("ms-settings:powersleep".into()));
    a.cut_bottom(8.0);
    ui.out.body = Some((a, st.plans.len() as f32 * PITCH));
}

/// The three modes side by side, the chosen one in cream. A longer word takes from the shorter ones.
fn modes(ui: &mut Ui, r: Rect, chosen: Mode) {
    let c = ui.c;
    ui.plate(r, 18.0, c.card);
    let all = [Mode::Efficiency, Mode::Balanced, Mode::Performance];
    let mut left = r.inset(3.0, 3.0);
    let need = all.map(|m| ui.p.measure(mode_name(m), 12.5, 600) + 14.0);
    let room = left.w - 6.0;
    let even = need.iter().all(|w| *w <= room / 3.0);
    let total: f32 = need.iter().sum();
    for (m, need) in all.into_iter().zip(need) {
        let cell = left.cut_left(if even { room / 3.0 } else { room * need / total });
        left.cut_left(3.0);
        let on = m == chosen;
        if on {
            ui.p.fill(cell, 15.0, c.chosen);
        }
        ui.center(mode_name(m), cell.inset(3.0, 0.0), 12.5, if on { 600 } else { 400 }, if on { c.on_chosen } else { c.dim });
        ui.spot(cell, mode_name(m), 15.0, Act::Mode(m)).role = Role::Radio(on);
    }
}

pub fn body(ui: &mut Ui, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    match q {
        Quick::Tray => {
            for i in every_tray(st) {
                let r = a.cut_top(46.0).inset(0.0, 2.0);
                let key = st.tray[i].pin_key.clone();
                let label = tray_label(st, i);
                let on = st.cfg.bar.tray_pins.contains(&key);
                let hidden = st.cfg.bar.tray_hidden.contains(&key);
                ui.plate(r, 13.0, c.card);
                let mut row = r.inset(12.0, 0.0);
                if hidden {
                    let label = tr("Show again");
                    let w = ui.p.measure(label, 13.0, 600) + 24.0;
                    ui.button(row.cut_right(w).center(w, 28.0), None, label, Kind::Normal, toggle_hidden(key));
                    row.cut_right(8.0);
                } else {
                    ui.toggle(r, 12.0, 13.0, on, &label, toggle_pin(key.clone()));
                    row.cut_right(50.0);
                    ui.icon_button(row.cut_right(28.0).center(28.0, 28.0), g::HIDE, tr("Hide this icon"), toggle_hidden(key)).tip = Some(tr("Hide this icon").into());
                    row.cut_right(6.0);
                }
                ui.picture(&IconRef::File(format!("tray:{i}")), row.cut_left(22.0).center(16.0, 16.0));
                row.cut_left(10.0);
                ui.text(&label, row, 13.0, 500, if hidden { c.dim } else { c.text });
            }
        }
        Quick::Wifi => {
            for w in &st.net.networks {
                let (ask, open) = (st.wifi_ask.as_deref() == Some(&w.ssid), opened(st, w));
                let mut card = a.cut_top(ROW + (ask as usize + open as usize) as f32 * MORE);
                a.cut_top(8.0);
                let failed = !w.connected && st.net.failed.as_deref() == Some(&w.ssid);
                ui.plate(card, 20.0, c.card);
                if failed {
                    ui.p.stroke(card, 20.0, 1.5, c.alert);
                }
                let whole = card;
                let r = card.cut_top(ROW);
                let act = click(st, w);
                let joining = act.is_none();
                if let Some(act) = act {
                    let s = ui.spot(r, &w.ssid, 20.0, act);
                    s.role = Role::Radio(w.connected);
                    // With buttons below, the card is what is seen, not the row in it.
                    s.face = Some((whole, 20.0));
                }
                let mut q = r.inset(8.0, 0.0);
                let i = q.cut_left(42.0).center(42.0, 42.0);
                // An alert is a sign of its own, not only another colour.
                if failed && !joining {
                    ui.p.icon(g::WARNING, i, 24.0, c.alert);
                } else {
                    disc(ui, i, g::WIFI[(w.signal as usize / 25).clamp(1, 4)], w.connected, None);
                    // The waves that do not arrive stay faintly, so that a weak one does not look like a dot.
                    let ink = if w.connected { c.on_accent } else { c.text };
                    ui.p.icon(if w.connected { signs::solid(g::WIFI[4]) } else { g::WIFI[4] }, i, 19.0, ink.alpha(0.3));
                }
                q.cut_left(10.0);
                if w.secure {
                    ui.p.icon(g::LOCK, q.cut_right(28.0), 13.0, c.dim);
                }
                let (sub, col) = if joining {
                    (tr("Connecting…"), c.dim)
                } else if w.connected {
                    (tr("Connected"), c.dim)
                } else if failed {
                    (tr("Could not connect"), c.text)
                } else {
                    ("", c.dim)
                };
                names(ui, q, &w.ssid, sub, col);
                let mut card = card.inset(10.0, 0.0);
                if open {
                    let mut f = card.cut_top(MORE).inset(0.0, 4.0);
                    f.y -= 4.0;
                    if st.wifi_forget.as_deref() == Some(&w.ssid) {
                        ui.button(f.cut_right(84.0), None, tr("Forget"), Kind::Primary, Act::Forget(w.ssid.clone()));
                        f.cut_right(8.0);
                        ui.button(f.cut_right(84.0), None, tr("Cancel"), Kind::Normal, Act::AskForget(None));
                        f.cut_right(8.0);
                        f.cut_left(4.0);
                        ui.text(tr("Forget this network?"), f, 13.0, 400, c.text);
                    } else {
                        if w.connected {
                            let half = if w.known { (f.w - 8.0) / 2.0 } else { f.w };
                            ui.button(f.cut_left(half), None, tr("Disconnect"), Kind::Normal, Act::Disconnect);
                            f.cut_left(8.0);
                        }
                        if w.known {
                            ui.button(f, None, tr("Forget"), Kind::Normal, Act::AskForget(Some(w.ssid.clone())));
                        }
                    }
                }
                if ask {
                    let mut f = card.cut_top(MORE).inset(0.0, 4.0);
                    f.y -= 4.0;
                    ui.button(f.cut_right(104.0), None, tr("Connect"), Kind::Primary, Act::Submit(Field::WifiPassword));
                    f.cut_right(6.0);
                    let eye = f.cut_right(34.0);
                    let s = ui.icon_button(eye, if st.wifi_show { g::HIDE } else { g::SEE }, tr("Show password"), Act::ShowPassword);
                    s.role = Role::Toggle(st.wifi_show);
                    // A round lights up; all of its place can be clicked.
                    s.face = Some((eye.center(34.0, 34.0), 17.0));
                    f.cut_right(2.0);
                    ui.field(f, Field::WifiPassword, tr("Password"), Some(g::KEY), 13.0);
                }
            }
        }
        Quick::Bluetooth => {
            for d in &st.net.devices {
                let r = a.cut_top(ROW);
                a.cut_top(8.0);
                let (sub, col) = match st.net.asked(d) {
                    Some(a) if !a.failed => (under_way(a.connect), c.dim),
                    Some(a) => (if a.connect { tr("Could not connect") } else { tr("That did not work") }, c.warn),
                    None => (if d.connected { tr("Connected") } else { tr("Paired") }, c.dim),
                };
                line(ui, r, (Tile::Bluetooth, device_glyph(d.kind)), &d.name, (sub, col), d.connected, d.battery, device(st, d));
            }
        }
        Quick::Vpn => {
            for v in &st.net.vpns {
                let r = a.cut_top(ROW);
                a.cut_top(8.0);
                let (sub, act) = match &st.net.dialing {
                    Some((name, connect)) if *name == v.name => (under_way(*connect), None),
                    _ => (if v.connected { tr("Connected") } else { tr("Not connected") }, Some(Act::Vpn(v.name.clone(), !v.connected))),
                };
                line(ui, r, (Tile::Vpn, g::VPN), &v.name, (sub, c.dim), v.connected, None, act);
            }
        }
        Quick::Sound => {
            // Windows also has spatial sound, and an output of its own for each app.
            part(ui, a.cut_top(28.0), tr("Play through"), "ms-settings:sound");
            for d in &st.sound.devices {
                let r = a.cut_top(ROW);
                a.cut_top(8.0);
                let glyph = if d.headphones { g::HEADPHONES } else { g::SPEAKER };
                choice(ui, r, glyph, &d.name, d.id == st.sound.device, Act::Output(d.id.clone()));
            }
            a.cut_top(8.0);
            part(ui, a.cut_top(28.0), tr("Apps"), "ms-settings:apps-volume");
            sessions(ui, a);
        }
        Quick::Power => {
            for p in &st.plans {
                let r = a.cut_top(ROW);
                a.cut_top(8.0);
                choice(ui, r, g::SPEED, &p.name, p.active, Act::Plan(p.id));
            }
        }
        Quick::Main if st.mixer => sessions(ui, a),
        Quick::Main => small_tiles(ui, a),
    }
}

/// A heading with the way to the page of Windows that can do more.
fn part(ui: &mut Ui, r: Rect, title: &str, page: &str) {
    let mut r = r.inset(4.0, 0.0);
    let more = tr("Windows settings");
    let b = ui.icon_button(r.cut_right(28.0).center(28.0, 28.0), g::SETTINGS, &pair(title, more), Act::Url(page.into()));
    b.tip = Some(more.into());
    ui.text(title, r, 12.5, 600, ui.c.dim);
}

fn under_way(connect: bool) -> &'static str {
    if connect {
        tr("Connecting…")
    } else {
        tr("Disconnecting…")
    }
}
/// Something that can be connected, and how things stand. Without anything to do it is left alone.
#[allow(clippy::too_many_arguments)]
fn line(ui: &mut Ui, r: Rect, (t, glyph): (Tile, char), name: &str, (sub, col): (&str, smooth_core::color::Color), on: bool, battery: Option<u8>, act: Option<Act>) {
    let c = ui.c;
    ui.plate(r, 20.0, c.card);
    let mut q = r.inset(8.0, 0.0);
    disc(ui, q.cut_left(42.0).center(42.0, 42.0), glyph, on, None);
    q.cut_left(10.0);
    match &act {
        Some(Act::Device(_, connect) | Act::Vpn(_, connect)) => {
            let label = if *connect { tr("Connect") } else { tr("Disconnect") };
            let b = q.cut_right(ui.p.measure(label, 12.0, 600) + 24.0);
            let b = b.center(b.w, 30.0);
            ui.plate(b, 15.0, c.track);
            ui.center(label, b, 12.0, 600, c.text);
        }
        Some(_) => ui.p.icon(g::RIGHT, q.cut_right(18.0), 11.0, c.dim),
        None => {}
    }
    if let Some(b) = battery {
        q.cut_right(if act.is_some() { 10.0 } else { 0.0 });
        let value = smooth_core::i18n::percent(b);
        let w = ui.p.measure(&value, 12.5, 600) + 2.0;
        ui.right(&value, q.cut_right(w), 12.5, 600, c.text);
        q.cut_right(6.0);
        // A low one gets the red sign of an alert in place of the picture of a battery.
        if device_color(b, &c) == c.dim {
            capsule(ui, q.cut_right(22.0).center(22.0, 11.0), b, c.text);
        } else {
            ui.p.icon(g::WARNING, q.cut_right(18.0), 14.0, c.alert);
        }
    }
    q.cut_right(8.0);
    names(ui, q, name, sub, col);
    if let Some(act) = act {
        let s = ui.spot(r, name, 20.0, act);
        s.detail = sub.into();
        s.alt = page(t);
    }
}

/// The outputs and the apps, with their headings.
fn sound_height(st: &State) -> f32 {
    28.0 + st.sound.devices.len() as f32 * PITCH + 8.0 + 28.0 + session_height(st)
}

fn session_height(st: &State) -> f32 {
    st.sound.sessions.len().max(1) as f32 * SESSION
}

fn sessions(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.sound.sessions.is_empty() {
        ui.text(tr("Nothing is playing"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.faint);
    }
    for s in &st.sound.sessions {
        let mut r = a.cut_top(SESSION).inset(0.0, 6.0);
        let name = if s.exe.is_empty() { tr("System sounds").to_string() } else { st.app_name(&s.exe) };
        let i = r.cut_left(42.0).center(42.0, 42.0);
        if s.exe.is_empty() {
            disc(ui, i, if s.muted { g::MUTE } else { g::SPEAKER }, false, None);
        } else {
            ui.picture(&IconRef::App(s.exe.clone()), i.center(30.0, 30.0));
        }
        ui.spot(i, &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }), 21.0, Act::MuteApp(s.exe.clone(), !s.muted)).role = Role::Toggle(s.muted);
        r.cut_left(10.0);
        let mut top = r.cut_top(18.0);
        let value = if s.muted { tr("Muted").to_string() } else { percent(s.volume) };
        let w = ui.p.measure(&value, 13.0, 600) + 2.0;
        ui.right(&value, top.cut_right(w), 13.0, 600, if s.muted { c.dim } else { c.text });
        top.cut_right(8.0);
        ui.text(&name, top, 13.5, 600, c.text);
        r.cut_top(4.0);
        let line = rect(r.x, r.y, r.w, 22.0);
        let v = if s.muted { 0.0 } else { s.volume };
        let full = line.w * v.clamp(0.0, 1.0);
        ui.plate(line, 8.0, c.track);
        if full >= 1.0 {
            ui.p.fill(rect(line.x, line.y, full.max(16.0), line.h), 8.0, c.chosen);
        }
        if full >= 20.0 {
            ui.p.fill(rect(line.x + full - THUMB - 1.5, line.y + 5.0, 3.0, 12.0), 1.5, c.on_chosen.alpha(0.55));
        }
        let s = ui.spot(line, &name, 0.0, Act::Slide(Slide::Mixer(s.exe.clone())));
        s.role = Role::Slider;
        s.glow = None;
        s.face = Some((line, 8.0));
        s.value = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_paired_device_answers_a_click() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let (phones, mouse) = (Bluetooth { container: 1, audio: true, ..Default::default() }, Bluetooth { container: 2, ..Default::default() });
        assert!(matches!(device(&st, &phones), Some(Act::Device(1, true))));
        assert!(matches!(device(&st, &Bluetooth { connected: true, ..phones.clone() }), Some(Act::Device(_, false))));
        assert!(matches!(device(&st, &mouse), Some(Act::Url(u)) if u == DEVICES));
        let asked = |failed| vec![smooth_platform::net::Asked { device: 1, connect: true, failed }];
        st.net.asked = asked(false);
        assert!(device(&st, &phones).is_none() && device(&st, &mouse).is_some());
        st.net.asked = asked(true);
        assert!(matches!(device(&st, &phones), Some(Act::Device(_, true))));
    }
    #[test]
    fn mixer_keeps_volume_and_tray_in_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let easel = crate::ui::tests::Easel::new();
        let sh = &easel.gfx.shared;
        let closed = size(&st, sh, ctx, Quick::Main);
        st.mixer = true;
        assert_eq!(size(&st, sh, ctx, Quick::Main), closed);
        assert_eq!(session_height(&st), 56.0);
        st.sound.sessions = vec![smooth_platform::audio::Session { exe: String::new(), volume: 0.5, muted: false, playing: true }; 10];
        assert_eq!(size(&st, sh, ctx, Quick::Main), closed);
        assert_eq!(session_height(&st), 560.0);
    }
    #[test]
    fn project_opens_the_windows_chooser_and_offers_display_settings() {
        use crate::ui::tests::{screen, state, Easel};
        let mut st = state();
        st.cfg.quick.tiles = vec![Tile::Project];
        let ctx = screen(1080.0);
        let easel = Easel::new();
        let out = easel.draw(&st, ctx, size(&st, &easel.gfx.shared, ctx, Quick::Main), |ui| draw(ui, Quick::Main));
        let spot = out.spots.iter().find(|s| s.label == tr("Project")).unwrap();
        assert!(matches!(spot.role, Role::Button));
        assert!(matches!(&spot.act, Act::Url(path) if path == &smooth_platform::util::system("DisplaySwitch.exe")));
        assert!(matches!(&spot.alt, Act::Url(url) if url == "ms-settings:display"));
    }
    #[test]
    fn every_tile_that_was_chosen_is_there_and_answers() {
        use crate::ui::tests::{screen, state, Easel};
        let easel = Easel::new();
        let sh = &easel.gfx.shared;
        let mut st = state();
        st.battery = Some(smooth_platform::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: None });
        let ctx = screen(1080.0);
        for n in 0..=Tile::ALL.len() {
            st.cfg.quick.tiles = Tile::ALL[..n].to_vec();
            let (w, h) = size(&st, sh, ctx, Quick::Main);
            let out = easel.draw(&st, ctx, (w, h), |ui| draw(ui, Quick::Main));
            // Whatever is chosen, the last row ends where the panel does.
            assert_eq!(out.spots.iter().map(|s| s.r.bottom()).fold(0.0, f32::max), h - END);
            let volume = out.spots.iter().find(|s| matches!(s.act, Act::Slide(Slide::Volume))).unwrap().r;
            let above = out.spots.iter().filter(|s| s.r.bottom() <= volume.y && s.r.w > 100.0).count();
            let cell = |w: f32| (4..=5).any(|n| (cells(n).1 - 6.0 - w).abs() < 0.1);
            let below = out.spots.iter().filter(|s| s.r.y >= volume.bottom() && cell(s.r.w)).count();
            let wide = Tile::ALL[..n].iter().filter(|t| t.wide()).count();
            assert_eq!((above, below), (wide, n - wide));
        }
        // A screen too low for one column, but wide enough, has two, and nothing to scroll.
        let low = screen(520.0);
        let (w, h) = size(&st, sh, low, Quick::Main);
        assert!(w > W && h <= 520.0 - 24.0, "{w} {h}");
        // On a lower and narrow one they are in a list, and the row below stays in reach.
        let ctx = Ctx { w: 700.0, ..screen(420.0) };
        let (w, h) = size(&st, sh, ctx, Quick::Main);
        assert_eq!(w, W);
        let out = easel.draw(&st, ctx, (w, h), |ui| draw(ui, Quick::Main));
        assert_eq!(out.spots.last().unwrap().r.bottom(), h - END);
        let (area, whole) = out.body.unwrap();
        let list = easel.draw(&st, ctx, (area.w, whole), |ui| body(ui, Quick::Main));
        assert!(area.h < whole && list.spots.last().unwrap().r.bottom() == whole);
    }

    /// What lights up has the corners and the sides of what is painted there, and never takes in the name below it.
    #[test]
    fn what_lights_up_is_what_is_drawn() {
        use crate::ui::tests::{screen, state, Easel};
        let easel = Easel::new();
        let mut st = state();
        st.cfg.quick.tiles = Tile::ALL.to_vec();
        st.battery = Some(smooth_platform::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: None });
        st.night = Some(true);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app".into();
        icon.image = Some(std::sync::Arc::new(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![0; 4] }));
        st.tray.push(icon);
        let ctx = screen(1080.0);
        let (w, h) = size(&st, &easel.gfx.shared, ctx, Quick::Main);
        let (wide, high) = (w as u32, h as u32);
        let mut out = Default::default();
        let pixels = easel.gfx.offscreen(wide, high, 1.0, |p| {
            p.inner(rect(0.0, 0.0, w, h), |p| {
                let mut ui = Ui::new(p, &st, ctx);
                draw(&mut ui, Quick::Main);
                out = ui.done();
            })
        });
        let pixels = pixels.unwrap();
        let painted = |x: f32, y: f32| pixels[(y as u32 * wide + x as u32) as usize * 4 + 3] > 0;

        let more = pair("", tr("more"));
        let bare = |s: &Spot| [tr("Power"), tr("Settings"), tr("Lock")].contains(&s.label.as_str()) && s.r.w == 36.0 || s.label.ends_with(&more);
        let leading: Vec<&str> = Tile::ALL.iter().filter(|t| leads(**t)).map(|t| tile(*t).1).collect();
        let mut seen = (0, 0);
        for s in &out.spots {
            let Some((r, q)) = s.highlight() else { continue };
            assert!(r.x >= s.r.x - 5.0 && r.right() <= s.r.right() + 5.0 && r.y >= s.r.y && r.bottom() <= s.r.bottom(), "{} reaches out of what can be clicked", s.label);
            if leading.contains(&s.label.as_str()) {
                // No pill is painted: the shape takes the sign and stops where the name begins.
                assert_eq!((r.y, r.h, r.w, q), (s.r.y, 28.0, s.r.w, 14.0), "{}", s.label);
                seen.1 += 1;
                continue;
            }
            if bare(s) {
                assert!(r.w == r.h && q == r.w / 2.0, "{} lights up as a round", s.label);
                continue;
            }
            let on_sides = [(r.cx(), r.y, 0.0, 1.0), (r.cx(), r.bottom(), 0.0, -1.0), (r.x, r.cy(), 1.0, 0.0), (r.right(), r.cy(), -1.0, 0.0)];
            for (x, y, dx, dy) in on_sides {
                assert!(painted(x + 1.5 * dx, y + 1.5 * dy), "{}: {r:?} is larger than what is drawn", s.label);
                assert!(!painted(x - 2.0 * dx, y - 2.0 * dy), "{}: {r:?} is smaller than what is drawn", s.label);
            }
            // On the diagonal the arc is this far in from both sides.
            let d = q * (1.0 - std::f32::consts::FRAC_1_SQRT_2);
            for (x, y, dx, dy) in [(r.x, r.y, 1.0, 1.0), (r.right(), r.y, -1.0, 1.0), (r.x, r.bottom(), 1.0, -1.0), (r.right(), r.bottom(), -1.0, -1.0)] {
                assert!(painted(x + (d + 1.5) * dx, y + (d + 1.5) * dy), "{}: corners rounder than {q}", s.label);
                assert!(!painted(x + (d - 1.5) * dx, y + (d - 1.5) * dy), "{}: corners less round than {q}", s.label);
            }
            seen.0 += 1;
        }
        // Wide tiles, small ones that switch, the mixer and the icon in the background; and all that lead further.
        let switches = Tile::ALL.iter().filter(|t| !leads(**t)).count();
        assert!(seen.0 >= switches + 2 && seen.1 == leading.len(), "{seen:?}");
    }

    #[test]
    fn icons_in_the_background_are_never_squeezed() {
        use crate::ui::tests::{state, Easel};
        let easel = Easel::new();
        let sh = &easel.gfx.shared;
        for (w, h, n) in [(853.0, 480.0, 14), (910.0, 512.0, 20), (960.0, 540.0, 28), (1024.0, 576.0, 28), (853.0, 480.0, 28)] {
            let mut st = state();
            for i in 0..n {
                let mut icon = smooth_platform::tray::Icon::default();
                icon.pin_key = format!("app{i}");
                icon.image = Some(std::sync::Arc::new(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![0; 4] }));
                st.tray.push(icon);
            }
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            let size = size(&st, sh, ctx, Quick::Main);
            assert!(size.1 <= h - 24.0);
            let out = easel.draw(&st, ctx, size, |ui| draw(ui, Quick::Main));
            let foot = out.spots.last().unwrap().r.y;
            let icons: Vec<_> = out.spots.iter().filter(|s| matches!(s.act, Act::Tray(_))).collect();
            assert_eq!(icons.len(), n);
            assert!(icons.iter().all(|s| s.r.h == 44.0 && s.r.bottom() <= foot), "{w}x{h}, {n}: {:?}", icons.last().map(|s| s.r));
        }
    }
    /// Every language, without switching to it: other tests count on English.
    #[test]
    fn no_word_under_a_small_tile_is_cut_apart() {
        let easel = crate::ui::tests::Easel::new();
        let sh = &easel.gfx.shared;
        let names = [
            "Quiet",
            "Focus",
            "Ailune dark",
            "Ailune light",
            "Screenshot",
            "Colour picker",
            "Night light",
            "Windows dark",
            "Airplane mode",
            "Hotspot",
            "Battery saver",
            "Muted",
            "Microphone",
            "Cast",
            "Project",
            "Accessibility",
        ];
        let lang = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/src/lang");
        let mut long = vec![];
        for file in std::fs::read_dir(lang).unwrap().flatten() {
            let text = std::fs::read_to_string(file.path()).unwrap();
            for line in text.lines() {
                let Some((_, word)) = line.split_once(" = ").filter(|(key, _)| names.contains(key)) else { continue };
                if !fits(sh, word, cells(SMALL_COLS).1) {
                    long.push(format!("{}: {word}", file.file_name().to_string_lossy()));
                }
            }
        }
        assert!(long.is_empty(), "{long:#?}");
    }
}
