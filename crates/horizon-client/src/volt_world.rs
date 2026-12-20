//! VOLT Launcher, Bypass UI Edition: the launcher's world scene, block widgets
//! and home screen. Everything here is drawn from plain rectangles through
//! [`Ui`], so it is original art, needs no game files, and renders on the host
//! for previews and tests as well as on the phone.

use crate::ui_theme::{Face, Ui, color::hex, color::lerp};

/// A destination on the home screen or hotbar. The Android launcher maps each
/// one to an existing launcher action.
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
    IntroSong,
    About,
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
}

pub const GOLD: u32 = 0xf2b632;
const TEXT: u32 = 0xf2f4f3;
const MUTED: u32 = 0xb6bdb9;
const PANEL_EDGE: u32 = 0x070808;

fn rgb(c: u32) -> u32 {
    hex(c, 255)
}

fn fill(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, color: u32) {
    ui.rounded(x, y, w, h, 0.0, color);
}

fn noise(column: i32, seed: u32) -> f32 {
    let mut x = (column as u32).wrapping_mul(0x9e37_79b9) ^ seed;
    x ^= x >> 16;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    (x & 0xff) as f32 / 255.0
}

// ---------------------------------------------------------------- the world

/// Sky and weather choices the launcher's settings expose.
#[derive(Clone, Copy)]
pub struct Scene {
    /// Night sky, or a calmer green dusk.
    pub night: bool,
    /// Show the rift gate standing on the hills.
    pub gate: bool,
    /// The player's accent colour (`0xRRGGBB`).
    pub accent: u32,
    /// Darken the world so dense pages stay readable (0..=255).
    pub shade: u8,
}

/// The animated voxel world behind every launcher screen.
pub fn draw_scene(ui: &mut Ui, w: f32, h: f32, t: f32, scene: Scene) {
    let accent = rgb(scene.accent);
    let (top, mid, low) = if scene.night {
        (0x070909, 0x0f1512, 0x1c2b22)
    } else {
        (0x1c242b, 0x38504a, 0x6f9a85)
    };
    const BANDS: usize = 28;
    for i in 0..BANDS {
        let f = i as f32 / (BANDS - 1) as f32;
        let color = if f < 0.55 {
            lerp(rgb(top), rgb(mid), f / 0.55)
        } else {
            lerp(rgb(mid), rgb(low), (f - 0.55) / 0.45)
        };
        let band = h / BANDS as f32;
        fill(ui, 0.0, i as f32 * band, w, band + 1.0, color);
    }

    // Square stars.
    for i in 0..70u32 {
        let x = w * noise(i as i32, 0x51a7);
        let y = h * 0.6 * noise(i as i32, 0x90d1);
        let twinkle = 0.55 + 0.45 * (t * (0.6 + (i % 5) as f32 * 0.3) + i as f32).sin();
        let size = if i % 11 == 0 { 3.0 } else { 1.6 };
        fill(
            ui,
            x,
            y,
            size,
            size,
            hex(0xe6f5ea, (170.0 * twinkle).max(0.0) as u8),
        );
    }

    // Aurora: columns of thin light that sway slowly.
    let step = (w / 40.0).max(10.0);
    let mut x = 0.0;
    let mut i = 0;
    while x < w {
        let wave = (x * 0.012 + t * 0.35).sin() * 0.5 + (x * 0.031 - t * 0.2).sin() * 0.3;
        let y = h * (0.17 + 0.07 * wave);
        let alpha = 16.0 + 14.0 * noise(i, 0xa0a0);
        fill(
            ui,
            x,
            y,
            step,
            h * 0.045,
            (accent & 0x00ff_ffff) | ((alpha as u32) << 24),
        );
        fill(
            ui,
            x,
            y + h * 0.045,
            step,
            h * 0.03,
            hex(0x77d7a7, (alpha * 0.45) as u8),
        );
        x += step;
        i += 1;
    }

    // A square moon with a stepped halo.
    let (mx, my, m) = (w * 0.30, h * 0.12, (h * 0.075).max(24.0));
    for (grow, a) in [(0.55, 10), (0.30, 18), (0.12, 34)] {
        let g = m * grow;
        fill(
            ui,
            mx - g,
            my - g,
            m + 2.0 * g,
            m + 2.0 * g,
            hex(0xcaead2, a),
        );
    }
    fill(ui, mx, my, m, m, rgb(0xecf7ef));
    let p = m / 5.0;
    for (cx, cy) in [(1.0, 1.0), (3.0, 2.0), (2.0, 3.0), (2.0, 1.0)] {
        fill(ui, mx + cx * p, my + cy * p, p, p, rgb(0xc8decd));
    }

    // Floating islands, bobbing.
    for (k, (fx, fy, cols)) in [(0.13, 0.33, 6), (0.83, 0.22, 8), (0.60, 0.13, 4)]
        .into_iter()
        .enumerate()
    {
        let bs = (w / 90.0).max(7.0);
        let x = w * fx;
        let y = h * fy + (t * 0.6 + k as f32 * 2.1).sin() * 4.0;
        for c in 0..cols {
            let edge = c.min(cols - 1 - c);
            let depth = 1 + edge.min(2) + (noise(c, 77 + k as u32) * 2.0) as i32;
            let bx = x + c as f32 * bs;
            fill(ui, bx, y, bs + 0.5, bs * 0.45, rgb(0x689774));
            for d in 0..depth {
                let shade = if (c + d) % 2 == 0 { 0x293c2e } else { 0x223427 };
                fill(
                    ui,
                    bx,
                    y + bs * 0.45 + d as f32 * bs,
                    bs + 0.5,
                    bs + 0.5,
                    rgb(shade),
                );
            }
        }
        // A crystal on each island.
        let cx = x + bs * (cols / 2) as f32;
        fill(ui, cx, y - bs * 1.4, bs * 0.6, bs * 1.4, accent);
        fill(
            ui,
            cx + bs * 0.6,
            y - bs * 0.8,
            bs * 0.4,
            bs * 0.8,
            rgb(0xc9e9d1),
        );
    }

    // Two far ridges of blocks.
    let bs = (w / 44.0).max(10.0);
    for (speed, base, amp, color, seed) in [
        (0.8, 0.62, 5.0, 0x28412e, 0x11u32),
        (1.8, 0.72, 4.0, 0x1c2e20, 0x29u32),
    ] {
        let scroll: f32 = t * speed;
        let first = (scroll / bs).floor() as i32;
        let frac = scroll - first as f32 * bs;
        for i in 0..(w / bs) as i32 + 2 {
            let n = (noise(first + i, seed) + noise(first + i + 1, seed)) * 0.5;
            let y = h * base - (n * amp).round() * bs;
            let x = i as f32 * bs - frac;
            fill(ui, x, y, bs + 0.5, h - y, rgb(color));
            fill(ui, x, y, bs + 0.5, 2.0, hex(0x8dbe99, 70));
        }
    }

    // The rift gate: a dark stone frame around a moving green field.
    if scene.gate {
        let g = (h / 28.0).max(12.0);
        let (cols, rows) = (6, 8);
        let gx = w * 0.64;
        let gy = h * 0.76 - rows as f32 * g;
        for (grow, a) in [(1.6, 14), (0.8, 24)] {
            let e = g * grow;
            fill(
                ui,
                gx - e,
                gy - e,
                cols as f32 * g + 2.0 * e,
                rows as f32 * g + 2.0 * e,
                (accent & 0x00ff_ffff) | (a << 24),
            );
        }
        for r in 0..rows {
            for c in 0..cols {
                let (x, y) = (gx + c as f32 * g, gy + r as f32 * g);
                if r == 0 || r == rows - 1 || c == 0 || c == cols - 1 {
                    fill(ui, x, y, g, g, rgb(0x0c130e));
                    fill(ui, x + 1.5, y + 1.5, g - 3.0, g - 3.0, rgb(0x19271d));
                    fill(
                        ui,
                        x + g * 0.3,
                        y + g * 0.3,
                        g * 0.22,
                        g * 0.22,
                        rgb(0x314937),
                    );
                } else {
                    let wave = ((r as f32 * 0.9 + c as f32 * 1.3 - t * 2.4).sin() + 1.0) * 0.5;
                    fill(ui, x, y, g, g, lerp(rgb(0x346640), accent, wave));
                    fill(
                        ui,
                        x + g * 0.5,
                        y,
                        g * 0.5,
                        g * 0.5,
                        hex(0xdff2e4, (60.0 * wave) as u8),
                    );
                }
            }
        }
    }

    // Foreground: grass-topped blocks and square trees.
    let fs = (w / 30.0).max(18.0);
    for i in 0..(w / fs) as i32 + 1 {
        let n = (noise(i, 0xbeef) + noise(i + 1, 0xbeef)) * 0.5;
        let y = h * 0.86 - (n * 2.4).round() * fs * 0.7;
        let x = i as f32 * fs;
        if i % 7 == 2 {
            fill(
                ui,
                x + fs * 0.36,
                y - fs * 1.4,
                fs * 0.28,
                fs * 1.4,
                rgb(0x212f25),
            );
            fill(
                ui,
                x - fs * 0.4,
                y - fs * 2.2,
                fs * 1.8,
                fs * 0.9,
                rgb(0x395c42),
            );
            fill(ui, x, y - fs * 2.9, fs, fs * 0.8, rgb(0x467351));
        }
        let mut d = 0;
        while y + (d as f32) * fs < h {
            let by = y + d as f32 * fs;
            let shade = if (i + d) % 2 == 0 { 0x162319 } else { 0x131d15 };
            fill(ui, x, by, fs + 0.5, fs + 0.5, rgb(shade));
            for s in 0..3 {
                let sx = noise(i * 31 + d * 7 + s, 0x1234) * (fs - 4.0);
                let sy = noise(i * 17 + d * 11 + s, 0x4321) * (fs - 4.0);
                fill(ui, x + sx, by + sy, 3.0, 3.0, rgb(0x273a2c));
            }
            d += 1;
        }
        fill(ui, x, y, fs + 0.5, fs * 0.22, rgb(0x669d74));
        fill(ui, x, y, fs + 0.5, 2.0, rgb(0x9dcea9));
        for s in 0..3 {
            let sx = s as f32 * fs / 3.0;
            let drip = noise(i * 5 + s, 0x77) * fs * 0.2;
            fill(ui, x + sx, y + fs * 0.22, fs / 3.0, drip, rgb(0x4f7d5b));
        }
    }

    // Rising motes.
    for i in 0..26 {
        let speed = 8.0 + 14.0 * noise(i, 0x600d);
        let x = w * noise(i, 0xf00d) + (t * 0.7 + i as f32).sin() * 8.0;
        let y = h - (t * speed + h * noise(i, 0xcafe)) % h;
        let size = 2.0 + (i % 3) as f32;
        fill(ui, x, y, size, size, hex(0xbde4c7, 120));
    }

    if scene.shade > 0 {
        fill(ui, 0.0, 0.0, w, h, hex(0x070c08, scene.shade));
    }
}

// ------------------------------------------------------------ block widgets

/// A bevelled block: dark outline, lit top and left, shaded bottom.
pub fn block(ui: &mut Ui, r: [f32; 4], face: u32, light: u32, dark: u32) {
    let [x, y, w, h] = r;
    fill(ui, x, y, w, h, rgb(PANEL_EDGE));
    fill(ui, x + 2.0, y + 2.0, w - 4.0, h - 4.0, face);
    fill(ui, x + 2.0, y + 2.0, w - 4.0, 2.0, light);
    fill(ui, x + 2.0, y + 4.0, 2.0, h - 8.0, light);
    fill(ui, x + 2.0, y + h - 5.0, w - 4.0, 3.0, dark);
    fill(ui, x + w - 4.0, y + 4.0, 2.0, h - 9.0, dark);
}

/// Original 8×8 pixel icons, one byte per row.
fn icon_rows(hot: Hot) -> [u8; 8] {
    match hot {
        Hot::Home => [0x18, 0x3c, 0x7e, 0xff, 0x66, 0x66, 0x6e, 0x6e],
        Hot::Play => [0x60, 0x78, 0x7c, 0x7f, 0x7f, 0x7c, 0x78, 0x60],
        Hot::Account | Hot::Wardrobe => [0x3c, 0x3c, 0x3c, 0x18, 0x7e, 0xff, 0xff, 0xc3],
        Hot::Instances => [0x18, 0x66, 0x81, 0xe7, 0x99, 0x99, 0x66, 0x18],
        Hot::Mods => [0x30, 0x30, 0x78, 0xfe, 0xff, 0x7e, 0x78, 0x78],
        Hot::Packs => [0xff, 0x99, 0xff, 0x81, 0xbd, 0x81, 0x81, 0xff],
        Hot::Shaders => [0x18, 0x99, 0x7e, 0x3c, 0x3c, 0x7e, 0x99, 0x18],
        Hot::Controls => [0x00, 0x7e, 0xdb, 0x81, 0xdb, 0xff, 0xc3, 0x00],
        Hot::Mouse => [0x3c, 0x5a, 0x5a, 0x7e, 0x42, 0x42, 0x42, 0x3c],
        Hot::Settings => [0x18, 0xdb, 0x7e, 0x66, 0x66, 0x7e, 0xdb, 0x18],
        Hot::Worlds => [0x3c, 0x6a, 0xf5, 0xf1, 0x8f, 0xcf, 0x66, 0x3c],
        Hot::ImportZip => [0x18, 0x18, 0x18, 0xff, 0x7e, 0x3c, 0x18, 0xff],
        Hot::IntroSong => [0x0e, 0x0a, 0x0a, 0x0a, 0x0a, 0x78, 0xf8, 0x70],
        Hot::About => [0x18, 0x00, 0x38, 0x18, 0x18, 0x18, 0x3c, 0x00],
    }
}

/// Draw `hot`'s icon in a square of `size` dp centred on `(cx, cy)`.
pub fn icon(ui: &mut Ui, hot: Hot, cx: f32, cy: f32, size: f32, color: u32) {
    icon_bits(ui, icon_rows(hot), cx, cy, size, color);
}

/// The lightning bolt of the VOLT mark.
const BOLT: [u8; 8] = [0x1c, 0x38, 0x70, 0xfe, 0x1c, 0x38, 0x60, 0x40];

fn icon_bits(ui: &mut Ui, rows: [u8; 8], cx: f32, cy: f32, size: f32, color: u32) {
    let p = size / 8.0;
    for (row, bits) in rows.into_iter().enumerate() {
        for col in 0..8 {
            if bits & (0x80 >> col) != 0 {
                fill(
                    ui,
                    cx - size / 2.0 + col as f32 * p,
                    cy - size / 2.0 + row as f32 * p,
                    p,
                    p,
                    color,
                );
            }
        }
    }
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

/// VOLT's block lettering for the wordmark and the big button: 5×7 cells,
/// one byte per row. Only the letters those words need.
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'D' => [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e],
        'E' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
        'N' => [0x11, 0x19, 0x19, 0x15, 0x13, 0x13, 0x11],
        'O' => [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'P' => [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10],
        'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0c],
        'T' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'V' => [0x11, 0x11, 0x11, 0x0a, 0x0a, 0x04, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1b, 0x11],
        'Y' => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        'B' => [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e],
        'C' => [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e],
        'F' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10],
        'G' => [0x0e, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0f],
        'H' => [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'I' => [0x0e, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e],
        'M' => [0x11, 0x1b, 0x15, 0x15, 0x11, 0x11, 0x11],
        'S' => [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        _ => [0; 7],
    }
}

/// Width of `text` in block lettering with cells `p` dp wide.
fn block_width(text: &str, p: f32) -> f32 {
    (text.chars().count() as f32 * 6.0 - 1.0) * p
}

fn block_text(ui: &mut Ui, text: &str, x: f32, y: f32, p: f32, color: u32) {
    for (i, ch) in text.chars().enumerate() {
        for (row, bits) in glyph(ch).into_iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) != 0 {
                    let gx = x + (i * 6 + col) as f32 * p;
                    fill(ui, gx, y + row as f32 * p, p, p, color);
                }
            }
        }
    }
}

