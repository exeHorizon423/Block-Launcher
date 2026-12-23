//! Render the VOLT launcher home screen to PNG on the host, with the same
//! drawing code the phone runs, through a small software rasterizer.
//! `cargo run -p horizon-client --no-default-features --example volt_preview -- OUTDIR`

use horizon_client::hud::{HudAtlas, HudBatch, HudVertex};
use horizon_client::ui_theme::{Ui, reset_atlas};
use horizon_client::volt_world::{self as world, HomeView, PlayState};

fn raster(
    atlas: &[u8],
    aw: u32,
    ah: u32,
    tri: &[HudVertex],
    scale: f32,
    out: &mut [u8],
    w: u32,
    h: u32,
) {
    let p: Vec<[f32; 2]> = tri
        .iter()
        .map(|v| [v.pos[0] * scale, v.pos[1] * scale])
        .collect();
    let edge = |a: [f32; 2], b: [f32; 2], x: f32, y: f32| {
        (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
    };
    let area = edge(p[0], p[1], p[2][0], p[2][1]);
    if area == 0.0 {
        return;
    }
    let min_x = p
        .iter()
        .map(|v| v[0])
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as u32;
    let max_x = p
        .iter()
        .map(|v| v[0])
        .fold(f32::MIN, f32::max)
        .ceil()
        .min(w as f32) as u32;
    let min_y = p
        .iter()
        .map(|v| v[1])
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as u32;
    let max_y = p
        .iter()
        .map(|v| v[1])
        .fold(f32::MIN, f32::max)
        .ceil()
        .min(h as f32) as u32;
    let color = tri[0].color.to_le_bytes();
    for y in min_y..max_y {
        for x in min_x..max_x {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let b = [
                edge(p[1], p[2], cx, cy) / area,
                edge(p[2], p[0], cx, cy) / area,
                edge(p[0], p[1], cx, cy) / area,
            ];
            if b.iter().any(|v| *v < -1e-4) {
                continue;
            }
            let u: f32 = (0..3).map(|i| b[i] * tri[i].uv[0]).sum();
            let v: f32 = (0..3).map(|i| b[i] * tri[i].uv[1]).sum();
            let tx = ((u * aw as f32) as u32).min(aw - 1);
            let ty = ((v * ah as f32) as u32).min(ah - 1);
            let t = &atlas[((ty * aw + tx) * 4) as usize..][..4];
            let alpha = t[3] as f32 / 255.0 * color[3] as f32 / 255.0;
            let d = &mut out[((y * w + x) * 4) as usize..][..4];
            for c in 0..3 {
                let src = t[c] as f32 * color[c] as f32 / 255.0;
                d[c] = (src * alpha + d[c] as f32 * (1.0 - alpha)).round() as u8;
            }
            d[3] = 255;
        }
    }
}

enum Screen {
    Home(PlayState),
    Accounts,
    Launch,
}

fn render(path: &str, size: [u32; 2], screen: Screen) {
    reset_atlas();
    let mut atlas =
        HudAtlas::build(std::path::Path::new("/nonexistent/volt-preview")).expect("atlas");
    let mut batch = HudBatch::new(size);
    let scale = batch.scale;
    {
        let mut ui = Ui::mobile(&atlas, &mut batch, (0.0, 0.0));
        let (w, h) = (ui.w, ui.h);
        match screen {
            Screen::Home(play) => {
                world::background(&mut ui, w, h);
                let view = HomeView {
                    player: "Steve",
                    account_kind: "Offline",
                    profile: 0,
                    played: "0 h",
                    play,
                    error: None,
                    note: "",
                    resolution: 75,
                    screen: size,
                };
                world::home(&mut ui, w, h, world::GOLD, &view);
            }
            Screen::Accounts => {
                world::account_choice(&mut ui, w, h, world::GOLD);
            }
            Screen::Launch => world::launch_overlay(&mut ui, w, h, 0.6, world::GOLD),
        }
        ui.finish();
    }
    for patch in batch.patches.drain(..) {
        for row in 0..patch.height {
            let at = (((patch.y + row) * atlas.width + patch.x) * 4) as usize;
            let from = (row * patch.width * 4) as usize;
            let len = (patch.width * 4) as usize;
            atlas.pixels[at..at + len].copy_from_slice(&patch.rgba[from..from + len]);
        }
    }
    let [w, h] = size;
    let mut out = vec![0u8; (w * h * 4) as usize];
    for tri in batch.vertices.chunks_exact(3) {
        raster(
            &atlas.pixels,
            atlas.width,
            atlas.height,
            tri,
            scale,
            &mut out,
            w,
            h,
        );
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path).expect("create png"));
    let mut encoder = png::Encoder::new(file, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .expect("png header")
        .write_image_data(&out)
        .expect("png data");
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".to_owned());
    for (name, size, screen) in [
        (
            "home-landscape",
            [2400, 1080],
            Screen::Home(PlayState::Ready),
        ),
        (
            "home-installing",
            [1600, 720],
            Screen::Home(PlayState::Installing(0.45)),
        ),
        (
            "home-portrait",
            [1080, 2400],
            Screen::Home(PlayState::Download),
        ),
        ("accounts-landscape", [2400, 1080], Screen::Accounts),
        ("accounts-portrait", [1080, 2400], Screen::Accounts),
        ("launch", [2400, 1080], Screen::Launch),
    ] {
        render(&format!("{dir}/volt-{name}.png"), size, screen);
    }
}
