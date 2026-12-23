//! Capture the real egui/Zen `hyperconnect_cyanmod` desktop shell to PNG without opening a window.
//! Run: cargo run -p ui-preview -- <output-dir>
#![allow(dead_code, unused_imports)]
#[path = "../../../crates/app/src/autostart.rs"]
#[allow(dead_code)]
mod autostart;
#[path = "../../../crates/app/src/daemon.rs"]
#[allow(dead_code)]
mod daemon;
#[path = "../../../crates/app/src/diagnostics.rs"]
#[allow(dead_code)]
mod diagnostics;
#[path = "../../../crates/app/src/icon.rs"]
#[allow(dead_code)]
mod icon;
#[path = "../../../crates/app/src/ipc.rs"]
#[allow(dead_code)]
mod ipc;
#[path = "../../../crates/app/src/popup_win32.rs"]
#[allow(dead_code)]
mod popup_win32;
#[path = "../../../crates/app/src/shell_menu.rs"]
#[allow(dead_code)]
mod shell_menu;
#[path = "../../../crates/app/src/single_instance.rs"]
#[allow(dead_code)]
mod single_instance;
#[path = "../../../crates/app/src/tray.rs"]
#[allow(dead_code)]
mod tray;
#[path = "../../../crates/app/src/ui/mod.rs"]
#[allow(dead_code)]
mod ui;
#[path = "../../../crates/app/src/win32_window.rs"]
#[allow(dead_code)]
mod win32_window;

use egui::epaint::{ClippedPrimitive, ImageData, Primitive};
use egui::{Context, Event, PointerButton, Pos2, RawInput, Rect, TextureId, Vec2, ViewportId};
use std::{collections::HashMap, path::PathBuf};
use ui::{MiApp, Screen, SendUiMode};