fn left(ui: &mut Ui, face: Face, size: f32, x: f32, y: f32, width: f32, color: u32, text: &str) {
    let fitted = ui.fit_text(face, size, text, width.max(4.0));
    ui.text(face, size, x, y, color, &fitted);
}

// ------------------------------------------------------------ pixel widgets

/// The deep gold-black every VOLT surface is mixed from.
const INK: u32 = 0x1a1409;

/// `color` (`0xRRGGBB`) at `alpha`.
fn tint(color: u32, alpha: u32) -> u32 {
    (rgb(color) & 0x00ff_ffff) | (alpha.min(255) << 24)
}

/// Fill a rectangle with its four corners cut by `p` dp: pixel-art rounding.
fn notched(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, p: f32, color: u32) {
    if w <= 2.0 * p || h <= 2.0 * p {
        fill(ui, x, y, w, h, color);
        return;
    }
    fill(ui, x + p, y, w - 2.0 * p, h, color);
    fill(ui, x, y + p, p, h - 2.0 * p, color);
    fill(ui, x + w - p, y + p, p, h - 2.0 * p, color);
}

/// VOLT's reusable pixel surface: a glow, a stepped pixel border, a dark
/// translucent violet face with a lit top and shaded bottom edge, and a
/// sparse pixel texture. `lit` (0..=1) raises the face towards the accent;
/// `glow` (0..=1) is the halo. Every button, card and bar uses it, so the
/// look needs no image assets.
pub fn pixel_surface(ui: &mut Ui, r: [f32; 4], accent: u32, lit: f32, glow: f32) {
    let [x, y, w, h] = r;
    let p = 3.0;
    if glow > 0.0 {
        for k in (1..=3).rev() {
            let g = k as f32 * 2.0;
            let alpha = (glow * 52.0 / k as f32) as u32;
            notched(
                ui,
                x - g,
                y - g,
                w + 2.0 * g,
                h + 2.0 * g,
                p + g,
                tint(accent, alpha),
            );
        }
    }
    let edge = lerp(rgb(accent), rgb(0xffffff), 0.18 + 0.30 * lit);
    let face = lerp(rgb(INK), rgb(accent), 0.12 + 0.45 * lit);
    let alpha = 205 + (40.0 * lit) as u32;
    notched(
        ui,
        x + 2.0,
        y + 2.0,
        w - 4.0,
        h - 4.0,
        p,
        (face & 0x00ff_ffff) | (alpha << 24),
    );
    // Stepped border.
    fill(ui, x + p, y, w - 2.0 * p, 2.0, edge);
    fill(ui, x + p, y + h - 2.0, w - 2.0 * p, 2.0, edge);
    fill(ui, x, y + p, 2.0, h - 2.0 * p, edge);
    fill(ui, x + w - 2.0, y + p, 2.0, h - 2.0 * p, edge);
    for (cx, cy) in [
        (x + 1.0, y + 1.0),
        (x + w - 3.0, y + 1.0),
        (x + 1.0, y + h - 3.0),
        (x + w - 3.0, y + h - 3.0),
    ] {
        fill(ui, cx, cy, 2.0, 2.0, edge);
    }
    // Lit top, shaded bottom.
    let light = lerp(rgb(accent), rgb(0xffffff), 0.55);
    fill(
        ui,
        x + p + 2.0,
        y + 2.0,
        w - 2.0 * p - 4.0,
        2.0,
        (light & 0x00ff_ffff) | ((70 + (70.0 * lit) as u32) << 24),
    );
    fill(
        ui,
        x + p + 2.0,
        y + h - 4.0,
        w - 2.0 * p - 4.0,
        2.0,
        hex(0x000000, 96),
    );
    // Pixel texture, different on every surface.
    let seed = 0x9a1 ^ (x as u32).wrapping_mul(31) ^ (y as u32).wrapping_mul(17);
    let dots = ((w * h / 700.0) as i32).clamp(4, 24);
    for i in 0..dots {
        let gx = x + 6.0 + noise(i, seed) * (w - 14.0);
        let gy = y + 6.0 + noise(i, seed ^ 0x3b7) * (h - 14.0);
        fill(
            ui,
            (gx / 2.0).floor() * 2.0,
            (gy / 2.0).floor() * 2.0,
            2.0,
            2.0,
            (light & 0x00ff_ffff) | (26 << 24),
        );
    }
}

/// One menu button: the pixel surface, a pixel icon and a short label.
pub fn pixel_button(ui: &mut Ui, r: [f32; 4], hot: Hot, label: &str, accent: u32) {
    pixel_surface(ui, r, accent, 0.0, 0.0);
    let [x, y, w, h] = r;
    let size = 13.0;
    let with_icon = w >= 104.0;
    let icon_w = if with_icon { 24.0 } else { 0.0 };
    let fitted = ui.fit_text(
        Face::LauncherMedium,
        size,
        label,
        (w - 20.0 - icon_w).max(8.0),
    );
    let text_w = ui.measure(Face::LauncherMedium, size, &fitted);
    let start = x + (w - icon_w - text_w) / 2.0;
    if with_icon {
        icon(
            ui,
            hot,
            start + 8.0,
            y + h / 2.0,
            16.0,
            lerp(rgb(accent), rgb(0xffffff), 0.65),
        );
    }
    let line = (size * 1.45).round();
    ui.text(
        Face::LauncherMedium,
        size,
        start + icon_w,
        y + (h - line) / 2.0,
        rgb(TEXT),
        &fitted,
    );
}

// ------------------------------------------------------------------ hotbar

/// The hotbar: the launcher's secondary navigation under every page.
pub const HOTBAR: [(Hot, &str); 8] = [
    (Hot::Home, "Menu"),
    (Hot::Mods, "Mods"),
    (Hot::Packs, "Packs"),
    (Hot::Shaders, "Shaders"),
    (Hot::Controls, "Controls"),
    (Hot::Mouse, "Mouse"),
    (Hot::Account, "Accounts"),
    (Hot::Settings, "Settings"),
];

/// Height of the hotbar in dp.
pub const HOTBAR_H: f32 = 60.0;

/// Draw the hotbar centred in `width` with its top at `y`.
pub fn hotbar(ui: &mut Ui, width: f32, y: f32, selected: Hot, accent: u32, out: &mut Vec<Target>) {
    let slot = ((width - 20.0) / HOTBAR.len() as f32).min(78.0);
    let total = slot * HOTBAR.len() as f32 + 8.0;
    let x = (width - total) / 2.0;
    pixel_surface(ui, [x, y, total, HOTBAR_H], accent, 0.0, 0.0);
    for (i, (hot, label)) in HOTBAR.into_iter().enumerate() {
        let r = [x + 4.0 + i as f32 * slot, y + 4.0, slot, HOTBAR_H - 8.0];
        let on = hot == selected;
        if on {
            pixel_surface(ui, [r[0] + 1.0, r[1], r[2] - 2.0, r[3]], accent, 1.0, 0.0);
        }
        let labelled = slot >= 54.0;
        let color = if on { rgb(TEXT) } else { rgb(MUTED) };
        let cy = r[1] + if labelled { 19.0 } else { r[3] / 2.0 };
        icon(
            ui,
            hot,
            r[0] + slot / 2.0,
            cy,
            20.0_f32.min(slot - 14.0),
            color,
        );
        if labelled {
            centered(
                ui,
                Face::LauncherMedium,
                10.5,
                [r[0], r[1] + 33.0, slot, 15.0],
                color,
                label,
            );
        }
        out.push((r, hot));
    }
}

// -------------------------------------------------------------------- home

fn brand(ui: &mut Ui, x: f32, y: f32, accent: u32) {
    pixel_surface(ui, [x, y, 46.0, 46.0], accent, 0.85, 0.5);
    icon_bits(ui, BOLT, x + 23.0, y + 23.0, 26.0, rgb(0xffffff));
    // The launcher's name on two lines in the block font, with the shadow
    // the menu's other titles have.
    for (i, word) in ["BLOCK", "LAUNCHER"].into_iter().enumerate() {
        let size = if i == 0 { 2.6 } else { 1.9 };
        let dy = if i == 0 { 2.0 } else { 26.0 };
        block_text(ui, word, x + 60.0, y + dy + 2.0, size, tint(INK, 255));
        block_text(ui, word, x + 58.0, y + dy, size, rgb(TEXT));
    }
}

fn player_card(ui: &mut Ui, r: [f32; 4], view: &HomeView, accent: u32, out: &mut Vec<Target>) {
    pixel_surface(ui, r, accent, 0.0, 0.0);
    let head = [r[0] + 7.0, r[1] + 7.0, r[3] - 14.0, r[3] - 14.0];
    pixel_surface(ui, head, accent, 0.8, 0.0);
    let initial = view
        .player
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_owned());
    centered(ui, Face::Display, 18.0, head, rgb(0xffffff), &initial);
    let x = head[0] + head[2] + 10.0;
    let width = r[0] + r[2] - x - 8.0;
    left(
        ui,
        Face::LauncherMedium,
        15.0,
        x,
        r[1] + 6.0,
        width,
        rgb(TEXT),
        view.player,
    );
    let kind = format!("{} account", view.account_kind);
    left(
        ui,
        Face::LauncherRegular,
        11.0,
        x,
        r[1] + 29.0,
        width,
        lerp(rgb(accent), rgb(0xffffff), 0.6),
        &kind,
    );
    out.push((r, Hot::Account));
}

/// The big button: VOLT's block lettering on a glowing pixel surface, or the
/// install progress while the game files download.
fn play_button(ui: &mut Ui, r: [f32; 4], view: &HomeView, accent: u32, t: f32) {
    let [x, y, w, h] = r;
    if let PlayState::Installing(fraction) = view.play {
        let fraction = fraction.clamp(0.0, 1.0);
        pixel_surface(ui, r, accent, 0.3, 0.3);
        let text = format!("INSTALLING  {:.0}%", fraction * 100.0);
        centered(
            ui,
            Face::Display,
            17.0,
            [x, y + 6.0, w, 28.0],
            rgb(TEXT),
            &text,
        );
        // Progress as a row of pixel cells.
        let cells = 20;
        let cell = (w - 28.0) / cells as f32;
        for i in 0..cells {
            let done = (i as f32) < fraction * cells as f32;
            fill(
                ui,
                x + 14.0 + i as f32 * cell,
                y + h - 20.0,
                cell - 2.0,
                9.0,
                if done { rgb(accent) } else { tint(INK, 255) },
            );
        }
        return;
    }
    let pulse = (t * 2.0).sin() * 0.5 + 0.5;
    pixel_surface(ui, r, accent, 0.75, 0.55 + 0.45 * pulse);
    let label = match view.play {
        PlayState::Ready => "PLAY",
        PlayState::Download => "DOWNLOAD",
        PlayState::Retry => "RETRY",
        PlayState::Installing(_) => unreachable!("drawn above"),
    };
    let p = if w >= 260.0 { 4.0 } else { 3.0 };
    let tw = block_width(label, p);
    let start = x + (w - tw - 36.0) / 2.0;
    let text_y = y + (h - 7.0 * p) / 2.0;
    icon(
        ui,
        Hot::Play,
        start + 12.0,
        y + h / 2.0,
        24.0,
        rgb(0xffffff),
    );
    block_text(ui, label, start + 38.0, text_y + 2.0, p, tint(INK, 255));
    block_text(ui, label, start + 36.0, text_y, p, rgb(0xffffff));
}

/// The main menu, in the order the launcher shows it under Play.
pub const MENU: [(Hot, &str); 12] = [
    (Hot::Worlds, "Worlds"),
    (Hot::Instances, "Create Profile"),
    (Hot::Mods, "Mods"),
    (Hot::Wardrobe, "Skins"),
    (Hot::Shaders, "Shaders"),
    (Hot::Packs, "Resource Packs"),
    (Hot::Controls, "Controls"),
    (Hot::Mouse, "Virtual Mouse"),
    (Hot::Account, "Accounts"),
    (Hot::Settings, "Settings"),
    (Hot::ImportZip, "Import ZIP"),
    (Hot::IntroSong, "Intro Link"),
];

/// Darken the part of the picture the menu sits on so text stays readable,
/// leaving the rest of the wallpaper untouched.
fn scrim(ui: &mut Ui, w: f32, h: f32, portrait: bool) {
    const BANDS: usize = 12;
    for i in 0..BANDS {
        let f = i as f32 / BANDS as f32;
        let alpha = (150.0 * (1.0 - f) * (1.0 - f)) as u32;
        if portrait {
            let band = h * 0.7 / BANDS as f32;
            fill(
                ui,
                0.0,
                h - (i as f32 + 1.0) * band,
                w,
                band + 1.0,
                tint(INK, alpha),
            );
        } else {
            let band = w * 0.5 / BANDS as f32;
            fill(ui, i as f32 * band, 0.0, band + 1.0, h, tint(INK, alpha));
        }
    }
    for i in 0..6 {
        let f = i as f32 / 6.0;
        fill(
            ui,
            0.0,
            i as f32 * 12.0,
            w,
            13.0,
            tint(INK, (110.0 * (1.0 - f)) as u32),
        );
    }
}

/// The player's name on a small pixel plate, centred over the 3D model.
fn name_plate(ui: &mut Ui, r: [f32; 4], name: &str, accent: u32) {
    let text = ui.fit_text(Face::LauncherMedium, 14.0, name, r[2] - 16.0);
    let tw = (text.chars().count() as f32 * 8.0 + 20.0).clamp(60.0, r[2]);
    let plate = [r[0] + (r[2] - tw) / 2.0, r[1], tw, r[3]];
    pixel_surface(ui, plate, accent, 0.0, 0.15);
    centered(ui, Face::LauncherMedium, 14.0, plate, rgb(0xffffff), &text);
}

/// Where the home screen put its controls.
pub struct HomeLayout {
    /// Where the 3D player model is drawn: beside the menu, or above it on a narrow screen.
    pub avatar: Option<[f32; 4]>,
    pub targets: Vec<Target>,
}

