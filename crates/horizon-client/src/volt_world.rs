//! The launcher's own flat interface: home screen, bottom navigation, first-run
//! account choice and launch screen. Everything is drawn from plain rounded
//! rectangles and text through [`Ui`], so it needs no game files and renders on
//! the host for previews and tests as well as on the phone.

use crate::ui_theme::{Face, Ui, color::hex};

/// A destination on the home screen or navigation bar. The Android launcher
/// maps each one to a launcher action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hot {
    Home,
    Play,
    Account,
    Instances,
    Wardrobe,
    Mods,
    Packs,
    Shaders,
    Controls,
    Mouse,
    Settings,
    Worlds,
    ImportZip,
    About,
    /// Lower the game resolution by one step.
    ResDown,
    /// Raise the game resolution by one step.
    ResUp,
    /// Set the game resolution to this percentage.
    ResSet(u32),
}

/// A tappable rectangle `[x, y, w, h]` in dp.
pub type Target = ([f32; 4], Hot);

/// What the big button offers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlayState {
    Ready,
    Download,
    Retry,
    /// Overall install progress, 0..=1.
    Installing(f32),
}

/// The data the home screen shows.
pub struct HomeView<'a> {
    pub player: &'a str,
    pub account_kind: &'a str,
    pub profile: u32,
    pub played: &'a str,
    pub play: PlayState,
    pub error: Option<&'a str>,
    /// A short status message, empty when there is nothing to say.
    pub note: &'a str,
    /// Game resolution in percent of the screen.
    pub resolution: u32,
    /// The screen size in real pixels.
    pub screen: [u32; 2],
}

/// The launcher's name.
pub const TITLE: &str = "Minecraft Rust Edition";
/// The default accent colour.
pub const GOLD: u32 = 0xf2b632;
/// The smallest and largest resolution the launcher offers, and its step.
pub const RES_MIN: u32 = 25;
pub const RES_MAX: u32 = 100;
pub const RES_STEP: u32 = 5;

const BG: u32 = 0x111418;
const PANEL: u32 = 0x1b2027;
const RAISED: u32 = 0x252c36;
const LINE: u32 = 0x333c49;
const TEXT: u32 = 0xf1f4f8;
const MUTED: u32 = 0x9aa5b4;
const DANGER: u32 = 0xff7a7a;

fn rgb(c: u32) -> u32 {
    hex(c, 255)
}

/// Black or white, whichever reads better on `accent`.
fn on_accent(accent: u32) -> u32 {
    let [r, g, b] = [16, 8, 0].map(|s| ((accent >> s) & 0xff) as f32);
    if 0.299 * r + 0.587 * g + 0.114 * b > 150.0 {
        rgb(0x14161a)
    } else {
        rgb(0xffffff)
    }
}

/// The plain page background.
pub fn background(ui: &mut Ui, w: f32, h: f32) {
    ui.rounded(0.0, 0.0, w, h, 0.0, rgb(BG));
}

fn card(ui: &mut Ui, r: [f32; 4], color: u32) {
    ui.rounded(r[0], r[1], r[2], r[3], 12.0, rgb(color));
    ui.border(r[0], r[1], r[2], r[3], 12.0, rgb(LINE));
}

/// One line of text, cut to `width`.
fn label(ui: &mut Ui, face: Face, size: f32, x: f32, y: f32, width: f32, color: u32, text: &str) {
    let fitted = ui.fit_text(face, size, text, width.max(4.0));
    ui.text(face, size, x, y, color, &fitted);
}

fn centered(ui: &mut Ui, face: Face, size: f32, r: [f32; 4], color: u32, text: &str) {
    let fitted = ui.fit_text(face, size, text, (r[2] - 6.0).max(4.0));
    let w = ui.measure(face, size, &fitted);
    let line = (size * 1.45).round();
    ui.text(
        face,
        size,
        r[0] + (r[2] - w) / 2.0,
        r[1] + (r[3] - line) / 2.0,
        color,
        &fitted,
    );
}

