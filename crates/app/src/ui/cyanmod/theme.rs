//! Cyanmod visual language: deep-ocean rail, porcelain canvas, signal-cyan accents.
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Visuals};
use std::{path::Path, sync::Arc};

pub const INK: Color32 = Color32::from_rgb(8, 35, 45);
pub const INK_RAISED: Color32 = Color32::from_rgb(13, 48, 59);
pub const INK_LINE: Color32 = Color32::from_rgb(26, 68, 80);
pub const ON_DARK: Color32 = Color32::from_rgb(238, 250, 252);
pub const DARK_MUTED: Color32 = Color32::from_rgb(137, 176, 186);
pub const CYAN: Color32 = Color32::from_rgb(30, 200, 218);
pub const CYAN_HOVER: Color32 = Color32::from_rgb(64, 218, 232);
pub const CYAN_TEXT: Color32 = Color32::from_rgb(6, 116, 132);
pub const CYAN_DEEP: Color32 = Color32::from_rgb(7, 88, 102);
pub const CYAN_SOFT: Color32 = Color32::from_rgb(221, 245, 248);
pub const CYAN_LINE: Color32 = Color32::from_rgb(177, 226, 234);
pub const BG: Color32 = Color32::from_rgb(244, 248, 249);
pub const SURFACE: Color32 = Color32::from_rgb(255, 255, 255);
pub const SURFACE_ALT: Color32 = Color32::from_rgb(238, 244, 246);
pub const BORDER: Color32 = Color32::from_rgb(214, 227, 231);
pub const DIVIDER: Color32 = Color32::from_rgb(229, 237, 240);
pub const TEXT: Color32 = Color32::from_rgb(16, 42, 51);
pub const TEXT2: Color32 = Color32::from_rgb(68, 95, 105);
pub const MUTED: Color32 = Color32::from_rgb(112, 136, 146);
pub const GREEN: Color32 = Color32::from_rgb(13, 148, 116);
pub const GREEN_TEXT: Color32 = Color32::from_rgb(5, 117, 92);
pub const GREEN_SOFT: Color32 = Color32::from_rgb(224, 246, 239);
pub const GREEN_LINE: Color32 = Color32::from_rgb(172, 226, 209);
pub const AMBER: Color32 = Color32::from_rgb(166, 94, 8);
pub const AMBER_SOFT: Color32 = Color32::from_rgb(255, 244, 220);
pub const RED: Color32 = Color32::from_rgb(196, 58, 76);
pub const RED_SOFT: Color32 = Color32::from_rgb(253, 233, 237);
pub const RED_LINE: Color32 = Color32::from_rgb(246, 196, 204);
pub const SWITCH_OFF: Color32 = Color32::from_rgb(190, 205, 212);
pub const SIDEBAR_W: f32 = 180.0;
pub const PAD_X: f32 = 32.0;
pub const CONTENT_W: f32 = crate::ui::WIN_W - SIDEBAR_W - PAD_X * 2.0;

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn install(ctx: &egui::Context) {
    let mut visuals = Visuals::light();
    visuals.window_fill = SURFACE;
    visuals.panel_fill = BG;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    visuals.selection.bg_fill = Color32::from_rgb(183, 232, 240);
    visuals.selection.stroke = Stroke::new(1.0_f32, CYAN_DEEP);
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.animation_time = 0.09;
        style.spacing.item_spacing = egui::vec2(0.0, 0.0);
    });

    // Prefer MiSans where installed, then widely available CJK-capable families.
    let mut candidates: Vec<std::path::PathBuf> = vec![
        r"C:\Windows\Fonts\MiSans-Regular.otf".into(),
        r"C:\Windows\Fonts\MiSans-Normal.otf".into(),
        r"C:\Windows\Fonts\MiSans-Regular.ttf".into(),
    ];
    let windows_fonts =
        std::env::var_os("WINDIR").map(|p| std::path::PathBuf::from(p).join("Fonts"));
    for dir in [
        std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from),
        windows_fonts,
    ]
    .into_iter()
    .flatten()
    {
        candidates.push(dir.join("MiSans-Regular.otf"));
        candidates.push(
            dir.join("Microsoft")
                .join("Windows")
                .join("Fonts")
                .join("MiSans-Regular.otf"),
        );
    }
    candidates.extend([
        std::path::PathBuf::from("/usr/share/fonts/opentype/misans/MiSans-Regular.otf"),
        std::path::PathBuf::from("/usr/share/fonts/truetype/misans/MiSans-Regular.ttf"),
        std::path::PathBuf::from(r"C:\Windows\Fonts\msyh.ttc"),
        std::path::PathBuf::from(r"C:\Windows\Fonts\msyh.ttf"),
        std::path::PathBuf::from(r"C:\Windows\Fonts\simhei.ttf"),
        std::path::PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
        std::path::PathBuf::from("/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc"),
        std::path::PathBuf::from("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc"),
    ]);
    let mut fonts = FontDefinitions::default();
    let mut loaded_cjk = None;
    for path in &candidates {
        if let Ok(bytes) = std::fs::read(path) {
            loaded_cjk = Some(bytes);
            break;
        }
    }
    let bold_paths: [&Path; 5] = [
        Path::new(r"C:\Windows\Fonts\MiSans-Demibold.otf"),
        Path::new(r"C:\Windows\Fonts\MiSans-Semibold.otf"),
        Path::new(r"C:\Windows\Fonts\msyhbd.ttc"),
        Path::new(r"C:\Windows\Fonts\msyhbd.ttf"),
        Path::new("/usr/share/fonts/opentype/misans/MiSans-Demibold.otf"),
    ];
    let bold = bold_paths.iter().find_map(|path| std::fs::read(path).ok());
    if let Some(bytes) = loaded_cjk {
        fonts
            .font_data
            .insert("cyanmod-cjk".into(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "cyanmod-cjk".into());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("cyanmod-cjk".into());
    }
    if let Some(bytes) = bold {
        fonts
            .font_data
            .insert("cyanmod-bold".into(), Arc::new(FontData::from_owned(bytes)));
        fonts.families.insert(
            FontFamily::Name("Cyanmod Bold".into()),
            vec!["cyanmod-bold".into(), "cyanmod-cjk".into()],
        );
    } else if !fonts
        .families
        .contains_key(&FontFamily::Name("Cyanmod Bold".into()))
    {
        fonts.families.insert(
            FontFamily::Name("Cyanmod Bold".into()),
            fonts.families[&FontFamily::Proportional].clone(),
        );
    }
    ctx.set_fonts(fonts);
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Cyanmod Bold".into()))
}