/// Draw the main menu over the wallpaper (or the voxel world when there is
/// none): the brand and account chip on top, then Play and the twelve menu
/// buttons in one column of the screen.
pub fn home(ui: &mut Ui, w: f32, h: f32, t: f32, accent: u32, view: &HomeView) -> HomeLayout {
    let mut out = Vec::new();
    let m = 12.0;
    let g = 6.0;
    let portrait = w < 620.0;

    scrim(ui, w, h, portrait);
    brand(ui, m, m, accent);
    let card_w = if portrait {
        (w - 190.0 - 2.0 * m).clamp(150.0, 230.0)
    } else {
        238.0
    };
    player_card(
        ui,
        [w - m - card_w, m, card_w, 52.0],
        view,
        accent,
        &mut out,
    );

    if !portrait {
        return home_wide(ui, w, h, t, accent, view, out);
    }
    let mw = if portrait {
        w - 2.0 * m
    } else {
        (w * 0.40).clamp(280.0, 400.0)
    };
    let top = m + 62.0;
    let bottom = h - m;
    let note_h = 16.0;
    let avail = bottom - top - note_h;
    let rows = (MENU.len() / 2) as f32;
    let ph = (avail * 0.17).clamp(40.0, 64.0);
    let rh = ((avail - ph - rows * g) / rows).clamp(24.0, 46.0);
    let block_h = ph + rows * g + rows * rh;
    let y0 = if portrait {
        bottom - note_h - block_h
    } else {
        top
    };

    let play = [m, y0, mw, ph];
    play_button(ui, play, view, accent, t);
    let cw = (mw - g) / 2.0;
    for (i, (hot, label)) in MENU.into_iter().enumerate() {
        let r = [
            m + (i % 2) as f32 * (cw + g),
            y0 + ph + g + (i / 2) as f32 * (rh + g),
            cw,
            rh,
        ];
        pixel_button(ui, r, hot, label, accent);
        out.push((r, hot));
    }
    if !matches!(view.play, PlayState::Installing(_)) {
        // First, so it wins any overlap.
        out.insert(0, (play, Hot::Play));
    }
    let note = format!("Native build 26.3  \u{2022}  {} played", view.played);
    centered(
        ui,
        Face::LauncherRegular,
        11.0,
        [m, y0 + block_h + 1.0, mw, note_h],
        rgb(MUTED),
        &note,
    );

    if let Some(error) = view.error
        && !matches!(view.play, PlayState::Installing(_))
    {
        let (ex, ey, ew) = if portrait {
            (m, y0 - 52.0, w - 2.0 * m)
        } else {
            // Under the menu, clear of the player model on the right.
            (m, (y0 + block_h + note_h + 6.0).min(bottom - 42.0), mw)
        };
        let r = [ex, ey, ew, 42.0];
        pixel_surface(ui, r, 0xd05050, 0.0, 0.0);
        centered(ui, Face::LauncherRegular, 12.0, r, rgb(0xffb4b4), error);
    }

    // The player model takes the free space beside (or above) the menu, with
    // the player's name on a plate above it.
    let tag_h = 26.0;
    let avatar = if portrait {
        let free = y0 - 8.0 - top - tag_h - if view.error.is_some() { 52.0 } else { 0.0 };
        let ah = free.min(460.0);
        let aw = (ah * 0.55).min(w - 2.0 * m);
        (ah >= 120.0).then_some([(w - aw) / 2.0, top + tag_h, aw, ah])
    } else {
        let aw = (w * 0.22).clamp(150.0, 280.0);
        let room = h - top - m - tag_h;
        let ah = room.min(aw * 2.0);
        Some([w - m - aw - 10.0, top + tag_h + (room - ah) / 2.0, aw, ah])
    };
    if let Some([ax, ay, aw, _]) = avatar {
        name_plate(
            ui,
            [ax, ay - tag_h + 2.0, aw, tag_h - 6.0],
            view.player,
            accent,
        );
    }

    HomeLayout {
        avatar,
        targets: out,
    }
}

/// The left and right button columns of the wide (landscape) main menu.
const MENU_LEFT: [(Hot, &str); 6] = [
    (Hot::Worlds, "Worlds"),
    (Hot::Mods, "Mods"),
    (Hot::Shaders, "Shaders"),
    (Hot::Controls, "Controls"),
    (Hot::Account, "Accounts"),
    (Hot::ImportZip, "Import ZIP"),
];
const MENU_RIGHT: [(Hot, &str); 6] = [
    (Hot::Settings, "Settings"),
    (Hot::Packs, "Resource Packs"),
    (Hot::Mouse, "Virtual Mouse"),
    (Hot::IntroSong, "Intro Link"),
    (Hot::Wardrobe, "Skins"),
    (Hot::Instances, "Create Profile"),
];

/// The landscape main menu: brand top-left, player chip top-right, a column of
/// buttons on each side and the big Play / Download button in the middle.
fn home_wide(
    ui: &mut Ui,
    w: f32,
    h: f32,
    t: f32,
    accent: u32,
    view: &HomeView,
    mut out: Vec<Target>,
) -> HomeLayout {
    let m = 12.0;
    let g = 6.0;
    let col_w = (w * 0.20).clamp(130.0, 210.0);
    let rows = MENU_LEFT.len() as f32;
    let rh = ((h * 0.52 - (rows - 1.0) * g) / rows).clamp(26.0, 46.0);
    let col_h = rows * rh + (rows - 1.0) * g;
    let y0 = h - m - 16.0 - col_h;
    for (side, list) in [(0, MENU_LEFT), (1, MENU_RIGHT)] {
        let x = if side == 0 { m } else { w - m - col_w };
        for (i, (hot, label)) in list.into_iter().enumerate() {
            let r = [x, y0 + i as f32 * (rh + g), col_w, rh];
            pixel_button(ui, r, hot, label, accent);
            out.push((r, hot));
        }
    }
    let pw = (w * 0.32).clamp(200.0, 340.0);
    let ph = (h * 0.15).clamp(40.0, 64.0);
    let play = [(w - pw) / 2.0, h * 0.70, pw, ph];
    play_button(ui, play, view, accent, t);
    if !matches!(view.play, PlayState::Installing(_)) {
        out.insert(0, (play, Hot::Play));
    }
    let note = format!("Native build 26.3  \u{2022}  {} played", view.played);
    centered(
        ui,
        Face::LauncherRegular,
        11.0,
        [play[0], play[1] + ph + 4.0, pw, 16.0],
        rgb(MUTED),
        &note,
    );
    if let Some(error) = view.error
        && !matches!(view.play, PlayState::Installing(_))
    {
        let r = [play[0], play[1] - 48.0, pw, 42.0];
        pixel_surface(ui, r, 0xd05050, 0.0, 0.0);
        centered(ui, Face::LauncherRegular, 12.0, r, rgb(0xffb4b4), error);
    }
    // The 3D player stands above the Play button, name plate over its head.
    let tag_h = 26.0;
    let top = m + 62.0;
    let free = play[1] - 8.0 - top - tag_h - if view.error.is_some() { 52.0 } else { 0.0 };
    let ah = free.min(w * 0.30);
    let aw = (ah * 0.5).min(pw);
    let avatar = (ah >= 110.0).then_some([(w - aw) / 2.0, play[1] - 8.0 - ah, aw, ah]);
    if let Some([ax, ay, aw, _]) = avatar {
        name_plate(
            ui,
            [ax, ay - tag_h + 2.0, aw, tag_h - 6.0],
            view.player,
            accent,
        );
    }
    HomeLayout {
        avatar,
        targets: out,
    }
}

/// The main menu drawn over the 16:9 menu picture. `art` is where the picture sits on the
/// screen; the picture already holds the logo, the button plates and their labels, so only the
/// tap areas, the live player chip and the Play / Download button are drawn here.
pub fn home_art(ui: &mut Ui, art: [f32; 4], view: &HomeView, t: f32) -> HomeLayout {
    const PURPLE: u32 = 0x8b3dff;
    let at = |x: f32, y: f32, w: f32, h: f32| {
        [
            art[0] + x / 1672.0 * art[2],
            art[1] + y / 941.0 * art[3],
            w / 1672.0 * art[2],
            h / 941.0 * art[3],
        ]
    };
    let mut out: Vec<Target> = Vec::new();
    let left = [
        (432.0, Hot::Worlds),
        (516.0, Hot::Mods),
        (596.0, Hot::Shaders),
        (672.0, Hot::Controls),
        (749.0, Hot::Account),
        (825.0, Hot::ImportZip),
    ];
    for (y, hot) in left {
        out.push((at(30.0, y, 305.0, 68.0), hot));
    }
    let right = [
        (432.0, Hot::Settings),
        (516.0, Hot::Packs),
        (598.0, Hot::Mouse),
        (678.0, Hot::IntroSong),
        (758.0, Hot::About),
    ];
    for (y, hot) in right {
        out.push((at(1340.0, y, 302.0, 70.0), hot));
    }
    // Player chip: covers the picture's sample "Player / Online".
    player_card(ui, at(1340.0, 55.0, 302.0, 87.0), view, PURPLE, &mut out);
    // The two pages the picture has no plate for.
    pixel_button(
        ui,
        at(1340.0, 152.0, 148.0, 42.0),
        Hot::Wardrobe,
        "Skins",
        PURPLE,
    );
    out.push((at(1340.0, 152.0, 148.0, 42.0), Hot::Wardrobe));
    pixel_button(
        ui,
        at(1494.0, 152.0, 148.0, 42.0),
        Hot::Instances,
        "Profiles",
        PURPLE,
    );
    out.push((at(1494.0, 152.0, 148.0, 42.0), Hot::Instances));
    // Play / Download / progress, over the picture's Play plate.
    let play = at(598.0, 658.0, 487.0, 120.0);
    play_button(ui, play, view, PURPLE, t);
    if !matches!(view.play, PlayState::Installing(_)) {
        out.insert(0, (play, Hot::Play));
    }
    if let Some(error) = view.error
        && !matches!(view.play, PlayState::Installing(_))
    {
        let r = [play[0], play[1] - 46.0, play[2], 40.0];
        pixel_surface(ui, r, 0xd05050, 0.0, 0.0);
        centered(ui, Face::LauncherRegular, 12.0, r, rgb(0xffb4b4), error);
    }
    HomeLayout {
        avatar: None,
        targets: out,
    }
}

// ------------------------------------------------------------ first-run setup

/// The first-run question about a custom background, over a dimmed launcher.
/// Returns the rectangles of "Select Custom Background" and "I'm not
/// interested", in that order.
pub fn background_setup(ui: &mut Ui, w: f32, h: f32, accent: u32) -> [[f32; 4]; 2] {
    fill(ui, 0.0, 0.0, w, h, tint(INK, 215));
    let cw = (w - 32.0).clamp(240.0, 440.0);
    let ch = 214.0;
    let card = [(w - cw) / 2.0, (h - ch) / 2.0, cw, ch];
    pixel_surface(ui, card, accent, 0.1, 0.35);
    let title = ui.fit_text(
        Face::Display,
        18.0,
        "Do you support a custom background?",
        cw - 32.0,
    );
    centered(
        ui,
        Face::Display,
        18.0,
        [card[0], card[1] + 20.0, cw, 28.0],
        rgb(TEXT),
        &title,
    );
    centered(
        ui,
        Face::LauncherRegular,
        12.0,
        [card[0], card[1] + 52.0, cw, 18.0],
        rgb(MUTED),
        "You can change it later in Settings.",
    );
    let bw = cw - 40.0;
    let pick = [card[0] + 20.0, card[1] + 88.0, bw, 46.0];
    let skip = [card[0] + 20.0, card[1] + 146.0, bw, 46.0];
    pixel_surface(ui, pick, accent, 0.8, 0.5);
    centered(
        ui,
        Face::LauncherMedium,
        14.0,
        pick,
        rgb(0xffffff),
        "Select Custom Background",
    );
    pixel_surface(ui, skip, accent, 0.0, 0.0);
    centered(
        ui,
        Face::LauncherMedium,
        14.0,
        skip,
        rgb(TEXT),
        "I'm not interested",
    );
    [pick, skip]
}

/// First entry into the launcher: say plainly what this game is. Returns the
/// OK button.
pub fn edition_notice(ui: &mut Ui, w: f32, h: f32, accent: u32) -> [f32; 4] {
    fill(ui, 0.0, 0.0, w, h, tint(INK, 225));
    let cw = (w - 32.0).clamp(260.0, 460.0);
    let ch = 262.0;
    let card = [(w - cw) / 2.0, (h - ch) / 2.0, cw, ch];
    pixel_surface(ui, card, accent, 0.1, 0.35);
    centered(
        ui,
        Face::Display,
        18.0,
        [card[0], card[1] + 18.0, cw, 28.0],
        rgb(TEXT),
        "Important notice",
    );
    let lines = [
        "This is NOT the real Minecraft Java Edition.",
        "This is Minecraft Block Edition.",
        "Only the names and the screen layout were",
        "changed to feel like Java Edition.",
        "The game itself runs on the Rust engine.",
    ];
    for (i, line) in lines.iter().enumerate() {
        let strong = i < 2;
        let face = if strong {
            Face::LauncherMedium
        } else {
            Face::LauncherRegular
        };
        let size = if strong { 14.0 } else { 12.5 };
        let text = ui.fit_text(face, size, line, cw - 24.0);
        centered(
            ui,
            face,
            size,
            [
                card[0] + 12.0,
                card[1] + 62.0 + i as f32 * 22.0,
                cw - 24.0,
                20.0,
            ],
            rgb(if strong { 0xffffff } else { MUTED }),
            &text,
        );
    }
    let ok = [card[0] + 20.0, card[1] + ch - 66.0, cw - 40.0, 46.0];
    pixel_surface(ui, ok, accent, 0.8, 0.5);
    centered(
        ui,
        Face::LauncherMedium,
        14.0,
        ok,
        rgb(0xffffff),
        "OK, I understand",
    );
    ok
}

// ------------------------------------------------------------ launch screen

/// Length of the BLOCK Launcher intro, in seconds: it matches the 41-second intro track,
/// so the strike (scene 52 s, about 17.8 s in) lands where the music's loud part starts. Never skippable.
/// The same sequence runs when the launcher opens, after Play is pressed (as
/// the launch screen) and when the player comes back from the game.
pub const INTRO_SECS: f32 = 41.0;
/// The film is composed on a 120-second timeline and played faster to fit INTRO_SECS.
pub const SCENE_LENGTH: f32 = 120.0;
/// Kept for the callers that name the "return" case: it is the same full intro.
pub const INTRO_RETURN_SECS: f32 = INTRO_SECS;
/// The launch screen has no minimum time: Play starts the game directly.
pub const LAUNCH_MIN_SECS: f32 = 0.0;
/// How long the launch bar takes to fill when the engine is already ready.
const LAUNCH_BAR_SECS: f32 = 3.0;

/// The BLOCK cube, drawn from our own 14x14 pixel art: `O` outline, `T` lit
/// edge, `L` face, `R` shaded edge, `Y` lightning bolt.
const BLOCK_ART: [&str; 14] = [
    "OOOOOOOOOOOOOO",
    "OTTTTTTTTTTTTO",
    "OTLLLLLYYYLLRO",
    "OTLLLLYYYLLLRO",
    "OTLLLYYYLLLLRO",
    "OTLLYYYYYYLLRO",
    "OTLLLLLYYLLLRO",
    "OTLLLLYYLLLLRO",
    "OTLLLYYLLLLLRO",
    "OTLLLYLLLLLLRO",
    "OTLLLLLLLLLLRO",
    "OTLLLLLLLLLLRO",
    "ORRRRRRRRRRRRO",
    "OOOOOOOOOOOOOO",
];
const INTRO_TITLE: &str = "BLOCK LAUNCHER";
const INTRO_SUB: &str = "MINECRAFT BLOCK EDITION";

/// Set by the Android player while the bundled intro track is playing, so the
/// credit line is shown only when there is a track to credit.
pub static SONG_PLAYING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn span(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Where the intro puts things: cell size of the cube, its top, the title,
/// subtitle and feature rows, and the y below which everything stops.
struct IntroLayout {
    px: f32,
    cube_top: f32,
    title_y: f32,
    title_p: f32,
    sub_y: f32,
    sub_p: f32,
    feature_y: f32,
    below: f32,
}

fn intro_layout(w: f32, h: f32) -> IntroLayout {
    let px = ((h * 0.24).min(w * 0.42) / 14.0).floor().clamp(3.0, 10.0);
    let title_p = ((w - 40.0) / (INTRO_TITLE.chars().count() as f32 * 6.0)).clamp(1.5, 4.0);
    let sub_p = (title_p * 0.5)
        .min((w - 30.0) / (INTRO_SUB.chars().count() as f32 * 6.0))
        .max(1.0);
    let content = 14.0 * px + 20.0 + 7.0 * title_p + 14.0 + 7.0 * sub_p + 18.0 + 7.0 * sub_p;
    let cube_top = (h * 0.38 - content / 2.0).max(10.0);
    let title_y = cube_top + 14.0 * px + 20.0;
    let sub_y = title_y + 7.0 * title_p + 14.0;
    let feature_y = sub_y + 7.0 * sub_p + 18.0;
    IntroLayout {
        px,
        cube_top,
        title_y,
        title_p,
        sub_y,
        sub_p,
        feature_y,
        below: feature_y + 7.0 * sub_p,
    }
}

/// Blend of two `0xRRGGBB` colours, as `0xRRGGBB` again (so it can go straight into `tint`).
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let v = lerp(rgb(a), rgb(b), t.clamp(0.0, 1.0));
    (v & 0xff) << 16 | (v >> 8 & 0xff) << 8 | (v >> 16 & 0xff)
}