/// A small flat icon for `hot`, `size` dp square, centred on `(cx, cy)`.
pub fn icon(ui: &mut Ui, hot: Hot, cx: f32, cy: f32, size: f32, color: u32) {
    let u = size / 20.0;
    let bar = |ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, r: f32| {
        ui.rounded(cx + x * u, cy + y * u, w * u, h * u, r * u, color);
    };
    let ring = |ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, r: f32| {
        ui.border(cx + x * u, cy + y * u, w * u, h * u, r * u, color);
    };
    match hot {
        Hot::Home => {
            ring(ui, -8.0, -4.0, 16.0, 13.0, 3.0);
            bar(ui, -5.0, -8.0, 10.0, 3.0, 1.5);
            bar(ui, -2.0, 1.0, 4.0, 8.0, 1.0);
        }
        Hot::Play => {
            bar(ui, -6.0, -8.0, 4.0, 16.0, 1.0);
            bar(ui, -2.0, -5.0, 4.0, 10.0, 1.0);
            bar(ui, 2.0, -2.0, 4.0, 4.0, 1.0);
        }
        Hot::Account => {
            ring(ui, -4.5, -9.0, 9.0, 9.0, 4.5);
            ring(ui, -8.0, 2.0, 16.0, 7.0, 3.5);
        }
        Hot::Wardrobe => {
            ring(ui, -5.0, -6.0, 10.0, 15.0, 2.0);
            bar(ui, -9.0, -6.0, 5.0, 6.0, 1.0);
            bar(ui, 4.0, -6.0, 5.0, 6.0, 1.0);
        }
        Hot::Instances => {
            ring(ui, -9.0, -5.0, 13.0, 13.0, 3.0);
            bar(ui, 5.0, -8.0, 2.0, 9.0, 1.0);
            bar(ui, 1.5, -4.5, 9.0, 2.0, 1.0);
        }
        Hot::Mods => {
            ring(ui, -8.0, -8.0, 7.0, 7.0, 1.5);
            bar(ui, 1.0, -8.0, 7.0, 7.0, 1.5);
            ring(ui, -8.0, 1.0, 7.0, 7.0, 1.5);
            ring(ui, 1.0, 1.0, 7.0, 7.0, 1.5);
        }
        Hot::Packs => {
            for y in [-7.0, -1.5, 4.0] {
                bar(ui, -8.0, y, 16.0, 3.5, 1.5);
            }
        }
        Hot::Shaders => {
            ring(ui, -5.5, -5.5, 11.0, 11.0, 5.5);
            bar(ui, -1.0, -10.0, 2.0, 3.0, 1.0);
            bar(ui, -1.0, 7.0, 2.0, 3.0, 1.0);
            bar(ui, -10.0, -1.0, 3.0, 2.0, 1.0);
            bar(ui, 7.0, -1.0, 3.0, 2.0, 1.0);
        }
        Hot::Controls => {
            ring(ui, -10.0, -6.0, 20.0, 12.0, 6.0);
            bar(ui, -7.0, -1.0, 7.0, 2.0, 1.0);
            bar(ui, -4.5, -3.5, 2.0, 7.0, 1.0);
            bar(ui, 3.0, -2.0, 3.0, 3.0, 1.5);
        }
        Hot::Mouse => {
            ring(ui, -6.0, -9.0, 12.0, 18.0, 6.0);
            bar(ui, -1.0, -6.0, 2.0, 6.0, 1.0);
        }
        Hot::Settings => {
            bar(ui, -8.0, -5.0, 16.0, 2.0, 1.0);
            bar(ui, -4.0, -7.0, 5.0, 6.0, 2.5);
            bar(ui, -8.0, 4.0, 16.0, 2.0, 1.0);
            bar(ui, 1.0, 2.0, 5.0, 6.0, 2.5);
        }
        Hot::Worlds => {
            ring(ui, -9.0, -9.0, 18.0, 18.0, 9.0);
            bar(ui, -9.0, -1.0, 18.0, 2.0, 1.0);
            bar(ui, -1.0, -9.0, 2.0, 18.0, 1.0);
        }
        Hot::ImportZip => {
            bar(ui, -1.0, -9.0, 2.0, 11.0, 1.0);
            bar(ui, -4.0, -2.0, 8.0, 2.5, 1.0);
            ring(ui, -9.0, 3.0, 18.0, 6.0, 2.0);
        }
        Hot::About => {
            ring(ui, -9.0, -9.0, 18.0, 18.0, 9.0);
            bar(ui, -1.0, -5.0, 2.0, 2.0, 1.0);
            bar(ui, -1.0, -1.0, 2.0, 7.0, 1.0);
        }
        Hot::ResDown | Hot::ResUp | Hot::ResSet(_) => {
            ring(ui, -9.0, -6.0, 18.0, 12.0, 2.0);
        }
    }
}