#[derive(Clone)]
struct Raster {
    w: usize,
    h: usize,
    rgba: Vec<u8>,
}
impl Raster {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            rgba: vec![255; w * h * 4],
        }
    }
    fn blend(&mut self, x: isize, y: isize, rgb: [f32; 3], alpha: f32) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let i = (y as usize * self.w + x as usize) * 4;
        let a = alpha.clamp(0.0, 1.0);
        for c in 0..3 {
            self.rgba[i + c] = (rgb[c] * 255.0 * a + self.rgba[i + c] as f32 * (1.0 - a))
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
    fn save(&self, path: &std::path::Path) -> Result<(), String> {
        let img = image::RgbaImage::from_raw(self.w as u32, self.h as u32, self.rgba.clone())
            .ok_or("pixel buffer")?;
        img.save_with_format(path, image::ImageFormat::Png)
            .map_err(|e| e.to_string())
    }
}
#[derive(Clone)]
struct Tex {
    w: usize,
    h: usize,
    rgba: Vec<u8>,
}
fn sample(tex: &Tex, uv: Pos2) -> [f32; 4] {
    if tex.rgba.get(..4) == Some(&[255, 255, 255, 255])
        && uv.x * tex.w as f32 <= 1.5
        && uv.y * tex.h as f32 <= 1.5
    {
        return [255.0; 4];
    }
    let x = (uv.x.clamp(0.0, 1.0) * tex.w as f32 - 0.5).clamp(0.0, (tex.w - 1) as f32);
    let y = (uv.y.clamp(0.0, 1.0) * tex.h as f32 - 0.5).clamp(0.0, (tex.h - 1) as f32);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(tex.w - 1);
    let y1 = (y0 + 1).min(tex.h - 1);
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let mut out = [0.0; 4];
    for c in 0..4 {
        let at = |px: usize, py: usize| tex.rgba[(py * tex.w + px) * 4 + c] as f32 / 255.0;
        // Font atlas texels are premultiplied: RGB carries coverage; color comes from the vertex.
        out[c] = 255.0
            * ((at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx) * (1.0 - ty)
                + (at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx) * ty);
    }
    out
}
fn edge(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (px - ax) * (by - ay) - (py - ay) * (bx - ax)
}
fn rasterize(
    raster: &mut Raster,
    shapes: Vec<ClippedPrimitive>,
    textures: &HashMap<TextureId, Tex>,
    ppp: f32,
) {
    for cp in shapes {
        let clip = cp.clip_rect;
        let Primitive::Mesh(mesh) = cp.primitive else {
            continue;
        };
        let Some(tex) = textures.get(&mesh.texture_id) else {
            continue;
        };
        for tri in mesh.indices.as_chunks::<3>().0 {
            let vs = [
                &mesh.vertices[tri[0] as usize],
                &mesh.vertices[tri[1] as usize],
                &mesh.vertices[tri[2] as usize],
            ];
            let pts = [
                Pos2::new(vs[0].pos.x * ppp, vs[0].pos.y * ppp),
                Pos2::new(vs[1].pos.x * ppp, vs[1].pos.y * ppp),
                Pos2::new(vs[2].pos.x * ppp, vs[2].pos.y * ppp),
            ];
            // Keep the barycentric coordinates in the same pixel space as the sample center.
            let min_x = pts
                .iter()
                .map(|p| p.x)
                .fold(f32::INFINITY, f32::min)
                .floor()
                .max((clip.min.x * ppp).floor())
                .max(0.0) as isize;
            let max_x = pts
                .iter()
                .map(|p| p.x)
                .fold(f32::NEG_INFINITY, f32::max)
                .ceil()
                .min((clip.max.x * ppp).ceil())
                .min(raster.w as f32) as isize;
            let min_y = pts
                .iter()
                .map(|p| p.y)
                .fold(f32::INFINITY, f32::min)
                .floor()
                .max((clip.min.y * ppp).floor())
                .max(0.0) as isize;
            let max_y = pts
                .iter()
                .map(|p| p.y)
                .fold(f32::NEG_INFINITY, f32::max)
                .ceil()
                .min((clip.max.y * ppp).ceil())
                .min(raster.h as f32) as isize;
            let area = edge(pts[0].x, pts[0].y, pts[1].x, pts[1].y, pts[2].x, pts[2].y);
            if area.abs() < 0.00001 {
                continue;
            }
            for y in min_y..max_y {
                for x in min_x..max_x {
                    let px = x as f32 + 0.5;
                    let py = y as f32 + 0.5;
                    let b0 = edge(pts[1].x, pts[1].y, pts[2].x, pts[2].y, px, py);
                    let b1 = edge(pts[2].x, pts[2].y, pts[0].x, pts[0].y, px, py);
                    let b2 = edge(pts[0].x, pts[0].y, pts[1].x, pts[1].y, px, py);
                    if !((b0 >= 0.0 && b1 >= 0.0 && b2 >= 0.0)
                        || (b0 <= 0.0 && b1 <= 0.0 && b2 <= 0.0))
                    {
                        continue;
                    }
                    let w0 = b0 / area;
                    let w1 = b1 / area;
                    let w2 = b2 / area;
                    let uv = Pos2::new(
                        vs[0].uv.x * w0 + vs[1].uv.x * w1 + vs[2].uv.x * w2,
                        vs[0].uv.y * w0 + vs[1].uv.y * w1 + vs[2].uv.y * w2,
                    );
                    let c0 = vs[0].color.to_array();
                    let c1 = vs[1].color.to_array();
                    let c2 = vs[2].color.to_array();
                    let t = sample(tex, uv);
                    let mut rgb = [0.0; 3];
                    for k in 0..3 {
                        rgb[k] = t[k] / 255.0
                            * ((c0[k] as f32 * w0 + c1[k] as f32 * w1 + c2[k] as f32 * w2) / 255.0);
                    }
                    let a = t[3] / 255.0
                        * ((c0[3] as f32 * w0 + c1[3] as f32 * w1 + c2[3] as f32 * w2) / 255.0);
                    raster.blend(x, y, rgb, a);
                }
            }
        }
    }
}