/// Time of the music's beats: the track runs at about 118 BPM with its first beat at 0.44 s.
const BEAT_FIRST: f32 = 0.44;
const BEAT_LEN: f32 = 0.508;

/// 1.0 on a beat of the music, decaying quickly until the next one.
fn beat_pulse(t: f32) -> f32 {
    let since = (t - BEAT_FIRST).rem_euclid(BEAT_LEN);
    (-since * 7.0).exp()
}

/// A pixel-art bird: a body and two wings that flap. `size` is the pixel size.
fn bird(ui: &mut Ui, x: f32, y: f32, size: f32, flap: f32, colour: u32) {
    let s = size;
    fill(ui, (x - s).floor(), y.floor(), s * 2.0, s, colour);
    let up = flap > 0.0;
    let wy = if up { y - s * 1.5 } else { y + s * 0.8 };
    fill(ui, (x - s * 3.2).floor(), wy.floor(), s * 2.2, s, colour);
    fill(ui, (x + s * 1.0).floor(), wy.floor(), s * 2.2, s, colour);
    fill(
        ui,
        (x - s * 1.6).floor(),
        (y + if up { -s * 0.7 } else { s * 0.4 }).floor(),
        s,
        s,
        colour,
    );
    fill(
        ui,
        (x + s * 0.6).floor(),
        (y + if up { -s * 0.7 } else { s * 0.4 }).floor(),
        s,
        s,
        colour,
    );
}

/// A filled disc made of horizontal strips (pixel-art friendly).
fn disc(ui: &mut Ui, cx: f32, cy: f32, r: f32, step: f32, colour: u32) {
    if r < 1.0 {
        return;
    }
    let mut dy = -r;
    while dy < r {
        let mid = dy + step / 2.0;
        let half = (r * r - mid * mid).max(0.0).sqrt();
        fill(
            ui,
            (cx - half).floor(),
            (cy + dy).floor(),
            (half * 2.0).ceil(),
            step + 0.5,
            colour,
        );
        dy += step;
    }
}

/// The BLOCK cube from our pixel art; only used if the real app icon cannot be drawn.
fn draw_cube(ui: &mut Ui, cx: f32, cy: f32, s: f32, alpha: u32) {
    let (x0, y0) = (cx - 7.0 * s, cy - 7.0 * s);
    for (row, line) in BLOCK_ART.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            let base = match ch {
                b'O' => 0x120a24,
                b'T' => 0xb48cff,
                b'L' => 0x6a3fd0,
                b'R' => 0x3d2390,
                b'Y' => 0xffd84a,
                _ => continue,
            };
            fill(
                ui,
                x0 + col as f32 * s,
                y0 + row as f32 * s,
                s + 0.5,
                s + 0.5,
                tint(base, alpha),
            );
        }
    }
}

const SCENE_SECS: f32 = SCENE_LENGTH;
/// The film is composed on a 120-second timeline and played this much faster.
const SCENE_SPEED: f32 = SCENE_SECS / INTRO_SECS;
/// Lines shown one after another in act V, 4.4 s of film time each from 84 s.
const INTRO_FEATURES: [&str; 5] = [
    "BUILT IN RUST",
    "NATIVE ARM64 SPEED",
    "VULKAN AND OPENGL ES",
    "MAPS  SKINS  CAPES",
    "MADE FOR EVERY PHONE",
];

/// One frame of the original BLOCK Launcher film at scene time `u` (0..=120 s, played at
/// `SCENE_SPEED` so it lasts INTRO_SECS): night sky, the cube built from flying pixels, a
/// lightning strike that blows the Minecraft world apart, then dawn, the title and the
/// feature lines. Rectangles and text only.
#[allow(dead_code)]
fn film_scene(ui: &mut Ui, w: f32, h: f32, u: f32, accent: u32, fade_out: bool) {
    let lay = intro_layout(w, h);
    let g = if fade_out {
        1.0 - ease_out(span(u, SCENE_SECS - 4.0, SCENE_SECS))
    } else {
        1.0
    };
    let al = |v: f32| ((v * g).clamp(0.0, 255.0)) as u32;
    fill(ui, 0.0, 0.0, w, h, tint(0x000000, al(255.0)));
    let tau = std::f32::consts::TAU;
    let dawn = ease_out(span(u, 58.0, 92.0));
    let sky_in = span(u, 0.0, 3.0);

    // Sky: sixteen bands, night to dawn.
    for i in 0..16 {
        let t = i as f32 / 15.0;
        let night = mix(0x05060f, 0x1a1238, t);
        let day = mix(0x2b2f6b, 0xf29a5a, t);
        fill(
            ui,
            0.0,
            h * i as f32 / 16.0,
            w,
            h / 16.0 + 1.0,
            tint(mix(night, day, dawn), al(255.0 * sky_in)),
        );
    }

    // Stars: three layers drifting at different speeds, twinkling.
    let stars_in = span(u, 1.0, 5.0) * (1.0 - dawn * 0.92);
    for i in 0..110 {
        let layer = i % 3;
        let x = (w * noise(i, 0x51) + u * (0.6 + layer as f32 * 0.5)).rem_euclid(w);
        let y = h * 0.72 * noise(i, 0x52);
        let twinkle = 0.5 + 0.5 * (u * (1.0 + noise(i, 0x53) * 2.5) + noise(i, 0x54) * tau).sin();
        let size = if layer == 2 { 3.0 } else { 2.0 };
        fill(
            ui,
            x.floor(),
            y.floor(),
            size,
            size,
            tint(0xffffff, al(230.0 * twinkle * stars_in)),
        );
    }

    // Aurora: two slow ribbons of light over the night sky.
    let aurora = span(u, 4.0, 16.0) * (1.0 - span(u, 58.0, 80.0));
    if aurora > 0.0 {
        let cw = w / 40.0;
        for k in 0..2 {
            let col = if k == 0 { accent } else { 0x35d6c0 };
            for c in 0..40 {
                let cf = c as f32;
                let yc = h * (0.20 + 0.08 * k as f32)
                    + 18.0 * (u * 0.35 + cf * 0.35 + k as f32 * 2.0).sin();
                let hh = 46.0 + 22.0 * (u * 0.5 + cf * 0.5 + k as f32).sin();
                let a = 24.0 * aurora * (0.5 + 0.5 * (cf * 0.22 + u * 0.4).sin());
                fill(ui, cf * cw, yc - hh / 2.0, cw + 1.0, hh, tint(col, al(a)));
            }
        }
    }

    // Shake after the lightning strike.
    let shake_t = u - 52.0;
    let (dx, dy) = if (0.0..1.6).contains(&shake_t) {
        let amp = 4.0 * (1.0 - shake_t / 1.6).powi(2);
        (amp * (u * 61.0).sin(), amp * (u * 53.0).cos())
    } else {
        (0.0, 0.0)
    };
    let cx = w / 2.0 + dx;
    let bob = if u > 56.0 { 3.0 * (u * 0.9).sin() } else { 0.0 };
    let cube_cy = lay.cube_top + 7.0 * lay.px + dy + bob;

    // The Minecraft world: a blocky meadow with trees. The strike at 52 s cracks it, shakes it
    // and blows it apart; the debris tumbles away and the dawn landscape rises where it stood.
    draw_world(ui, w, h, u, g);

    // The sun comes up behind the hills, with clouds drifting by.
    let sun = ease_out(span(u, 62.0, 96.0));
    if sun > 0.0 {
        let (sx, sy) = (w * 0.74, h * 0.86 - sun * h * 0.56);
        for k in 0..4 {
            let r = 22.0 + k as f32 * 18.0;
            notched(
                ui,
                sx - r,
                sy - r,
                r * 2.0,
                r * 2.0,
                6.0,
                tint(0xffd27a, al((70.0 - k as f32 * 15.0) * sun)),
            );
        }
        fill(
            ui,
            sx - 14.0,
            sy - 14.0,
            28.0,
            28.0,
            tint(0xfff2b0, al(255.0 * sun)),
        );
    }
    let clouds = span(u, 60.0, 75.0) * (1.0 - span(u, 108.0, 116.0));
    if clouds > 0.0 {
        for i in 0..6 {
            let x = (w * noise(i, 0x71) + u * (6.0 + noise(i, 0x72) * 8.0)).rem_euclid(w + 120.0)
                - 60.0;
            let y = h * (0.10 + 0.22 * noise(i, 0x73));
            let c = tint(0xffffff, al(46.0 * clouds * dawn.max(0.25)));
            fill(ui, x, y, 54.0, 10.0, c);
            fill(ui, x + 10.0, y - 8.0, 30.0, 10.0, c);
            fill(ui, x + 22.0, y + 10.0, 30.0, 6.0, c);
        }
    }

    // A pixel landscape rises from below in three layers.
    let rise = 1.0 - ease_out(span(u, 56.0, 72.0));
    if rise < 1.0 {
        let cols = 60;
        let cw = w / cols as f32;
        for layer in 0..3 {
            let (night, day) = [
                (0x141a3c, 0x6d86b8),
                (0x0f1630, 0x3f8f5a),
                (0x0b0f22, 0x2f6f3c),
            ][layer];
            let colour = mix(night, day, dawn);
            for c in 0..cols {
                let cf = c as f32;
                let l = layer as f32;
                let bump =
                    0.5 + 0.25 * (cf * 0.31 + l * 1.7).sin() + 0.25 * (cf * 0.77 + l * 3.1).sin();
                let top = h - h * (0.07 + 0.05 * (2.0 - l)) - h * 0.06 * bump + rise * h * 0.4;
                let top = (top / 6.0).floor() * 6.0;
                fill(
                    ui,
                    cf * cw,
                    top,
                    cw + 1.0,
                    h - top + 1.0,
                    tint(colour, al(255.0)),
                );
            }
        }
    }

    // Act I: a spark gathers light from the whole sky.
    let gather = span(u, 8.0, 16.0);
    if gather > 0.0 {
        let size = 2.0 + 10.0 * gather * gather * (1.0 - span(u, 16.0, 17.0));
        fill(
            ui,
            cx - size / 2.0,
            cube_cy - size / 2.0,
            size,
            size,
            tint(0xffffff, al(255.0 * (1.0 - span(u, 16.0, 17.0)))),
        );
    }
    for i in 0..48 {
        let t = span(u, 8.0 + noise(i, 0x33) * 4.0, 16.5);
        if t <= 0.0 || t >= 1.0 {
            continue;
        }
        let e = t * t;
        let (sx, sy) = (w * noise(i, 0x11), h * 0.7 * noise(i, 0x22));
        let colour = mix(accent, 0xffffff, noise(i, 0x19) * 0.6);
        fill(
            ui,
            (sx + (cx - sx) * e).floor(),
            (sy + (cube_cy - sy) * e).floor(),
            3.0,
            3.0,
            tint(colour, al(210.0 * (t * std::f32::consts::PI).sin())),
        );
    }

    // Glow behind the cube grows with its charge.
    let appear = span(u, 12.0, 34.0);
    let charge = span(u, 34.0, 52.0);
    let pulse = (u * 2.6).sin() * 0.5 + 0.5;
    if appear > 0.0 {
        for k in 0..5 {
            let r = 50.0 + k as f32 * 26.0 + 8.0 * pulse + 30.0 * charge;
            notched(
                ui,
                cx - r * 1.5,
                cube_cy - r * 0.75,
                r * 3.0,
                r * 1.5,
                8.0,
                tint(
                    accent,
                    al((15.0 - k as f32 * 2.6) * (appear + charge * 1.4)),
                ),
            );
        }
    }

    // Act II and onwards: the cube, built from 196 pixels that fly in.
    let strike = u - 52.0;
    let bolt_mix = if strike >= 0.0 {
        (1.0 - span(u, 52.0, 57.0)).max(charge * pulse * 0.7)
    } else {
        charge * pulse * 0.7
    };
    let breathe = 1.0 + 0.015 * (u * 1.7).sin() * span(u, 32.0, 36.0);
    let s = lay.px * breathe;
    let (x0, y0) = (cx - 7.0 * s, cube_cy - 7.0 * s);
    for (row, line) in BLOCK_ART.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            let k = (row * 14 + col) as i32;
            let begin = 15.0 + noise(k, 0x61) * 13.0;
            let t = span(u, begin, begin + 3.0);
            if t <= 0.0 {
                continue;
            }
            let e = ease_out(t);
            let (tx, ty) = (x0 + col as f32 * s, y0 + row as f32 * s);
            let (ox, oy) = (
                cx + (noise(k, 0x62) - 0.5) * w * 1.4,
                cube_cy + (noise(k, 0x63) - 0.5) * h * 1.2,
            );
            let landed = span(u, begin + 3.0, begin + 3.6);
            let base = match ch {
                b'O' => 0x120a24,
                b'T' => 0xb48cff,
                b'L' => 0x6a3fd0,
                b'R' => 0x3d2390,
                b'Y' => mix(0xffd84a, 0xffffff, bolt_mix),
                _ => continue,
            };
            let spark = if t >= 1.0 { 0.8 * (1.0 - landed) } else { 0.0 };
            fill(
                ui,
                ox + (tx - ox) * e,
                oy + (ty - oy) * e,
                s + 0.5,
                s + 0.5,
                tint(mix(base, 0xffffff, spark), al(255.0 * (t * 3.0).min(1.0))),
            );
        }
    }

    // Act III: rings leave the charging cube, flare beams cross it.
    for r in 0..6 {
        let t = span(u, 36.0 + r as f32 * 2.6, 36.0 + r as f32 * 2.6 + 2.8);
        if t > 0.0 && t < 1.0 && u < 52.0 {
            let half = 14.0 * lay.px * (0.5 + t);
            let a = al(70.0 * (1.0 - t));
            let c = tint(accent, a);
            fill(ui, cx - half, cube_cy - half, half * 2.0, 2.0, c);
            fill(ui, cx - half, cube_cy + half, half * 2.0, 2.0, c);
            fill(ui, cx - half, cube_cy - half, 2.0, half * 2.0, c);
            fill(ui, cx + half, cube_cy - half, 2.0, half * 2.0 + 2.0, c);
        }
    }
    let flare = span(u, 44.0, 52.0) * (1.0 - span(u, 55.0, 60.0));
    if flare > 0.0 {
        fill(
            ui,
            cx - w * 0.45 * flare,
            cube_cy - 1.0,
            w * 0.9 * flare,
            2.0,
            tint(0xffffff, al(110.0 * flare)),
        );
        fill(
            ui,
            cx - 1.0,
            cube_cy - h * 0.3 * flare,
            2.0,
            h * 0.6 * flare,
            tint(0xffffff, al(90.0 * flare)),
        );
    }
    // The strike: shockwaves, a burst of sparks and a flash of the whole sky.
    if strike >= 0.0 {
        for r in 0..2 {
            let t = span(u, 52.0 + r as f32 * 0.4, 54.8 + r as f32 * 0.4);
            if t > 0.0 && t < 1.0 {
                let half = w * 0.7 * ease_out(t) + 10.0;
                let c = tint(0xffffff, al(150.0 * (1.0 - t)));
                fill(ui, cx - half, cube_cy - half * 0.6, half * 2.0, 4.0, c);
                fill(ui, cx - half, cube_cy + half * 0.6, half * 2.0, 4.0, c);
                fill(ui, cx - half, cube_cy - half * 0.6, 4.0, half * 1.2, c);
                fill(
                    ui,
                    cx + half,
                    cube_cy - half * 0.6,
                    4.0,
                    half * 1.2 + 4.0,
                    c,
                );
            }
        }
        let burst = span(u, 52.0, 58.0);
        if burst < 1.0 {
            for i in 0..70 {
                let ang = noise(i, 0x81) * tau;
                let speed = 80.0 + 240.0 * noise(i, 0x82);
                let tt = burst * 6.0;
                let colour = [accent, 0xffd84a, 0xffffff][(i % 3) as usize];
                fill(
                    ui,
                    cx + ang.cos() * speed * ease_out(burst),
                    cube_cy + ang.sin() * speed * ease_out(burst) + 40.0 * tt * tt,
                    3.0,
                    3.0,
                    tint(colour, al(230.0 * (1.0 - burst))),
                );
            }
        }
        let flash = (1.0 - span(u, 52.0, 53.8)).powi(2);
        if flash > 0.0 {
            fill(ui, 0.0, 0.0, w, h, tint(0xffffff, al(235.0 * flash)));
        }
    }

    // Act IV: the title builds letter by letter, a light sweeps it often.
    let p = lay.title_p;
    let adv = 6.0 * p;
    let tw = block_width(INTRO_TITLE, p);
    let tx = (w - tw) / 2.0 + dx;
    for (i, ch) in INTRO_TITLE.chars().enumerate() {
        let start = 56.5 + i as f32 * 0.12;
        let t = ease_out(span(u, start, start + 0.8));
        if t <= 0.0 || ch == ' ' {
            continue;
        }
        let x = tx + i as f32 * adv;
        let y = lay.title_y + dy + (1.0 - t) * 16.0;
        let c = ch.to_string();
        block_text(
            ui,
            &c,
            x + p * 0.5,
            y + p * 0.5,
            p,
            tint(accent, al(210.0 * t)),
        );
        block_text(ui, &c, x, y, p, tint(0xffffff, al(255.0 * t)));
    }
    for start in [66.0, 78.0, 90.0, 102.0] {
        let sweep = span(u, start, start + 1.4);
        if sweep > 0.0 && sweep < 1.0 {
            let x = tx - 20.0 + (tw + 40.0) * sweep;
            let (a, b) = (x.max(tx), (x + 16.0).min(tx + tw));
            if b > a {
                fill(
                    ui,
                    a,
                    lay.title_y + dy,
                    b - a,
                    7.0 * p,
                    tint(0xffffff, al(90.0 * (sweep * std::f32::consts::PI).sin())),
                );
            }
        }
    }
    let line = ease_out(span(u, 64.0, 67.0));
    if line > 0.0 {
        let lw = tw * line;
        fill(
            ui,
            cx - lw / 2.0,
            lay.title_y + 7.0 * p + 7.0 + dy,
            lw,
            2.0,
            tint(accent, al(230.0)),
        );
    }
    let sub = span(u, 67.0, 70.0);
    if sub > 0.0 {
        let sx = (w - block_width(INTRO_SUB, lay.sub_p)) / 2.0 + dx;
        block_text(
            ui,
            INTRO_SUB,
            sx,
            lay.sub_y + dy + (1.0 - sub) * 8.0,
            lay.sub_p,
            tint(mix(accent, 0xffffff, 0.55), al(255.0 * sub)),
        );
    }

    // Act V: feature lines, one after another.
    for (k, text) in INTRO_FEATURES.iter().enumerate() {
        let local = u - (84.0 + k as f32 * 4.4);
        if !(0.0..4.4).contains(&local) {
            continue;
        }
        let env = span(local, 0.0, 0.6) * (1.0 - span(local, 3.8, 4.4));
        let fx = (w - block_width(text, lay.sub_p)) / 2.0;
        block_text(
            ui,
            text,
            fx,
            lay.feature_y + (1.0 - span(local, 0.0, 0.6)) * 6.0,
            lay.sub_p,
            tint(0xffffff, al(255.0 * env)),
        );
        let bw = block_width(text, lay.sub_p) * env;
        fill(
            ui,
            cx - bw / 2.0,
            lay.feature_y + 7.0 * lay.sub_p + 5.0,
            bw,
            1.5,
            tint(accent, al(200.0 * env)),
        );
    }

    // Act VI: a soft flash, then sparks rise through the finale.
    let soft = 1.0 - span(u, 106.0, 107.6);
    if u >= 106.0 && soft > 0.0 {
        fill(ui, 0.0, 0.0, w, h, tint(0xffffff, al(90.0 * soft * soft)));
    }
    let fin = span(u, 106.0, 108.0);
    if fin > 0.0 {
        for i in 0..50 {
            let t = ((u - 106.0) * (0.05 + 0.04 * noise(i, 0x91)) + noise(i, 0x92)).fract();
            let x = w * noise(i, 0x93) + 12.0 * (u * 0.8 + i as f32).sin();
            let colour = [0xffd84a, 0xffffff, accent][(i % 3) as usize];
            fill(
                ui,
                x.floor(),
                (h * (1.0 - t)).floor(),
                3.0,
                3.0,
                tint(colour, al(200.0 * fin * (t * std::f32::consts::PI).sin())),
            );
        }
    }
    // Cinematic bars slide in at the start and a credit line closes the film.
    let bar = h * 0.07 * (1.0 - ease_out(span(u, 0.0, 6.0)) * 0.35) * (1.0 - span(u, 100.0, 108.0));
    if bar > 0.5 {
        fill(ui, 0.0, 0.0, w, bar, tint(0x000000, al(255.0)));
        fill(ui, 0.0, h - bar, w, bar, tint(0x000000, al(255.0)));
    }
    let credit = span(u, 84.0, 88.0) * (1.0 - span(u, 112.0, 117.0));
    if credit > 0.0 && SONG_PLAYING.load(std::sync::atomic::Ordering::Relaxed) {
        let line = "MUSIC  NO BATIDAO - ZXKAI  VIA MG PLAYS";
        let mut p = (lay.sub_p * 0.5).max(1.0);
        while p > 1.0 && block_width(line, p) > w * 0.92 {
            p -= 0.5;
        }
        let cxw = (w - block_width(line, p)) / 2.0;
        block_text(
            ui,
            line,
            cxw,
            h - bar - 12.0 * p - 6.0,
            p,
            tint(0xffffff, al(190.0 * credit)),
        );
    }
    let _ = lay.below;
}