// ------------------------------------------------------------ navigation bar

/// The navigation bar under every page.
pub const HOTBAR: [(Hot, &str); 8] = [
    (Hot::Home, "Home"),
    (Hot::Mods, "Mods"),
    (Hot::Packs, "Packs"),
    (Hot::Shaders, "Shaders"),
    (Hot::Controls, "Controls"),
    (Hot::Mouse, "Mouse"),
    (Hot::Account, "Accounts"),
    (Hot::Settings, "Settings"),
];

/// Height of the navigation bar in dp.
pub const HOTBAR_H: f32 = 60.0;

/// Draw the navigation bar centred in `width` with its top at `y`.
pub fn hotbar(ui: &mut Ui, width: f32, y: f32, selected: Hot, accent: u32, out: &mut Vec<Target>) {
    let slot = ((width - 20.0) / HOTBAR.len() as f32).min(88.0);
    let total = slot * HOTBAR.len() as f32 + 8.0;
    let x = (width - total) / 2.0;
    card(ui, [x, y, total, HOTBAR_H], PANEL);
    for (i, (hot, text)) in HOTBAR.into_iter().enumerate() {
        let r = [x + 4.0 + i as f32 * slot, y + 4.0, slot, HOTBAR_H - 8.0];
        let on = hot == selected;
        if on {
            ui.rounded(r[0] + 1.0, r[1], r[2] - 2.0, r[3], 10.0, rgb(accent));
        }
        let color = if on { on_accent(accent) } else { rgb(MUTED) };
        let labelled = slot >= 54.0;
        let cy = r[1] + if labelled { 18.0 } else { r[3] / 2.0 };
        icon(
            ui,
            hot,
            r[0] + slot / 2.0,
            cy,
            18.0_f32.min(slot - 14.0),
            color,
        );
        if labelled {
            centered(
                ui,
                Face::LauncherMedium,
                10.5,
                [r[0], r[1] + 33.0, slot, 15.0],
                color,
                text,
            );
        }
        out.push((r, hot));
    }
}

// -------------------------------------------------------------------- home

/// The home screen's tiles: destination, name and one line saying what it does.
pub const MENU: [(Hot, &str, &str); 12] = [
    (Hot::Instances, "Profile", "Switch game profile"),
    (Hot::Worlds, "Worlds", "Your saved worlds"),
    (Hot::Mods, "Mods", "Turn mods on or off"),
    (Hot::Packs, "Resource Packs", "Textures and sounds"),
    (Hot::Shaders, "Shaders", "Lighting effects"),
    (Hot::Wardrobe, "Skins", "Skin and cape"),
    (Hot::Controls, "Controls", "Touch buttons"),
    (Hot::Mouse, "Mouse", "Pointer settings"),
    (Hot::Account, "Accounts", "Add or switch"),
    (Hot::ImportZip, "Import ZIP", "Add a map or pack"),
    (Hot::Settings, "Settings", "All other options"),
    (Hot::About, "About", "Version details"),
];

pub struct HomeLayout {
    pub targets: Vec<Target>,
}