fn capture(step: u8, click: Option<Pos2>, out: &std::path::Path, dir: &str) -> Result<(), String> {
    let ctx = Context::default();
    let width = ui::WIN_W;
    let height = match step {
        1 => ui::WIN_H_LOGIN,
        2 | 4 | 7 => ui::WIN_H_SETTINGS,
        3 => ui::WIN_H_LAUNCH,
        5 | 8 => ui::WIN_H_SEND,
        6 => ui::WIN_H_SEND_CONTEXT,
        _ => return Err("bad step".into()),
    };
    let (screen, config, files, send_mode) = match step {
        1 => (
            Screen::Login,
            mi_core::AppConfig::default(),
            vec![],
            SendUiMode::InApp,
        ),
        2 => (
            Screen::Settings,
            mi_core::AppConfig {
                receive_dir: PathBuf::from(dir),
                ..Default::default()
            },
            vec![],
            SendUiMode::InApp,
        ),
        3 => (
            Screen::Launch,
            mi_core::AppConfig::default(),
            vec![],
            SendUiMode::InApp,
        ),
        4 => (
            Screen::Settings,
            mi_core::AppConfig::default(),
            vec![],
            SendUiMode::InApp,
        ),
        5 => (
            Screen::SendFiles,
            mi_core::AppConfig::default(),
            vec![
                PathBuf::from("项目资料/季度报告.pdf"),
                PathBuf::from("现场资料/调研照片.jpg"),
                PathBuf::from("项目资料/会议纪要.docx"),
                PathBuf::from("项目资料/预算明细.xlsx"),
                PathBuf::from("项目资料/交接说明.txt"),
                PathBuf::from("项目资料/版本归档.zip"),
            ],
            SendUiMode::InApp,
        ),
        6 => (
            Screen::SendFiles,
            mi_core::AppConfig::default(),
            vec![PathBuf::from("季度报告.pdf")],
            SendUiMode::ContextMenu,
        ),
        7 => (
            Screen::Settings,
            mi_core::AppConfig {
                setup_completed: true,
                ..Default::default()
            },
            vec![],
            SendUiMode::InApp,
        ),
        8 => (
            Screen::SendFiles,
            mi_core::AppConfig::default(),
            vec![PathBuf::from("季度报告.pdf")],
            SendUiMode::InApp,
        ),
        _ => return Err("bad step".into()),
    };
    let mut app = MiApp::from_context(ctx.clone(), config, screen, Some(step), files, send_mode);
    let mut types: HashMap<TextureId, Tex> = HashMap::new();
    let mut raster = Raster::new(width as usize, height as usize);
    for frame in 0..28 {
        let mut raw = RawInput {
            viewport_id: ViewportId::ROOT,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))),
            time: Some(frame as f64 / 60.0),
            focused: true,
            ..Default::default()
        };
        raw.viewports
            .entry(ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(1.0);
        if let Some(p) = click {
            raw.events.push(Event::PointerMoved(p));
            if frame == 21 {
                raw.events.push(Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                });
            }
            if frame == 24 {
                raw.events.push(Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                });
            }
            if frame == 24 {
                raw.events.push(Event::PointerGone);
            }
        }
        let out = ctx.run(raw, |ctx| {
            app.render_shell(ctx, None);
        });
        for (id, delta) in out.textures_delta.set {
            let (w, h) = (delta.image.width(), delta.image.height());
            let rgba: Vec<u8> = match delta.image {
                ImageData::Color(c) => c.pixels.iter().flat_map(|c| c.to_array()).collect(),
                ImageData::Font(f) => f.srgba_pixels(None).flat_map(|c| c.to_array()).collect(),
            };
            if let Some([x, y]) = delta.pos {
                if let Some(t) = types.get_mut(&id) {
                    for j in 0..h {
                        for i in 0..w {
                            t.rgba[((y + j) * t.w + x + i) * 4..((y + j) * t.w + x + i) * 4 + 4]
                                .copy_from_slice(&rgba[(j * w + i) * 4..(j * w + i) * 4 + 4]);
                        }
                    }
                }
            } else {
                types.insert(id, Tex { w, h, rgba });
            }
        }
        if frame == 27 {
            let clipped = ctx.tessellate(out.shapes, out.pixels_per_point);
            rasterize(&mut raster, clipped, &types, out.pixels_per_point);
        }
    }
    raster.save(out)
}
fn main() -> Result<(), String> {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "docs/images/cyanmod".into()),
    );
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dir_str = dir.to_string_lossy().into_owned();
    // Step numbers are the public preview modes; 7 = Post-setup workbench, 8 = context-menu -> in-app transition.
    for (step, name) in [
        (1, "01-login"),
        (2, "02-preferences"),
        (3, "03-launch"),
        (4, "04-diagnostics"),
        (5, "05-send"),
        (6, "06-send-context"),
    ] {
        let out = dir.join(format!("{name}.png"));
        capture(step, None, &out, &dir_str)?;
        println!("captured {}", out.display());
    }
    Ok(())
}