/// The blocky Minecraft meadow of the film and its destruction (scene time `u`, 0..120 s).
fn draw_world(ui: &mut Ui, w: f32, h: f32, u: f32, g: f32) {
    let appear = span(u, 3.0, 9.0);
    let gone = span(u, 52.0, 59.0);
    if appear <= 0.0 || gone >= 1.0 {
        return;
    }
    let al = |v: f32| ((v * g).clamp(0.0, 255.0)) as u32;
    let bs = (w / 18.0).clamp(14.0, 44.0).floor();
    let cols = (w / bs).ceil() as i32 + 1;
    let ground_y = (h * 0.74 / bs).floor() * bs;
    let rows = ((h - ground_y) / bs).ceil() as i32 + 1;
    let charge = span(u, 40.0, 52.0);
    let s = (u - 52.0).max(0.0); // scene seconds since the strike
    let gravity = h * 0.05;
    let block = |ui: &mut Ui, k: i32, x: f32, y: f32, base: u32, lit: u32| {
        let mut ox = 0.0;
        let mut oy = 0.0;
        let mut alpha = appear * (1.0 - span(s, 4.0, 7.0));
        if charge > 0.0 && s <= 0.0 {
            ox += charge * 2.5 * (u * 37.0 + k as f32).sin();
            oy += charge * 2.5 * (u * 41.0 + k as f32 * 1.7).cos();
        }
        if s > 0.0 {
            let delay = noise(k, 0x41) * 0.7 + (x - w / 2.0).abs() / w * 0.8;
            let tau = (s - delay).max(0.0);
            let vy = -h * 0.12 * (0.4 + noise(k, 0x42));
            ox += (noise(k, 0x43) - 0.5) * w * 0.22 * tau;
            oy += vy * tau + 0.5 * gravity * tau * tau;
            if tau == 0.0 {
                alpha = appear;
            }
        }
        let a = al(255.0 * alpha);
        if a == 0 {
            return;
        }
        let flash = if s > 0.0 {
            (1.0 - span(s, 0.0, 1.2)) * 0.8
        } else {
            0.0
        };
        fill(
            ui,
            (x + ox).floor(),
            (y + oy).floor(),
            bs,
            bs,
            tint(mix(base, 0xffffff, flash), a),
        );
        fill(
            ui,
            (x + ox).floor(),
            (y + oy).floor(),
            bs,
            (bs * 0.22).max(2.0),
            tint(mix(lit, 0xffffff, flash), a),
        );
        fill(
            ui,
            (x + ox).floor(),
            (y + oy).floor(),
            2.0,
            bs,
            tint(0x000000, a / 6),
        );
    };
    for c in 0..cols {
        let top_up = if noise(c, 0x31) > 0.72 { 1.0 } else { 0.0 };
        let x = c as f32 * bs;
        // Ground: a grass row then dirt down to the bottom.
        for r in 0..rows {
            let k = c * 64 + r;
            let y = ground_y - top_up * bs + r as f32 * bs;
            let (base, lit) = if r == 0 {
                (0x4f9e3a, 0x7ccf5c)
            } else if noise(k, 0x32) > 0.8 {
                (0x6e6e72, 0x8d8d92)
            } else {
                (0x8a5a2b, 0xa4743c)
            };
            block(ui, k, x, y, base, lit);
        }
        // Some columns carry a tree: trunk and a crown of leaves.
        if noise(c, 0x44) > 0.86 && c % 3 == 0 {
            let top = ground_y - top_up * bs;
            for t in 1..=3 {
                block(
                    ui,
                    c * 64 + 20 + t,
                    x,
                    top - t as f32 * bs,
                    0x6b4a26,
                    0x8a6434,
                );
            }
            for dx in -1..=1 {
                for dy in 0..2 {
                    block(
                        ui,
                        c * 64 + 30 + dx * 3 + dy,
                        x + dx as f32 * bs,
                        top - (4 + dy) as f32 * bs,
                        0x2f7d32,
                        0x4fae4c,
                    );
                }
            }
        }
    }
    // Cracks spread over the ground while the strike charges.
    if charge > 0.0 && s <= 0.0 {
        for i in 0..24 {
            let shown = span(charge, noise(i, 0x35) * 0.8, 0.9);
            if shown <= 0.0 {
                continue;
            }
            let x = w * noise(i, 0x36);
            let len = (h - ground_y) * 0.6 * shown;
            let y = ground_y + (h - ground_y) * 0.1 * noise(i, 0x37);
            fill(
                ui,
                x.floor(),
                y.floor(),
                2.0,
                len,
                tint(0xffe9a0, al(200.0 * appear)),
            );
            fill(
                ui,
                x.floor(),
                (y + len).floor(),
                len * 0.4,
                2.0,
                tint(0xffe9a0, al(160.0 * appear)),
            );
        }
    }
    // Dust and embers rise from the ruin.
    if s > 0.0 {
        let dust = 1.0 - span(s, 0.0, 8.0);
        for i in 0..40 {
            let x = w * noise(i, 0x38);
            let t = ((s * 0.25) + noise(i, 0x39)).fract();
            fill(
                ui,
                x.floor(),
                (ground_y + bs - t * h * 0.5).floor(),
                4.0,
                4.0,
                tint(
                    if i % 2 == 0 { 0xffb347 } else { 0x9a9aa0 },
                    al(150.0 * dust * (1.0 - t)),
                ),
            );
        }
    }
}