/// Draw the home screen over the whole surface.
pub fn home(ui: &mut Ui, w: f32, h: f32, accent: u32, view: &HomeView) -> HomeLayout {
    let mut out = Vec::new();
    let pad = 10.0;
    let wide = w > h;

    // Title and the account in the top bar.
    let chip_w = (w * 0.34).clamp(150.0, 250.0);
    let title_w = w - chip_w - pad * 3.0;
    let size = if title_w >= 240.0 { 20.0 } else { 15.0 };
    label(
        ui,
        Face::Display,
        size,
        pad + 2.0,
        pad,
        title_w,
        rgb(TEXT),
        TITLE,
    );
    let sub = format!("Version 26.3  •  Played {}", view.played);
    label(
        ui,
        Face::LauncherRegular,
        11.0,
        pad + 2.0,
        pad + 27.0,
        title_w,
        rgb(MUTED),
        &sub,
    );
    let chip = [w - pad - chip_w, pad, chip_w, 44.0];
    card(ui, chip, PANEL);
    ui.rounded(chip[0] + 6.0, chip[1] + 6.0, 32.0, 32.0, 8.0, rgb(accent));
    let initial = view
        .player
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().to_string());
    centered(
        ui,
        Face::LauncherMedium,
        15.0,
        [chip[0] + 6.0, chip[1] + 6.0, 32.0, 32.0],
        on_accent(accent),
        &initial,
    );
    let tw = chip_w - 52.0;
    label(
        ui,
        Face::LauncherMedium,
        13.0,
        chip[0] + 46.0,
        chip[1] + 4.0,
        tw,
        rgb(TEXT),
        view.player,
    );
    label(
        ui,
        Face::LauncherRegular,
        11.0,
        chip[0] + 46.0,
        chip[1] + 23.0,
        tw,
        rgb(MUTED),
        view.account_kind,
    );
    out.push((chip, Hot::Account));

    let top = pad + 52.0;
    let bottom = h - pad;
    let (grid, cols, res, play) = if wide {
        let side = (w * 0.34).clamp(210.0, 300.0);
        let x = w - pad - side;
        let play_h = 58.0;
        let play = [x, bottom - play_h, side, play_h];
        let res = [x, top, side, (play[1] - pad - 16.0 - top).min(128.0)];
        ([pad, top, x - pad * 2.0, bottom - top - 18.0], 4, res, play)
    } else {
        let res = [pad, top, w - pad * 2.0, 118.0];
        let play = [pad, res[1] + res[3] + pad, w - pad * 2.0, 62.0];
        let y = play[1] + play[3] + pad + 16.0;
        ([pad, y, w - pad * 2.0, bottom - y - 18.0], 3, res, play)
    };
    resolution_card(ui, res, accent, view, &mut out);
    play_button(ui, play, accent, view, &mut out);
    // The line above the button says what is wrong or what just happened.
    let (text, color) = match view.error {
        Some(error) => (error, DANGER),
        None => (view.note, MUTED),
    };
    if !text.is_empty() {
        let [x, y, tw] = if wide {
            [play[0], play[1] - 17.0, play[2]]
        } else {
            [pad, play[1] + play[3] + 5.0, w - pad * 2.0]
        };
        label(ui, Face::LauncherRegular, 11.0, x, y, tw, rgb(color), text);
    }

    let rows = MENU.len().div_ceil(cols);
    let gap = 8.0;
    let cell_w = (grid[2] - gap * (cols - 1) as f32) / cols as f32;
    let cell_h = ((grid[3] + 18.0 - gap * (rows - 1) as f32) / rows as f32).min(96.0);
    for (i, (hot, name, what)) in MENU.into_iter().enumerate() {
        let r = [
            grid[0] + (i % cols) as f32 * (cell_w + gap),
            grid[1] + (i / cols) as f32 * (cell_h + gap),
            cell_w,
            cell_h,
        ];
        card(ui, r, PANEL);
        // Icon above the name; the description only where the tile has room.
        let described = cell_h >= 74.0;
        let block = if described { 58.0 } else { 42.0 };
        let y = r[1] + ((cell_h - block) / 2.0).max(2.0);
        icon(ui, hot, r[0] + cell_w / 2.0, y + 11.0, 20.0, rgb(accent));
        centered(
            ui,
            Face::LauncherMedium,
            12.0,
            [r[0], y + 24.0, cell_w, 18.0],
            rgb(TEXT),
            name,
        );
        if described {
            centered(
                ui,
                Face::LauncherRegular,
                9.5,
                [r[0], y + 42.0, cell_w, 15.0],
                rgb(MUTED),
                what,
            );
        }
        out.push((r, hot));
    }
    HomeLayout { targets: out }
}

