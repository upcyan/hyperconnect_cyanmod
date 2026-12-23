//! Cyanmod widgets: painter-native controls shared by every screen.
use super::theme::*;
use egui::{Align2, CornerRadius, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

pub fn paint_surface(ui: &Ui, rect: Rect, radius: u8, fill: egui::Color32, stroke: egui::Color32) {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
}

pub fn primary(ui: &mut Ui, label: &str, width: f32, height: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        CYAN_DEEP
    } else if resp.hovered() {
        CYAN_HOVER
    } else {
        CYAN
    };
    let fill = if resp.hovered() { fill } else { CYAN };
    ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, label, font(14.0), INK);
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(11),
            Stroke::new(1.0_f32, CYAN_DEEP),
            StrokeKind::Outside,
        );
    }
    resp
}

pub fn secondary(ui: &mut Ui, label: &str, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    paint_secondary(ui, rect, &resp, label);
    resp
}

pub fn secondary_at(ui: &mut Ui, rect: Rect, label: &str, id: &str) -> Response {
    let resp = ui.interact(rect, ui.id().with(id), Sense::click());
    paint_secondary(ui, rect, &resp, label);
    resp
}

pub fn paint_secondary(ui: &Ui, rect: Rect, resp: &Response, label: &str) {
    let fill = if resp.is_pointer_button_down_on() {
        BORDER
    } else if resp.hovered() {
        SURFACE_ALT
    } else {
        SURFACE
    };
    paint_surface(ui, rect, 8, fill, BORDER);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font(12.5),
        TEXT,
    );
}

/// Right-aligned text link with a generous hit target.
pub fn link_at(ui: &mut Ui, rect: Rect, label: &str, id: impl std::hash::Hash) -> Response {
    let resp = ui.interact(rect, ui.id().with(id), Sense::click());
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font(12.0),
        if resp.hovered() { CYAN_DEEP } else { CYAN_TEXT },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn links(ui: &mut Ui, width: f32, items: &[&str]) -> Option<usize> {
    let (row, _) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::hover());
    let widths: Vec<f32> = items
        .iter()
        .map(|s| {
            ui.painter()
                .layout_no_wrap((*s).into(), font(12.0), TEXT2)
                .size()
                .x
                + 16.0
        })
        .collect();
    let gap = 14.0;
    let total: f32 = widths.iter().sum::<f32>() + gap * items.len().saturating_sub(1) as f32;
    let mut x = row.center().x - total * 0.5;
    let mut hit = None;
    for (i, label) in items.iter().enumerate() {
        let rect = Rect::from_min_size(Pos2::new(x, row.top()), Vec2::new(widths[i], 26.0));
        if link_at(ui, rect, label, ("footer_link", items, i)).clicked() {
            hit = Some(i);
        }
        x += widths[i];
        if i + 1 < items.len() {
            ui.painter()
                .circle_filled(Pos2::new(x + gap * 0.5, row.center().y), 1.5, MUTED);
            x += gap;
        }
    }
    hit
}

pub fn pill(ui: &Ui, rect: Rect, label: &str, fill: egui::Color32, fg: egui::Color32, size: f32) {
    ui.painter()
        .rect_filled(rect, CornerRadius::same((rect.height() * 0.5) as u8), fill);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, label, font(size), fg);
}