/// One frame of the BLOCK Launcher intro at `t` seconds (0..=INTRO_SECS = the length of the
/// music). The same pixel-art world as before (sky, clouds, hills, stars, aurora, the app
/// icon, the title), now as one continuous film timed to the music's beats:
/// 0-8 s    a bright day; birds fly across the sky
/// 8-14 s   the birds sink toward the horizon and vanish; the sun sets, dusk
/// 12-18 s  dusk fades into night: stars, aurora, lantern lights on the hills
/// 17-24 s  a black hole opens in the middle (on the beat at 17.95 s): turning light,
///          particles, space bending the stars
/// 21-26 s  the real app icon comes out of the hole with a cinematic zoom and a glow
/// 28-33 s  BLOCK LAUNCHER zooms in with a soft glow; subtitle follows
/// 33-36 s  the black hole closes
/// 35.5-41  a glow flash and the whole scene dissolves into the real main menu
#[allow(dead_code)]
fn cinematic_scene(ui: &mut Ui, w: f32, h: f32, t: f32, accent: u32, fade_out: bool) {
    let lay = intro_layout(w, h);
    let tau = std::f32::consts::TAU;
    let end_fade = if fade_out {
        ease_out(span(t, 36.3, 40.2))
    } else {
        0.0
    };
    let g = 1.0 - end_fade;
    let al = |v: f32| ((v * g).clamp(0.0, 255.0)) as u32;
    let beat = beat_pulse(t);

    let to_dusk = span(t, 7.0, 13.5);
    let to_night = span(t, 12.5, 18.0);
    let night = to_night;
    let cx = w / 2.0;
    let cy = lay.cube_top + 7.0 * lay.px;

    // Sky: sixteen bands blending day -> dusk -> night, never in one jump.
    let sky_in = span(t, 0.0, 1.2);
    for i in 0..16 {
        let f = i as f32 / 15.0;
        let day_c = mix(0x3f95e6, 0xc4e6ff, f);
        let dusk_c = mix(0x2b2f6b, 0xf29a5a, f);
        let night_c = mix(0x05060f, 0x1a1238, f);
        let c = mix(mix(day_c, dusk_c, to_dusk), night_c, night);
        fill(
            ui,
            0.0,
            h * i as f32 / 16.0,
            w,
            h / 16.0 + if sky_in >= 1.0 { 1.0 } else { 0.0 },
            tint(c, al(255.0 * sky_in)),
        );
    }

    // The black hole's strength (0..1) bends the stars around it.
    let open = ease_out(span(t, 17.0, 24.0));
    // The hole bursts the moment the title arrives (28.1 s) and is gone within a second.
    let close = span(t, 28.1, 29.1).powi(2);
    let hole = open * (1.0 - close);
    let reach = (w * 0.3).min(cy * 0.88).min(h * 0.3);
    let hole_r = reach * hole;

    // Stars fade in with the night, twinkling on the beat; the hole pulls them inward.
    let stars_in = span(t, 13.0, 18.0);
    if stars_in > 0.0 {
        for i in 0..110 {
            let layer = i % 3;
            let (mut x, mut y) = (
                (w * noise(i, 0x51) + t * (0.6 + layer as f32 * 0.5)).rem_euclid(w),
                h * 0.72 * noise(i, 0x52),
            );
            let (dx, dy) = (x - cx, y - cy);
            let dist = (dx * dx + dy * dy).sqrt().max(1.0);
            let range = reach * 2.4;
            if hole > 0.0 && dist < range {
                let pull = hole * 0.45 * (1.0 - dist / range).powi(2);
                let swirl = hole * 0.5 * (1.0 - dist / range);
                let (s, c) = swirl.sin_cos();
                let (nx, ny) = (dx * c - dy * s, dx * s + dy * c);
                x = cx + nx * (1.0 - pull);
                y = cy + ny * (1.0 - pull);
            }
            let twinkle =
                0.5 + 0.5 * (t * (1.0 + noise(i, 0x53) * 2.5) + noise(i, 0x54) * tau).sin();
            let size = if layer == 2 { 3.0 } else { 2.0 };
            fill(
                ui,
                x.floor(),
                y.floor(),
                size,
                size,
                tint(0xffffff, al((190.0 * twinkle + 50.0 * beat) * stars_in)),
            );
        }
    }

    // Aurora over the night sky.
    let aurora = span(t, 15.0, 21.0) * (1.0 - span(t, 33.0, 37.0));
    if aurora > 0.0 {
        let cw = w / 32.0;
        for k in 0..2 {
            let col = if k == 0 { accent } else { 0x35d6c0 };
            for c in 0..32 {
                let cf = c as f32;
                let yc = h * (0.18 + 0.08 * k as f32)
                    + 16.0 * (t * 0.7 + cf * 0.35 + k as f32 * 2.0).sin();
                let hh = 40.0 + 18.0 * (t * 0.9 + cf * 0.5 + k as f32).sin();
                let a = 22.0 * aurora * (0.5 + 0.5 * (cf * 0.22 + t * 0.8).sin());
                fill(ui, cf * cw, yc - hh / 2.0, cw + 1.0, hh, tint(col, al(a)));
            }
        }
    }

    // The sun sinks to the horizon and its light fades with the dusk.
    let sun_t = span(t, 2.0, 14.5);
    let sun_a = 1.0 - span(t, 12.0, 15.5);
    if sun_a > 0.0 {
        let (sx, sy) = (w * 0.74, h * 0.26 + sun_t * h * 0.52);
        let warm = mix(0xfff6c8, 0xff8a3a, to_dusk);
        for k in 0..4 {
            let r = 22.0 + k as f32 * 18.0 + 5.0 * beat * (1.0 - to_dusk);
            notched(
                ui,
                sx - r,
                sy - r,
                r * 2.0,
                r * 2.0,
                6.0,
                tint(warm, al((64.0 - k as f32 * 13.0) * sun_a)),
            );
        }
        fill(
            ui,
            sx - 14.0,
            sy - 14.0,
            28.0,
            28.0,
            tint(mix(0xfffbe0, 0xffd27a, to_dusk), al(255.0 * sun_a)),
        );
    }

    // Clouds drift; they redden at dusk and darken into the night.
    let clouds = 1.0 - span(t, 14.0, 19.0) * 0.6;
    for i in 0..6 {
        let x =
            (w * noise(i, 0x71) + t * (6.0 + noise(i, 0x72) * 8.0)).rem_euclid(w + 120.0) - 60.0;
        let y = h * (0.10 + 0.22 * noise(i, 0x73));
        let tone = mix(mix(0xffffff, 0xffc9a0, to_dusk), 0x3a3f6a, night);
        let c = tint(tone, al(120.0 * clouds * (1.0 - night * 0.6)));
        fill(ui, x, y, 54.0, 10.0, c);
        fill(ui, x + 10.0, y - 8.0, 30.0, 10.0, c);
        fill(ui, x + 22.0, y + 10.0, 30.0, 6.0, c);
    }

    // Birds: they fly across in a loose flock, then sink toward the horizon and vanish.
    let leave = span(t, 8.0, 13.5);
    if leave < 1.0 {
        let horizon = h * 0.76;
        let size = (w / 220.0).clamp(2.0, 5.0);
        for i in 0..7 {
            let lane = h * (0.16 + 0.05 * (i % 4) as f32) + 14.0 * noise(i, 0x41);
            let speed = 24.0 + 10.0 * noise(i, 0x42);
            let x = (w * 0.1 * i as f32 + t * speed).rem_euclid(w + 80.0) - 40.0;
            let wave = 10.0 * (t * 0.9 + i as f32).sin();
            let sink = ease_out(leave);
            let y = lane + wave + (horizon - lane - wave) * sink;
            let flap = (t * 9.0 + i as f32 * 1.7).sin();
            let scale = 1.0 - 0.55 * sink;
            let a = (1.0 - span(leave, 0.55, 1.0)) * span(t, 0.4, 1.4);
            let colour = tint(mix(0x1d2740, 0x2a2430, to_dusk), al(235.0 * a));
            bird(ui, x, y, size * scale, flap, colour);
        }
    }

    // The pixel landscape: day colours, then dusk, then night.
    {
        let cols = 60;
        let cw = w / cols as f32;
        for layer in 0..3 {
            let (night_c, day_c) = [
                (0x141a3c, 0x6d86b8),
                (0x0f1630, 0x3f8f5a),
                (0x0b0f22, 0x2f6f3c),
            ][layer];
            let dusk_c = mix(day_c, 0x6b3d52, 0.65);
            let colour = mix(mix(day_c, dusk_c, to_dusk), night_c, night);
            for c in 0..cols {
                let cf = c as f32;
                let l = layer as f32;
                let bump =
                    0.5 + 0.25 * (cf * 0.31 + l * 1.7).sin() + 0.25 * (cf * 0.77 + l * 3.1).sin();
                let top = h - h * (0.07 + 0.05 * (2.0 - l)) - h * 0.06 * bump;
                let top = (top / 6.0).floor() * 6.0;
                fill(
                    ui,
                    cf * cw,
                    top,
                    cw + if sky_in >= 1.0 { 1.0 } else { 0.0 },
                    h - top + 1.0,
                    tint(colour, al(255.0 * sky_in)),
                );
            }
        }
        // Pixel-art lighting: lantern lights come on along the hills with the night.
        let lights = span(t, 14.5, 19.0);
        if lights > 0.0 {
            for i in 0..9 {
                let x = (w * (0.06 + 0.105 * i as f32)).floor();
                let y = (h * (0.84 + 0.06 * noise(i, 0x44))).floor();
                let flicker = 0.75 + 0.25 * (t * (3.0 + noise(i, 0x45) * 3.0) + i as f32).sin();
                notched(
                    ui,
                    x - 8.0,
                    y - 8.0,
                    16.0,
                    16.0,
                    4.0,
                    tint(0xffb04a, al(38.0 * lights * flicker)),
                );
                fill(
                    ui,
                    x - 1.5,
                    y - 1.5,
                    3.0,
                    3.0,
                    tint(0xffe8a8, al(240.0 * lights * flicker)),
                );
            }
        }
    }

    // Black hole: space distortion rings, the dark core, a turning disc of light and particles.
    if hole_r > 2.0 {
        let spin = t * 1.6;
        // Bent-space rings that sink into the hole.
        for k in 0..6 {
            let phase = (t * 0.55 + k as f32 / 6.0).fract();
            let r = hole_r * (2.2 - 1.4 * phase);
            let a = 70.0 * hole * (1.0 - phase) * (0.6 + 0.4 * beat);
            let c = tint(mix(accent, 0xffffff, 0.3), al(a));
            for q in 0..40 {
                let ang = q as f32 / 40.0 * tau + k as f32;
                fill(
                    ui,
                    (cx + ang.cos() * r).floor(),
                    (cy + ang.sin() * r * 0.55).floor(),
                    3.0,
                    3.0,
                    c,
                );
            }
        }
        // Soft halo.
        for k in 0..5 {
            let r = hole_r * (1.5 + k as f32 * 0.35);
            notched(
                ui,
                cx - r,
                cy - r * 0.7,
                r * 2.0,
                r * 1.4,
                8.0,
                tint(accent, al((20.0 - k as f32 * 3.4) * hole)),
            );
        }
        // Light turning around the hole: particles on spiralling orbits.
        for i in 0..96 {
            let orbit = 1.12 + 0.75 * noise(i, 0x21);
            let speed = 1.0 / orbit.powf(1.4);
            let ang = noise(i, 0x22) * tau + spin * speed * 2.2;
            let r = hole_r * orbit * (1.0 - 0.2 * ((t * 0.5 + noise(i, 0x23)).fract()));
            let (px, py) = (cx + ang.cos() * r, cy + ang.sin() * r * 0.5);
            let heat = 1.0 - (orbit - 1.12) / 0.75;
            let c = mix(
                mix(accent, 0xffd27a, heat),
                0xffffff,
                heat * heat * 0.8 + 0.2 * beat,
            );
            let size = if i % 4 == 0 { 3.0 } else { 2.0 };
            let behind = ang.sin() < 0.0 && r < hole_r * 1.15;
            if !behind {
                fill(
                    ui,
                    px.floor(),
                    py.floor(),
                    size,
                    size,
                    tint(c, al(230.0 * hole)),
                );
            }
        }
        // The dark core with a bright rim.
        disc(
            ui,
            cx,
            cy,
            hole_r * 1.06,
            4.0,
            tint(mix(accent, 0xffffff, 0.5), al(200.0 * hole)),
        );
        disc(ui, cx, cy, hole_r, 4.0, tint(0x000000, al(255.0)));
        // Photon ring on the beat.
        let ring = hole_r * (1.08 + 0.05 * beat);
        for q in 0..24 {
            let ang = q as f32 / 24.0 * tau + spin * 0.4;
            fill(
                ui,
                (cx + ang.cos() * ring).floor(),
                (cy + ang.sin() * ring).floor(),
                3.0,
                3.0,
                tint(
                    0xffffff,
                    al(170.0 * hole * (0.5 + 0.5 * (ang * 2.0 + spin).sin())),
                ),
            );
        }
    }

    // The real app icon comes out of the hole: it grows, overshoots a little, settles, glows.
    let out = span(t, 21.0, 26.5);
    if out > 0.0 {
        let grow = ease_out(span(t, 21.0, 25.0));
        let settle = ease_out(span(t, 24.6, 26.5));
        let scale = (0.05 + 0.95 * grow) * (1.0 + 0.16 * (1.0 - settle) * grow);
        let size = 14.0 * lay.px * scale;
        let a = span(t, 21.0, 22.8);
        let glow = (0.5 + 0.5 * beat) * span(t, 23.0, 25.0);
        if glow > 0.0 {
            for k in 0..5 {
                let r = size * (0.62 + k as f32 * 0.12);
                notched(
                    ui,
                    cx - r,
                    cy - r,
                    r * 2.0,
                    r * 2.0,
                    10.0,
                    tint(
                        mix(accent, 0xffffff, 0.25),
                        al((26.0 - k as f32 * 4.5) * glow),
                    ),
                );
            }
        }
        if !ui.app_icon(cx - size / 2.0, cy - size / 2.0, size, size, al(255.0 * a)) {
            draw_cube(ui, cx, cy, lay.px * scale, al(255.0 * a));
        }
    }

    // BLOCK LAUNCHER zooms in with a soft glow; the subtitle follows.
    let title_in = ease_out(span(t, 28.1, 31.2));
    if title_in > 0.0 {
        let p = lay.title_p * (0.55 + 0.45 * title_in);
        let tw = block_width(INTRO_TITLE, p);
        let tx = (w - tw) / 2.0;
        let ty = lay.title_y + (7.0 * lay.title_p - 7.0 * p) / 2.0;
        let a = span(t, 28.1, 29.4);
        let glow = 0.55 + 0.45 * beat;
        for (ox, oy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            block_text(
                ui,
                INTRO_TITLE,
                tx + ox * p * 0.8,
                ty + oy * p * 0.8,
                p,
                tint(accent, al(60.0 * a * glow)),
            );
        }
        block_text(
            ui,
            INTRO_TITLE,
            tx + p * 0.5,
            ty + p * 0.5,
            p,
            tint(accent, al(150.0 * a)),
        );
        block_text(ui, INTRO_TITLE, tx, ty, p, tint(0xffffff, al(255.0 * a)));
        let sweep = span(t, 33.2, 34.6);
        if sweep > 0.0 && sweep < 1.0 {
            let x = tx - 20.0 + (tw + 40.0) * sweep;
            let (lo, hi) = (x.max(tx), (x + 16.0).min(tx + tw));
            if hi > lo {
                fill(
                    ui,
                    lo,
                    ty,
                    hi - lo,
                    7.0 * p,
                    tint(0xffffff, al(90.0 * (sweep * std::f32::consts::PI).sin())),
                );
            }
        }
        let line = ease_out(span(t, 30.0, 32.0));
        fill(
            ui,
            cx - tw * line / 2.0,
            ty + 7.0 * p + 7.0,
            tw * line,
            2.0,
            tint(accent, al(230.0 * a)),
        );
    }
    let sub = span(t, 31.2, 33.0);
    if sub > 0.0 {
        let sx = (w - block_width(INTRO_SUB, lay.sub_p)) / 2.0;
        block_text(
            ui,
            INTRO_SUB,
            sx,
            lay.sub_y + (1.0 - sub) * 8.0,
            lay.sub_p,
            tint(mix(accent, 0xffffff, 0.55), al(255.0 * sub)),
        );
    }

    // Cinematic bars slide in and are gone before the end.
    let bar = h * 0.06 * (1.0 - span(t, 28.1, 29.3));
    if bar > 0.5 {
        fill(ui, 0.0, 0.0, w, bar, tint(0x000000, al(255.0)));
        fill(ui, 0.0, h - bar, w, bar, tint(0x000000, al(255.0)));
    }

    // The hole bursts as the title arrives: a shockwave ring and sparks fly outward.
    let burst = span(t, 28.1, 30.6);
    if burst > 0.0 && burst < 1.0 {
        let fade = 1.0 - burst;
        let r = reach * (0.4 + 1.6 * ease_out(burst));
        for q in 0..72 {
            let ang = q as f32 / 72.0 * tau;
            fill(
                ui,
                (cx + ang.cos() * r).floor(),
                (cy + ang.sin() * r).floor(),
                4.0,
                4.0,
                tint(mix(0xfff1c2, accent, 0.3), al(200.0 * fade)),
            );
        }
        for i in 0..40 {
            let ang = noise(i, 0x71) * tau;
            let speed = 0.5 + 1.4 * noise(i, 0x72);
            let d = reach * 0.3 + reach * speed * ease_out(burst);
            fill(
                ui,
                (cx + ang.cos() * d).floor(),
                (cy + ang.sin() * d).floor(),
                3.0,
                3.0,
                tint(0xffffff, al(220.0 * fade)),
            );
        }
    }

    // The glow flash of the main menu's entrance: it swells on the beat at 36 s, then melts
    // away while the scene dissolves, so the menu appears inside the glow. Never black.
    if fade_out {
        let swell = ease_out(span(t, 34.8, 36.3));
        let melt = 1.0 - ease_out(span(t, 36.3, 40.8));
        let flash = swell * melt;
        if flash > 0.0 {
            for k in 0..3 {
                let r = w.max(h) * (0.18 + 0.22 * k as f32) * (0.6 + 0.4 * swell);
                disc(
                    ui,
                    cx,
                    cy,
                    r,
                    8.0,
                    tint(
                        mix(0xfff1c2, accent, k as f32 * 0.25),
                        (60.0 * flash) as u32,
                    ),
                );
            }
            fill(ui, 0.0, 0.0, w, h, tint(0xfff4d6, (150.0 * flash) as u32));
        }
    }
    let _ = lay.below;
}

// ------------------------------------------------------------ the orb intro

/// Dots along a line: the wireframe and ring edges are drawn as small squares.
fn dots(ui: &mut Ui, a: (f32, f32), b: (f32, f32), n: usize, size: f32, color: u32) {
    for i in 0..=n {
        let f = i as f32 / n as f32;
        fill(
            ui,
            a.0 + (b.0 - a.0) * f - size / 2.0,
            a.1 + (b.1 - a.1) * f - size / 2.0,
            size,
            size,
            color,
        );
    }
}