fn resolution_card(ui: &mut Ui, r: [f32; 4], accent: u32, view: &HomeView, out: &mut Vec<Target>) {
    let [x, y, w, h] = r;
    card(ui, r, PANEL);
    label(
        ui,
        Face::LauncherMedium,
        12.5,
        x + 10.0,
        y + 6.0,
        w - 20.0,
        rgb(TEXT),
        "Game resolution",
    );
    let percent = view.resolution.clamp(RES_MIN, RES_MAX);
    let side = 38.0;
    let row_y = y + 28.0;
    let row_h = (h - 28.0 - 40.0).clamp(30.0, 44.0);
    let less = [x + 10.0, row_y, side, row_h];
    let more = [x + w - 10.0 - side, row_y, side, row_h];
    for (rect, hot, sign) in [(less, Hot::ResDown, "−"), (more, Hot::ResUp, "+")] {
        ui.rounded(rect[0], rect[1], rect[2], rect[3], 8.0, rgb(RAISED));
        centered(ui, Face::LauncherMedium, 20.0, rect, rgb(TEXT), sign);
        out.push((rect, hot));
    }
    let [pw, ph] = view.screen.map(|v| (v * percent + 50) / 100);
    let value = format!("{percent}%  ({pw}×{ph})");
    let middle = [less[0] + side + 6.0, row_y, w - 2.0 * side - 32.0, row_h];
    centered(ui, Face::LauncherMedium, 13.0, middle, rgb(TEXT), &value);
    let presets = [50, 75, 100];
    let gap = 6.0;
    let pw = (w - 20.0 - gap * 2.0) / 3.0;
    let chip_y = row_y + row_h + 6.0;
    let chip_h = (y + h - 6.0 - chip_y).min(30.0);
    for (i, preset) in presets.into_iter().enumerate() {
        let rect = [x + 10.0 + i as f32 * (pw + gap), chip_y, pw, chip_h];
        let on = percent == preset;
        ui.rounded(
            rect[0],
            rect[1],
            rect[2],
            rect[3],
            8.0,
            rgb(if on { accent } else { RAISED }),
        );
        let color = if on { on_accent(accent) } else { rgb(MUTED) };
        centered(
            ui,
            Face::LauncherMedium,
            11.5,
            rect,
            color,
            &format!("{preset}%"),
        );
        out.push((rect, Hot::ResSet(preset)));
    }
}

fn play_button(ui: &mut Ui, r: [f32; 4], accent: u32, view: &HomeView, out: &mut Vec<Target>) {
    let [x, y, w, h] = r;
    let (text, size) = match view.play {
        PlayState::Ready => ("PLAY".to_owned(), 24.0),
        PlayState::Download => ("DOWNLOAD GAME".to_owned(), 18.0),
        PlayState::Retry => ("TRY AGAIN".to_owned(), 18.0),
        PlayState::Installing(part) => (
            format!("Installing  {:.0}%", part.clamp(0.0, 1.0) * 100.0),
            15.0,
        ),
    };
    if let PlayState::Installing(part) = view.play {
        card(ui, r, PANEL);
        let filled = (w - 8.0) * part.clamp(0.0, 1.0);
        if filled >= 1.0 {
            ui.rounded(x + 4.0, y + h - 12.0, filled, 8.0, 4.0, rgb(accent));
        }
        centered(
            ui,
            Face::LauncherMedium,
            size,
            [x, y, w, h - 10.0],
            rgb(TEXT),
            &text,
        );
        return;
    }
    ui.rounded(x, y, w, h, 12.0, rgb(accent));
    centered(ui, Face::Display, size, r, on_accent(accent), &text);
    out.push((r, Hot::Play));
}

// ----------------------------------------------------------------- first run

/// The kinds of account offered on first entry, in the order they are drawn.
pub const ACCOUNT_CHOICES: [(&str, &str); 3] = [
    ("Microsoft", "The account you bought Minecraft with."),
    ("Ely.by", "Free account from ely.by, with skins."),
    ("Offline", "Just a player name. No password."),
];