/// Shared switch geometry, including the 44 px hit row and animated travel.
pub fn toggle(
    ui: &mut Ui,
    row: Rect,
    pad: f32,
    title: &str,
    sub: &str,
    on: &mut bool,
    id: &str,
) -> bool {
    let w = 40.0;
    let h = 22.0;
    let track = Rect::from_min_size(
        Pos2::new(row.right() - pad - w, row.center().y - h * 0.5),
        Vec2::new(w, h),
    );
    let _ = ui.allocate_rect(row, Sense::hover());
    ui.painter().text(
        Pos2::new(row.left() + pad, row.center().y - 8.0),
        Align2::LEFT_CENTER,
        title,
        font(13.0),
        TEXT,
    );
    ui.painter().text(
        Pos2::new(row.left() + pad, row.center().y + 8.0),
        Align2::LEFT_CENTER,
        sub,
        font(11.0),
        MUTED,
    );
    let resp = ui.interact(row, ui.id().with(id), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *on = !*on;
        changed = true;
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    ui.painter().rect_filled(
        track,
        CornerRadius::same(11),
        if *on { CYAN_TEXT } else { SWITCH_OFF },
    );
    let knob_x = egui::lerp(track.left() + 11.0..=track.right() - 11.0, t);
    ui.painter()
        .circle_filled(Pos2::new(knob_x, track.center().y), 8.0, SURFACE);
    changed
}

pub fn tray_mode(ui: &mut Ui, row: Rect, pad: f32, mode: &mut crate::ui::TrayOpenMode) -> bool {
    use mi_core::config::TrayOpenMode;
    let (title, sub) = ("托盘打开方式", "静默驻留后台，随时回到工作台");
    // Keep the control usable with both pointer and keyboard activation.
    let track = Rect::from_min_size(
        Pos2::new(row.right() - pad - 108.0, row.center().y - 14.0),
        Vec2::new(108.0, 28.0),
    );
    ui.painter().text(
        Pos2::new(row.left() + pad, row.center().y - 8.0),
        Align2::LEFT_CENTER,
        title,
        font(13.0),
        TEXT,
    );
    ui.painter().text(
        Pos2::new(row.left() + pad, row.center().y + 8.0),
        Align2::LEFT_CENTER,
        sub,
        font(11.0),
        MUTED,
    );
    let resp = ui.interact(track, ui.id().with("tray_open_mode_slider"), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        let right = resp
            .interact_pointer_pos()
            .is_some_and(|p| p.x >= track.center().x);
        let next = if right {
            TrayOpenMode::RightClick
        } else {
            TrayOpenMode::DoubleClick
        };
        if next != *mode {
            *mode = next;
            changed = true;
        }
    }
    ui.painter()
        .rect_filled(track, CornerRadius::same(8), SURFACE_ALT);
    ui.painter().rect_stroke(
        track,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, BORDER),
        StrokeKind::Inside,
    );
    let is_right = *mode == TrayOpenMode::RightClick;
    let t = ui.ctx().animate_bool_responsive(resp.id, is_right);
    let thumb = Rect::from_min_size(
        Pos2::new(
            egui::lerp(track.left() + 2.0..=track.left() + 55.0, t),
            track.top() + 2.0,
        ),
        Vec2::new(50.0, 24.0),
    );
    ui.painter()
        .rect_filled(thumb, CornerRadius::same(6), CYAN_SOFT);
    ui.painter().text(
        Pos2::new(track.left() + 28.0, track.center().y),
        Align2::CENTER_CENTER,
        "双击",
        font(11.5),
        if is_right { MUTED } else { CYAN_DEEP },
    );
    ui.painter().text(
        Pos2::new(track.right() - 28.0, track.center().y),
        Align2::CENTER_CENTER,
        "右键",
        font(11.5),
        if is_right { CYAN_DEEP } else { MUTED },
    );
    changed
}

pub fn glyph(ui: &Ui, c: Pos2, device_type: u32, fg: egui::Color32, scale: f32) {
    let stroke = Stroke::new(1.6 * scale.max(1.0), fg);
    match device_type {
        2 => {
            let r = Rect::from_center_size(c, Vec2::new(18.0 * scale, 14.0 * scale));
            ui.painter()
                .rect_stroke(r, CornerRadius::same(3), stroke, StrokeKind::Middle);
            ui.painter()
                .circle_filled(Pos2::new(r.right() - 3.0 * scale, c.y), 1.0 * scale, fg);
        }
        4 | 21 => {
            let screen = Rect::from_center_size(
                Pos2::new(c.x, c.y - 1.5 * scale),
                Vec2::new(18.0 * scale, 12.0 * scale),
            );
            ui.painter()
                .rect_stroke(screen, CornerRadius::same(2), stroke, StrokeKind::Middle);
            ui.painter().line_segment(
                [
                    Pos2::new(c.x - 9.0 * scale, c.y + 7.0 * scale),
                    Pos2::new(c.x + 9.0 * scale, c.y + 7.0 * scale),
                ],
                stroke,
            );
        }
        _ => {
            let r = Rect::from_center_size(c, Vec2::new(12.0 * scale, 20.0 * scale));
            ui.painter()
                .rect_stroke(r, CornerRadius::same(3), stroke, StrokeKind::Middle);
            ui.painter().line_segment(
                [
                    Pos2::new(c.x - 2.0 * scale, r.bottom() - 3.0 * scale),
                    Pos2::new(c.x + 2.0 * scale, r.bottom() - 3.0 * scale),
                ],
                stroke,
            );
        }
    }
}

pub fn avatar(ui: &Ui, rect: Rect) {
    let c = rect.center();
    let r = rect.width() * 0.5;
    ui.painter().circle_filled(c, r, CYAN_SOFT);
    ui.painter()
        .circle_stroke(c, r, Stroke::new(1.0_f32, CYAN_LINE));
    glyph(
        ui,
        Pos2::new(c.x, c.y - r * 0.18),
        1,
        CYAN_TEXT,
        r * 0.045 + 0.5,
    );
}

pub fn demo_qr(ui: &mut Ui, size: f32) {
    let Ok(code) = qrcode::QrCode::new("https://example.com/hyperconnect-cyanmod-demo") else {
        return;
    };
    let matrix = code.to_colors();
    let w = code.width();
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), SURFACE);
    let cell = (size - 16.0) / w as f32;
    for y in 0..w {
        for x in 0..w {
            if matrix[y * w + x] == qrcode::Color::Dark {
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(
                            rect.left() + 8.0 + x as f32 * cell,
                            rect.top() + 8.0 + y as f32 * cell,
                        ),
                        Vec2::splat(cell),
                    ),
                    CornerRadius::ZERO,
                    INK,
                );
            }
        }
    }
}