/// A lit, turning 3D sphere: shaded scanlines plus meridians that rotate with `rot`.
fn sphere(ui: &mut Ui, cx: f32, cy: f32, r: f32, rot: f32, core: u32, al: u32) {
    if r < 2.0 {
        return;
    }
    let step = (r / 22.0).max(2.0);
    let mut dy = -r;
    while dy < r {
        let mid = dy + step / 2.0;
        let half = (r * r - mid * mid).max(0.0).sqrt();
        let lit = (1.0 - (mid / r + 1.0) / 2.0).clamp(0.0, 1.0);
        let body = mix(0x1a0f33, core, 0.25 + 0.75 * lit);
        fill(
            ui,
            (cx - half).floor(),
            (cy + dy).floor(),
            (half * 2.0).ceil(),
            step + 0.5,
            tint(body, al),
        );
        // The bright side, upper left.
        fill(
            ui,
            (cx - half * 0.85).floor(),
            (cy + dy).floor(),
            (half * 0.7).ceil(),
            step + 0.5,
            tint(mix(core, 0xffffff, 0.35 * lit), al / 3),
        );
        dy += step;
    }
    for k in 0..6 {
        let lon = rot + k as f32 * std::f32::consts::PI / 6.0 * 2.0;
        if lon.cos() <= 0.0 {
            continue;
        }
        for j in 0..=14 {
            let lat = -1.45 + 2.9 * j as f32 / 14.0;
            let x = cx + r * lat.cos() * lon.sin();
            let y = cy + r * lat.sin();
            fill(
                ui,
                x - 1.2,
                y - 1.2,
                2.4,
                2.4,
                tint(mix(core, 0xffffff, 0.7), al * 3 / 4),
            );
        }
    }
}

/// A wireframe cube turned by (`ax`, `ay`), half-size `s`, drawn as dotted edges.
fn wire_cube(ui: &mut Ui, cx: f32, cy: f32, s: f32, ax: f32, ay: f32, color: u32) {
    let mut v = [(0.0f32, 0.0f32); 8];
    for (i, p) in v.iter_mut().enumerate() {
        let (x, y, z) = (
            if i & 1 == 0 { -s } else { s },
            if i & 2 == 0 { -s } else { s },
            if i & 4 == 0 { -s } else { s },
        );
        let (x, z) = (x * ay.cos() + z * ay.sin(), -x * ay.sin() + z * ay.cos());
        let (y, z) = (y * ax.cos() - z * ax.sin(), y * ax.sin() + z * ax.cos());
        let persp = 1.0 / (1.0 - z / (s * 7.0));
        *p = (cx + x * persp, cy + y * persp);
    }
    for i in 0..8usize {
        for bit in [1usize, 2, 4] {
            if i & bit == 0 {
                dots(
                    ui,
                    v[i],
                    v[i | bit],
                    (s / 5.0).clamp(6.0, 18.0) as usize,
                    2.6,
                    color,
                );
            }
        }
    }
}

/// The shadow keeper: an original tall dark blocky figure with horns, a torn cape and two
/// burning magenta eyes. `u` is the block size, (x, y) the middle of its feet.
fn shadow_figure(ui: &mut Ui, x: f32, y: f32, u: f32, glow: f32, al: u32) {
    let dark = 0x0b0716;
    let edge = 0x2a1650;
    let mut part = |ui: &mut Ui, dx: f32, dy: f32, w: f32, h: f32, c: u32| {
        fill(ui, x + dx * u, y + dy * u, w * u, h * u, tint(c, al));
    };
    part(ui, -3.0, -9.0, 6.0, 5.5, edge); // cape
    part(ui, -1.5, -6.0, 3.0, 6.0, dark); // legs
    part(ui, -2.0, -11.0, 4.0, 5.0, dark); // body
    part(ui, -3.4, -11.0, 1.4, 5.0, dark); // arms
    part(ui, 2.0, -11.0, 1.4, 5.0, dark);
    part(ui, -1.75, -14.0, 3.5, 3.0, dark); // head
    part(ui, -2.2, -15.6, 0.9, 2.0, edge); // horns
    part(ui, 1.3, -15.6, 0.9, 2.0, edge);
    let eye = mix(0x7a1fa0, 0xff4df0, glow);
    part(ui, -1.2, -13.0, 0.9, 0.5, eye);
    part(ui, 0.3, -13.0, 0.9, 0.5, eye);
    fill(
        ui,
        x - 1.6 * u,
        y - 13.3 * u - u,
        3.2 * u,
        2.2 * u,
        tint(0xff4df0, (40.0 * glow) as u32 * al / 255),
    );
}

/// The BLOCK Launcher intro: a glowing 3D orb locked in a spinning cube bursts open and the
/// BLOCK logo comes out, a shadow figure steps in front of it and the logo knocks it away.
/// Plays in real seconds `t` (0..=INTRO_SECS).
fn orb_film(ui: &mut Ui, w: f32, h: f32, t: f32, accent: u32, fade_out: bool) {
    let tau = std::f32::consts::TAU;
    let g = if fade_out {
        1.0 - ease_out(span(t, INTRO_SECS - 2.6, INTRO_SECS))
    } else {
        1.0
    };
    let al = |v: f32| ((v * g).clamp(0.0, 255.0)) as u32;
    let burst = 17.8;
    let hit = 27.6;
    fill(ui, 0.0, 0.0, w, h, tint(0x000000, al(255.0)));

    // Background: black, warming to deep violet as the story goes on.
    let warm = span(t, 2.0, 10.0) * 0.8 + span(t, burst, burst + 3.0) * 0.2;
    for i in 0..14 {
        let f = i as f32 / 13.0;
        fill(
            ui,
            0.0,
            h * i as f32 / 14.0,
            w,
            h / 14.0 + 1.0,
            tint(mix(0x000000, mix(0x120826, 0x341a66, f), warm), al(255.0)),
        );
    }
    for i in 0..70 {
        let x = (w * noise(i, 0x61) + t * (2.0 + (i % 3) as f32 * 3.0)).rem_euclid(w);
        let y = h * noise(i, 0x62);
        let tw = 0.5 + 0.5 * (t * (1.0 + noise(i, 0x63) * 2.0) + noise(i, 0x64) * tau).sin();
        fill(
            ui,
            x.floor(),
            y.floor(),
            2.0,
            2.0,
            tint(0xffffff, al(150.0 * tw * span(t, 0.5, 3.0))),
        );
    }

    // Camera shake: grows while the cube charges, kicks at the burst and at the hit.
    let charge = span(t, 10.0, burst);
    let mut shake = 6.0 * charge * charge;
    shake += 12.0 * (1.0 - span(t - burst, 0.0, 0.9)).powi(2) * (t >= burst) as u32 as f32;
    shake += 14.0 * (1.0 - span(t - hit, 0.0, 0.9)).powi(2) * (t >= hit) as u32 as f32;
    let cx = w / 2.0 + shake * (t * 71.0).sin();
    let cy = h * 0.46 + shake * (t * 59.0).cos();
    let big = (h * 0.24).min(w * 0.22);

    // Act 1 and 2: the orb rises, then the cube closes round it.
    if t < burst {
        let rise = ease_out(span(t, 2.0, 9.0));
        let r = big * rise * (1.0 + 0.06 * (t * 3.0).sin());
        for k in 0..4 {
            let ring = r * (1.5 + k as f32 * 0.55 + 0.1 * (t * 2.0 + k as f32).sin());
            for i in 0..40 {
                let a = i as f32 / 40.0 * tau
                    + t * (0.4 + k as f32 * 0.2) * if k % 2 == 0 { 1.0 } else { -1.0 };
                fill(
                    ui,
                    cx + ring * a.cos() - 1.5,
                    cy + ring * 0.32 * a.sin() - 1.5,
                    3.0,
                    3.0,
                    tint(accent, al(110.0 * rise / (1.0 + k as f32 * 0.4))),
                );
            }
        }
        for k in 0..3 {
            disc(
                ui,
                cx,
                cy,
                r * (1.35 - k as f32 * 0.12),
                4.0,
                tint(accent, al(18.0 * rise)),
            );
        }
        sphere(
            ui,
            cx,
            cy,
            r,
            t * (1.0 + charge * 3.0),
            mix(accent, 0xffffff, 0.25 + 0.5 * charge),
            al(255.0),
        );
        let cube_in = ease_out(span(t, 9.5, 12.5));
        if cube_in > 0.0 {
            let s = big * 1.15 * cube_in;
            wire_cube(ui, cx, cy, s, t * 0.9, t * 1.3, tint(0xffd84a, al(230.0)));
            wire_cube(
                ui,
                cx,
                cy,
                s * 0.8,
                -t * 0.7,
                t * 1.8,
                tint(accent, al(160.0)),
            );
        }
        // Cracks of light through the sphere as the charge builds.
        for i in 0..(charge * 18.0) as i32 {
            let a = noise(i, 0x71) * tau;
            let len = big * (0.8 + noise(i, 0x72));
            dots(
                ui,
                (cx, cy),
                (cx + a.cos() * len, cy + a.sin() * len),
                22,
                2.4,
                tint(0xffffff, al(210.0 * charge)),
            );
        }
        if t > burst - 0.5 {
            fill(
                ui,
                0.0,
                0.0,
                w,
                h,
                tint(0xffffff, al(255.0 * span(t, burst - 0.5, burst))),
            );
        }
    }

    // Act 3: the burst. Eight cube shards fly out and a white flash fades.
    if t >= burst {
        let since = t - burst;
        for i in 0..8 {
            let a = i as f32 / 8.0 * tau + 0.4;
            let d = big * (0.2 + 3.2 * ease_out(span(since, 0.0, 2.2)));
            let sz = (big * 0.16 * (1.0 - span(since, 1.0, 2.6))).max(0.0);
            fill(
                ui,
                cx + a.cos() * d - sz / 2.0,
                cy + a.sin() * d * 0.7 - sz / 2.0,
                sz,
                sz,
                tint(0xffd84a, al(240.0)),
            );
        }
        for k in 0..3 {
            let ring = big * 3.0 * ease_out(span(since - k as f32 * 0.25, 0.0, 1.6));
            for i in 0..64 {
                let a = i as f32 / 64.0 * tau;
                fill(
                    ui,
                    cx + ring * a.cos() - 2.0,
                    cy + ring * 0.6 * a.sin() - 2.0,
                    4.0,
                    4.0,
                    tint(
                        accent,
                        al(200.0 * (1.0 - span(since - k as f32 * 0.25, 0.0, 1.6))),
                    ),
                );
            }
        }
        fill(
            ui,
            0.0,
            0.0,
            w,
            h,
            tint(0xffffff, al(255.0 * (1.0 - span(since, 0.0, 1.3)))),
        );
    }

    // The logo: rises out of the burst, then moves for the fight and returns.
    let logo_in = ease_out(span(t, burst, burst + 2.6));
    if logo_in > 0.0 {
        let s = (big * 1.7 / 14.0).max(3.0) * (0.4 + 0.6 * logo_in);
        let step_left = ease_out(span(t, 21.0, 23.0));
        let charge_at = ease_out(span(t, hit - 0.6, hit)).powi(2);
        let back = ease_out(span(t, hit + 0.6, hit + 2.4));
        let mut lx = cx - w * 0.22 * step_left;
        let far = w * 0.36;
        lx += far * charge_at * (1.0 - back);
        lx += (w * 0.22 * step_left) * back;
        let ly = cy - big * 0.1 * (1.0 - logo_in) + 4.0 * (t * 2.2).sin();
        for k in 0..3 {
            disc(
                ui,
                lx,
                ly,
                8.0 * s * (1.0 + k as f32 * 0.35),
                5.0,
                tint(accent, al(22.0 * logo_in)),
            );
        }
        draw_cube(ui, lx, ly, s, al(255.0 * logo_in));
        let title_a = ease_out(span(t, burst + 1.0, burst + 3.5));
        let p = ((w - 40.0) / (INTRO_TITLE.chars().count() as f32 * 6.0))
            .clamp(1.5, 4.0)
            .min(s * 0.5);
        let shown = ((title_a * INTRO_TITLE.chars().count() as f32).ceil() as usize)
            .min(INTRO_TITLE.chars().count());
        let text: String = INTRO_TITLE.chars().take(shown).collect();
        let tw = block_width(INTRO_TITLE, p);
        block_text(
            ui,
            &text,
            lx - tw / 2.0 + 2.0,
            ly + 8.0 * s + 2.0,
            p,
            tint(INK, al(255.0)),
        );
        block_text(
            ui,
            &text,
            lx - tw / 2.0,
            ly + 8.0 * s,
            p,
            tint(0xffffff, al(255.0)),
        );
    }

    // Act 4: the shadow figure walks in, is hit by the logo and tumbles away.
    if (21.5..hit + 3.0).contains(&t) {
        let u = (big / 9.0).max(4.0);
        let ground = h * 0.78;
        fill(
            ui,
            0.0,
            ground,
            w,
            2.0,
            tint(accent, al(70.0 * span(t, 21.5, 23.5))),
        );
        let walk = ease_out(span(t, 21.5, 26.0));
        let fx = w * 1.15 - walk * (w * 0.50);
        let glow = 0.5 + 0.5 * (t * 9.0).sin();
        // Dark vignette while it looms.
        let loom = span(t, 22.0, 26.0) * (1.0 - span(t, hit, hit + 0.6));
        for i in 0..8 {
            let f = i as f32 / 8.0;
            fill(
                ui,
                0.0,
                0.0,
                w * (0.18 - f * 0.02),
                h,
                tint(0x000000, al(110.0 * loom * (1.0 - f))),
            );
            fill(
                ui,
                w - w * (0.18 - f * 0.02),
                0.0,
                w * (0.18 - f * 0.02),
                h,
                tint(0x000000, al(110.0 * loom * (1.0 - f))),
            );
        }
        if t < hit {
            shadow_figure(ui, fx, ground, u * (0.8 + 0.5 * walk), glow, al(255.0));
        } else {
            // Knocked apart: eight dark blocks fly right and fall.
            let since = t - hit;
            for i in 0..8 {
                let vx = (0.35 + noise(i, 0x91)) * w * 0.9;
                let vy = -(0.4 + noise(i, 0x92)) * h * 1.1;
                let px = fx + vx * since;
                let py = ground - 9.0 * u + vy * since + h * 1.4 * since * since;
                let sz = u * (1.6 + noise(i, 0x93) * 1.8);
                let a = al(255.0 * (1.0 - span(since, 1.6, 3.0)));
                fill(
                    ui,
                    px,
                    py,
                    sz,
                    sz,
                    tint(if i % 2 == 0 { 0x0b0716 } else { 0x2a1650 }, a),
                );
                fill(
                    ui,
                    px + sz * 0.2,
                    py + sz * 0.3,
                    sz * 0.25,
                    sz * 0.15,
                    tint(0xff4df0, a),
                );
            }
        }
        if t >= hit {
            let since = t - hit;
            for k in 0..2 {
                let ring = w * 0.5 * ease_out(span(since - k as f32 * 0.15, 0.0, 1.2));
                for i in 0..56 {
                    let a = i as f32 / 56.0 * tau;
                    fill(
                        ui,
                        fx + ring * a.cos() - 2.5,
                        ground - 6.0 * u + ring * 0.5 * a.sin() - 2.5,
                        5.0,
                        5.0,
                        tint(
                            0xffffff,
                            al(220.0 * (1.0 - span(since - k as f32 * 0.15, 0.0, 1.2))),
                        ),
                    );
                }
            }
            fill(
                ui,
                0.0,
                0.0,
                w,
                h,
                tint(0xffffff, al(170.0 * (1.0 - span(since, 0.0, 0.5)))),
            );
        }
    }

    // Act 5: the title card, a turning wire cube round the logo and the feature lines.
    let card = ease_out(span(t, 29.5, 32.0));
    if card > 0.0 {
        wire_cube(
            ui,
            cx,
            cy,
            big * 1.2,
            t * 0.6,
            t * 0.9,
            tint(accent, al(150.0 * card)),
        );
        let sub_p = (((w - 30.0) / (INTRO_SUB.chars().count() as f32 * 6.0)) * 0.5).clamp(1.0, 2.2);
        let sw = block_width(INTRO_SUB, sub_p);
        block_text(
            ui,
            INTRO_SUB,
            cx - sw / 2.0,
            h * 0.74,
            sub_p,
            tint(0xd8c8ff, al(230.0 * card)),
        );
        let line = (((t - 32.0) / 1.2).floor() as i32).clamp(0, 4) as usize;
        if t >= 32.0 {
            let text = INTRO_FEATURES[line];
            let f = span((t - 32.0) % 1.2, 0.0, 0.25) * (1.0 - span((t - 32.0) % 1.2, 0.95, 1.2));
            let fw = block_width(text, sub_p);
            block_text(
                ui,
                text,
                cx - fw / 2.0,
                h * 0.74 + 12.0 * sub_p,
                sub_p,
                tint(mix(accent, 0xffffff, 0.5), al(255.0 * f)),
            );
        }
    }
    let _ = (INTRO_FEATURES.len(), GOLD);
}