/// First entry: ask which account to start with. Returns one rectangle per
/// entry of [`ACCOUNT_CHOICES`].
pub fn account_choice(ui: &mut Ui, w: f32, h: f32, accent: u32) -> [[f32; 4]; 3] {
    background(ui, w, h);
    let pad = 12.0;
    let wide = w > h;
    let inner = w - pad * 2.0;
    let head = if wide { h * 0.08 } else { h * 0.10 };
    centered(
        ui,
        Face::Display,
        21.0,
        [pad, head, inner, 32.0],
        rgb(TEXT),
        TITLE,
    );
    centered(
        ui,
        Face::LauncherRegular,
        13.0,
        [pad, head + 36.0, inner, 20.0],
        rgb(MUTED),
        "Which account do you want to use?",
    );
    let top = head + 68.0;
    let gap = 10.0;
    let rects: [[f32; 4]; 3] = std::array::from_fn(|i| {
        let i = i as f32;
        if wide {
            let cw = ((inner - gap * 2.0) / 3.0).min(240.0);
            let x = (w - (cw * 3.0 + gap * 2.0)) / 2.0;
            let ch = (h - top - 52.0).min(150.0);
            [x + i * (cw + gap), top, cw, ch]
        } else {
            let cw = inner.min(360.0);
            let ch = ((h - top - 60.0 - gap * 2.0) / 3.0).min(112.0);
            [(w - cw) / 2.0, top + i * (ch + gap), cw, ch]
        }
    });
    for (r, (name, what)) in rects.into_iter().zip(ACCOUNT_CHOICES) {
        card(ui, r, PANEL);
        let [x, y, cw, ch] = r;
        ui.rounded(x + 10.0, y + 10.0, 30.0, 30.0, 8.0, rgb(accent));
        icon(
            ui,
            Hot::Account,
            x + 25.0,
            y + 25.0,
            18.0,
            on_accent(accent),
        );
        label(
            ui,
            Face::LauncherMedium,
            16.0,
            x + 50.0,
            y + 13.0,
            cw - 60.0,
            rgb(TEXT),
            name,
        );
        // The description wraps onto as many lines as the card holds.
        let mut line = String::new();
        let mut at = y + 50.0;
        for word in what.split_whitespace() {
            let next = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && ui.measure(Face::LauncherRegular, 11.5, &next) > cw - 20.0 {
                label(
                    ui,
                    Face::LauncherRegular,
                    11.5,
                    x + 10.0,
                    at,
                    cw - 20.0,
                    rgb(MUTED),
                    &line,
                );
                at += 17.0;
                line = word.to_owned();
            } else {
                line = next;
            }
        }
        if at + 16.0 <= y + ch {
            label(
                ui,
                Face::LauncherRegular,
                11.5,
                x + 10.0,
                at,
                cw - 20.0,
                rgb(MUTED),
                &line,
            );
        }
    }
    let note = "Not the official Java Edition. You can change the account later.";
    centered(
        ui,
        Face::LauncherRegular,
        10.5,
        [pad, h - 28.0, inner, 18.0],
        rgb(MUTED),
        note,
    );
    rects
}

// ------------------------------------------------------------ launch screen

/// The launch screen stays at least this long.
pub const LAUNCH_MIN_SECS: f32 = 0.0;
/// Seconds the progress bar takes to fill when the engine is ready.
const LAUNCH_BAR_SECS: f32 = 3.0;

pub fn launch_progress(elapsed: f32, engine_ready: bool) -> f32 {
    let t = (elapsed / LAUNCH_BAR_SECS).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t) * (1.0 - t);
    if engine_ready { eased } else { eased.min(0.85) }
}

/// The screen after Play: the name and a progress bar that follows the engine.
/// It stays up until the game takes over.
pub fn launch_overlay(ui: &mut Ui, w: f32, h: f32, progress: f32, accent: u32) {
    background(ui, w, h);
    let progress = progress.clamp(0.0, 1.0);
    let bw = (w - 64.0).clamp(160.0, 420.0);
    let x = (w - bw) / 2.0;
    let y = h / 2.0;
    centered(
        ui,
        Face::Display,
        22.0,
        [0.0, y - 52.0, w, 34.0],
        rgb(TEXT),
        TITLE,
    );
    ui.rounded(x, y, bw, 10.0, 5.0, rgb(RAISED));
    if progress > 0.02 {
        ui.rounded(x, y, bw * progress, 10.0, 5.0, rgb(accent));
    }
    let status = format!("Starting the game…  {:.0}%", progress * 100.0);
    centered(
        ui,
        Face::LauncherRegular,
        12.0,
        [x, y + 20.0, bw, 18.0],
        rgb(MUTED),
        &status,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::{HudAtlas, HudBatch};

    fn view(play: PlayState) -> HomeView<'static> {
        HomeView {
            player: "Steve",
            account_kind: "Offline",
            profile: 0,
            played: "0 h",
            play,
            error: None,
            note: "",
            resolution: 100,
            screen: [2400, 1080],
        }
    }

    fn atlas() -> HudAtlas {
        HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap()
    }

    /// Landscape phones, a tablet, a small screen and portrait.
    const SIZES: [[u32; 2]; 5] = [
        [2400, 1080],
        [1600, 720],
        [2560, 1600],
        [1280, 720],
        [1080, 2400],
    ];

    fn check(targets: &[([f32; 4], Hot)], w: f32, h: f32, size: [u32; 2]) {
        for (i, (a, ah)) in targets.iter().enumerate() {
            assert!(
                a[0] >= 0.0 && a[1] >= 0.0 && a[0] + a[2] <= w + 0.5 && a[1] + a[3] <= h + 0.5,
                "{size:?} {ah:?} off screen: {a:?} in {w}x{h}"
            );
            assert!(
                a[2] > 20.0 && a[3] > 20.0,
                "{size:?} {ah:?} too small: {a:?}"
            );
            for (b, bh) in &targets[i + 1..] {
                let overlap = a[0] < b[0] + b[2] - 0.5
                    && b[0] < a[0] + a[2] - 0.5
                    && a[1] < b[1] + b[3] - 0.5
                    && b[1] < a[1] + a[3] - 0.5;
                assert!(!overlap, "{size:?} {ah:?} {a:?} overlaps {bh:?} {b:?}");
            }
        }
    }

    #[test]
    fn every_option_is_on_screen_and_none_overlap() {
        let atlas = atlas();
        for size in SIZES {
            let mut batch = HudBatch::new(size);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            let layout = home(&mut ui, w, h, GOLD, &view(PlayState::Ready));
            // The twelve tiles, the account chip, Play and five resolution buttons.
            assert_eq!(layout.targets.len(), MENU.len() + 7, "{size:?}");
            check(&layout.targets, w, h, size);
        }
    }

    #[test]
    fn play_cannot_be_tapped_while_installing() {
        let atlas = atlas();
        let mut batch = HudBatch::new([2400, 1080]);
        let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
        let (w, h) = (ui.w, ui.h);
        let layout = home(&mut ui, w, h, GOLD, &view(PlayState::Installing(0.4)));
        assert!(layout.targets.iter().all(|(_, hot)| *hot != Hot::Play));
    }

    #[test]
    fn account_choices_fit_every_screen() {
        let atlas = atlas();
        for size in SIZES {
            let mut batch = HudBatch::new(size);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            let rects = account_choice(&mut ui, w, h, GOLD);
            let targets = rects.map(|r| (r, Hot::Account));
            check(&targets, w, h, size);
        }
    }

    #[test]
    fn launch_progress_is_monotone_and_waits_for_the_engine() {
        let mut last = 0.0;
        for i in 0..=40 {
            let p = launch_progress(i as f32 * 0.1, true);
            assert!(p >= last && p <= 1.0);
            last = p;
        }
        assert_eq!(launch_progress(LAUNCH_BAR_SECS, true), 1.0);
        assert!(launch_progress(10.0, false) <= 0.85);
    }
}