/// The intro over the launcher, `elapsed` seconds in. There is no skip: it
/// runs its two minutes, fades out by itself and returns true when it is over.
/// (`short` is kept for the callers; the return trip plays the full intro too.)
pub fn launcher_intro(ui: &mut Ui, w: f32, h: f32, elapsed: f32, short: bool, accent: u32) -> bool {
    let total = if short { INTRO_RETURN_SECS } else { INTRO_SECS };
    orb_film(ui, w, h, elapsed.min(total), accent, true);
    elapsed >= total
}

/// The screen shown until the intro link (the MP3) is installed. Returns the tap
/// rectangles of the "IMPORT LINK" and "BACK" buttons, in that order.
pub fn install_link_screen(
    ui: &mut Ui,
    w: f32,
    h: f32,
    t: f32,
    accent: u32,
) -> ([f32; 4], [f32; 4]) {
    fill(ui, 0.0, 0.0, w, h, rgb(0x08090d));
    let u = (w / 320.0).clamp(1.0, 3.0).floor().max(1.0);
    let p = (u * 2.0).max(2.0);
    let ty = h * 0.22;
    let title = "PLEASE INSTALL";
    let title2 = "INTRO LINK";
    block_text(
        ui,
        title,
        (w - block_width(title, p)) / 2.0,
        ty,
        p,
        rgb(0xffffff),
    );
    block_text(
        ui,
        title2,
        (w - block_width(title2, p)) / 2.0,
        ty + 9.0 * p,
        p,
        tint(accent, 255),
    );
    let bw = (w * 0.6).min(380.0).max(180.0);
    let bh = (h * 0.11).clamp(40.0, 56.0);
    let bx = (w - bw) / 2.0;
    let import = [bx, ty + 22.0 * p, bw, bh];
    let back = [bx, import[1] + bh + 14.0, bw, bh];
    let pulse = 0.5 + 0.5 * (t * 2.4).sin();
    let q = u.max(1.0) * 1.5;
    for (rect, label, primary) in [(import, "IMPORT LINK", true), (back, "BACK", false)] {
        let edge = if primary {
            tint(accent, 255)
        } else {
            rgb(0x4a4e5c)
        };
        fill(ui, rect[0], rect[1], rect[2], rect[3], edge);
        fill(
            ui,
            rect[0] + 2.0,
            rect[1] + 2.0,
            rect[2] - 4.0,
            rect[3] - 4.0,
            if primary {
                tint(accent, (70.0 + 40.0 * pulse) as u32)
            } else {
                rgb(0x15171f)
            },
        );
        block_text(
            ui,
            label,
            rect[0] + (rect[2] - block_width(label, q)) / 2.0,
            rect[1] + (rect[3] - 7.0 * q) / 2.0,
            q,
            rgb(0xffffff),
        );
    }
    (import, back)
}

/// How far the launch has come, 0..=1. It follows the clock up to the
/// minimum time but holds back at 85% until the game engine is really ready,
/// so the bar never claims more than the launcher knows.
pub fn launch_progress(elapsed: f32, engine_ready: bool) -> f32 {
    let t = (elapsed / LAUNCH_BAR_SECS).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t) * (1.0 - t);
    if engine_ready { eased } else { eased.min(0.85) }
}

/// The launch screen after Play: the same intro, then a progress bar that
/// follows the engine. It stays up until the game takes over.
pub fn launch_overlay(
    ui: &mut Ui,
    w: f32,
    h: f32,
    elapsed: f32,
    progress: f32,
    engine_ready: bool,
    accent: u32,
) {
    // Pressing Play starts the game directly: a still title frame and the bar, no intro.
    film_scene(ui, w, h, 80.0, accent, false);
    // The bar sits at the bottom, over a dark strip so it reads on the landscape.
    let below = h - 66.0;
    let fade = span(elapsed, 1.0, 3.0);
    fill(
        ui,
        0.0,
        below - 12.0,
        w,
        h - below + 12.0,
        tint(INK, (150.0 * fade) as u32),
    );
    // Progress bar: a pixel frame with cells filling left to right.
    let bw = (w - 64.0).clamp(160.0, 420.0);
    let bar = [(w - bw) / 2.0, below, bw, 22.0];
    pixel_surface(ui, bar, accent, 0.0, 0.25 * fade);
    let cells = 24;
    let cell = (bar[2] - 12.0) / cells as f32;
    let progress = progress.clamp(0.0, 1.0);
    for i in 0..cells {
        let lit = (i as f32 + 0.5) / cells as f32 <= progress;
        let sheen = ((elapsed * 14.0 - i as f32).rem_euclid(cells as f32) < 2.0) as u32;
        let colour = if lit {
            lerp(rgb(accent), rgb(0xffffff), 0.25 * sheen as f32)
        } else {
            tint(accent, 36)
        };
        fill(
            ui,
            bar[0] + 6.0 + i as f32 * cell,
            bar[1] + 6.0,
            cell - 2.0,
            bar[3] - 12.0,
            colour,
        );
    }
    let status = format!(
        "Please wait, Minecraft Block Edition is running...  {:.0}%",
        progress * 100.0
    );
    let _ = engine_ready;
    centered(
        ui,
        Face::LauncherRegular,
        12.0,
        [bar[0], bar[1] + bar[3] + 8.0, bar[2], 18.0],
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
        }
    }

    fn layout(size: [u32; 2], play: PlayState) -> (HomeLayout, f32, f32) {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        let mut batch = HudBatch::new(size);
        let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
        let (w, h) = (ui.w, ui.h);
        (home(&mut ui, w, h, 0.0, GOLD, &view(play)), w, h)
    }

    /// Landscape phones, a tablet, a small screen and portrait.
    const SIZES: [[u32; 2]; 5] = [
        [2400, 1080],
        [1600, 720],
        [2560, 1600],
        [1280, 720],
        [1080, 2400],
    ];

    #[test]
    fn every_destination_is_on_screen_and_none_overlap() {
        let all = [
            Hot::Play,
            Hot::Account,
            Hot::Instances,
            Hot::Mods,
            Hot::Wardrobe,
            Hot::Packs,
            Hot::Shaders,
            Hot::Controls,
            Hot::Mouse,
            Hot::Settings,
            Hot::Worlds,
        ];
        for size in SIZES {
            let (layout, w, h) = layout(size, PlayState::Ready);
            for hot in all {
                assert!(
                    layout.targets.iter().any(|(_, x)| *x == hot),
                    "{size:?} lacks {hot:?}"
                );
            }
            // Play, the account chip and exactly the ten menu entries: no more.
            assert_eq!(layout.targets.len(), 2 + MENU.len(), "{size:?}");
            for (i, (a, ah)) in layout.targets.iter().enumerate() {
                assert!(
                    a[0] >= 0.0 && a[1] >= 0.0 && a[0] + a[2] <= w + 0.5 && a[1] + a[3] <= h + 0.5,
                    "{size:?} {ah:?} off screen: {a:?} in {w}x{h}"
                );
                for (b, bh) in &layout.targets[i + 1..] {
                    let overlap = a[0] < b[0] + b[2] - 0.5
                        && b[0] < a[0] + a[2] - 0.5
                        && a[1] < b[1] + b[3] - 0.5
                        && b[1] < a[1] + a[3] - 0.5;
                    assert!(!overlap, "{size:?} {ah:?} {a:?} overlaps {bh:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn play_cannot_be_tapped_while_installing() {
        let (layout, ..) = layout([2400, 1080], PlayState::Installing(0.4));
        assert!(layout.targets.iter().all(|(_, hot)| *hot != Hot::Play));
    }

    #[test]
    fn launch_progress_is_monotone_and_waits_for_the_engine() {
        let mut last = 0.0;
        for i in 0..=40 {
            let p = launch_progress(i as f32 * 0.05, true);
            assert!(p >= last && p <= 1.0);
            last = p;
        }
        assert_eq!(launch_progress(LAUNCH_BAR_SECS, true), 1.0);
        assert!(launch_progress(10.0, false) <= 0.85);
    }

    #[test]
    fn launch_overlay_draws_at_every_size() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        for size in SIZES {
            let mut batch = HudBatch::new(size);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            for t in [0.0, 0.4, 1.0, 2.0, 3.5] {
                launch_overlay(&mut ui, w, h, t, launch_progress(t, true), true, GOLD);
            }
            assert!(!ui.batch_mut().vertices.is_empty());
        }
    }

    #[test]
    fn the_intro_draws_at_every_size_and_every_moment_and_then_finishes() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        for size in SIZES {
            for short in [false, true] {
                let mut batch = HudBatch::new(size);
                let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
                let (w, h) = (ui.w, ui.h);
                let total = if short { INTRO_RETURN_SECS } else { INTRO_SECS };
                // The very first frame is already opaque: nothing flickers through.
                assert!(!launcher_intro(&mut ui, w, h, 0.0, short, GOLD));
                assert!(!ui.batch_mut().vertices.is_empty());
                let mut finished_at = None;
                for step in 0..=60 {
                    let t = total * step as f32 / 50.0;
                    if launcher_intro(&mut ui, w, h, t, short, GOLD) && finished_at.is_none() {
                        finished_at = Some(t);
                    }
                }
                let at = finished_at.expect("the intro must finish by itself");
                assert!((at - total).abs() < total / 40.0 + 1e-3, "{at} vs {total}");
            }
        }
    }

    #[test]
    fn an_intro_frame_stays_light_enough_for_a_weak_phone() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        let mut worst = 0;
        for size in SIZES {
            for step in 0..=240 {
                let mut batch = HudBatch::new(size);
                let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
                let (w, h) = (ui.w, ui.h);
                launcher_intro(&mut ui, w, h, INTRO_SECS * step as f32 / 240.0, false, GOLD);
                worst = worst.max(ui.batch_mut().vertices.len());
            }
        }
        eprintln!("worst intro frame: {worst} vertices");
        assert!(worst < 30_000, "{worst} vertices in one intro frame");
    }

    /// Writes a contact sheet of intro frames (rectangles only; the app icon shows as a
    /// plain square) to the file named by BLOCK_INTRO_PREVIEW. Run with --ignored.
    #[test]
    #[ignore]
    fn write_intro_preview_frames() {
        let Ok(path) = std::env::var("BLOCK_INTRO_PREVIEW") else {
            return;
        };
        let times = [
            2.5f32, 6.0, 9.0, 12.0, 15.0, 17.5, 18.2, 19.5, 23.0, 25.5, 27.0, 27.9, 29.0, 31.0,
            34.0, 39.0,
        ];
        let (sw, sh) = (480usize, 216usize);
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        let mut sheet = vec![0u8; sw * 4 * sh * 4 * 3];
        for (n, &t) in times.iter().enumerate() {
            let mut batch = HudBatch::new([1600, 720]);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            orb_film(&mut ui, w, h, t, GOLD, true);
            let verts = ui.batch_mut().vertices.clone();
            let ext_w = verts.iter().map(|v| v.pos[0]).fold(1.0f32, f32::max);
            let ext_h = verts.iter().map(|v| v.pos[1]).fold(1.0f32, f32::max);
            let mut tile = vec![[24.0f32, 24.0, 24.0]; sw * sh];
            for quad in verts.chunks(6) {
                if quad.len() < 6 {
                    continue;
                }
                let xs = quad.iter().map(|v| v.pos[0]);
                let ys = quad.iter().map(|v| v.pos[1]);
                let (x0, x1) = (
                    xs.clone().fold(f32::MAX, f32::min),
                    xs.fold(f32::MIN, f32::max),
                );
                let (y0, y1) = (
                    ys.clone().fold(f32::MAX, f32::min),
                    ys.fold(f32::MIN, f32::max),
                );
                let c = quad[0].color;
                let (r, g, b, a) = (
                    (c & 0xff) as f32,
                    (c >> 8 & 0xff) as f32,
                    (c >> 16 & 0xff) as f32,
                    (c >> 24) as f32 / 255.0,
                );
                let (r, g, b) = if quad[0].uv[0] > 0.0
                    && quad[0].uv[1] > 0.0
                    && (x1 - x0) > 30.0
                    && (x1 - x0) < 400.0
                    && c == 0xffffffff
                {
                    (200.0, 0.0, 200.0) // an image quad (the app icon)
                } else {
                    (r, g, b)
                };
                let kx = sw as f32 / ext_w;
                let ky = sh as f32 / ext_h;
                for y in (y0 * ky).floor().max(0.0) as usize..((y1 * ky).ceil() as usize).min(sh) {
                    for x in
                        (x0 * kx).floor().max(0.0) as usize..((x1 * kx).ceil() as usize).min(sw)
                    {
                        let px = &mut tile[y * sw + x];
                        *px = [
                            px[0] + (r - px[0]) * a,
                            px[1] + (g - px[1]) * a,
                            px[2] + (b - px[2]) * a,
                        ];
                    }
                }
            }
            let (col, row) = (n % 4, n / 4);
            for y in 0..sh {
                for x in 0..sw {
                    let i = ((row * sh + y) * sw * 4 + col * sw + x) * 3;
                    let p = tile[y * sw + x];
                    sheet[i] = p[0] as u8;
                    sheet[i + 1] = p[1] as u8;
                    sheet[i + 2] = p[2] as u8;
                }
            }
        }
        let file = std::fs::File::create(path).unwrap();
        let mut enc = png::Encoder::new(file, (sw * 4) as u32, (sh * 4) as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&sheet)
            .unwrap();
    }

    #[test]
    fn the_intro_layout_fits_the_screen() {
        for size in SIZES {
            let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
            let mut batch = HudBatch::new(size);
            let ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            let lay = intro_layout(w, h);
            assert!(
                lay.cube_top >= 0.0 && lay.below + 40.0 <= h,
                "{size:?}: {} of {h}",
                lay.below
            );
            let tw = block_width(INTRO_TITLE, lay.title_p);
            assert!(tw <= w, "title wider than the screen at {size:?}");
            assert!(14.0 * lay.px <= w);
            assert!(
                block_width(INTRO_SUB, lay.sub_p) <= w,
                "subtitle wider than the screen at {size:?}"
            );
        }
    }

    #[test]
    fn background_setup_has_two_buttons_on_screen() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        for size in SIZES {
            let mut batch = HudBatch::new(size);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            let [pick, skip] = background_setup(&mut ui, w, h, GOLD);
            for r in [pick, skip] {
                assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= w && r[1] + r[3] <= h);
            }
            assert!(pick[1] + pick[3] <= skip[1], "buttons overlap at {size:?}");
        }
    }

    #[test]
    fn edition_notice_button_is_on_screen() {
        let atlas = HudAtlas::build(std::path::Path::new("/nonexistent/volt-test")).unwrap();
        for size in SIZES {
            let mut batch = HudBatch::new(size);
            let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
            let (w, h) = (ui.w, ui.h);
            let ok = edition_notice(&mut ui, w, h, GOLD);
            assert!(ok[0] >= 0.0 && ok[1] >= 0.0 && ok[0] + ok[2] <= w && ok[1] + ok[3] <= h);
        }
    }
}
