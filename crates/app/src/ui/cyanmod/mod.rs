//! Cyanmod shell and compositor. All screens share one left rail and header grid.
mod launch;
mod login;
mod modals;
mod send;
mod settings;
pub mod theme;
pub mod widgets;

use super::{MiApp, Screen, SendUiMode, WIN_W};
use eframe::Frame;
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Pos2, Rect, Response, Sense, Stroke, Ui, UiBuilder,
    Vec2,
};
use theme::*;

pub(super) fn run_shell(app: &mut MiApp, ctx: &egui::Context, frame: &mut Frame) {
    app.render_shell(ctx, Some(frame));
}

impl MiApp {
    // Deliberately reusable by the software raster review tool; no native window handles are required.
    pub fn render_shell(&mut self, ctx: &egui::Context, frame: Option<&mut Frame>) {
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(WIN_W, self.last_window_h));
        let mut frame = frame;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                ui.painter().rect_filled(window, CornerRadius::ZERO, BG);
                let rail = Rect::from_min_size(Pos2::ZERO, Vec2::new(SIDEBAR_W, window.height()));
                self.paint_rail(ui, ctx, rail, frame.as_deref_mut());
                let body = Rect::from_min_size(
                    Pos2::new(SIDEBAR_W + PAD_X, 0.0),
                    Vec2::new(CONTENT_W, window.height()),
                );
                let mut content = ui.new_child(
                    UiBuilder::new()
                        .max_rect(body)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                content.set_clip_rect(body.intersect(window));
                match self.screen {
                    Screen::Login => self.paint_login(&mut content, ctx, frame.as_deref_mut()),
                    Screen::Settings => {
                        self.paint_settings(&mut content, ctx, frame.as_deref_mut())
                    }
                    Screen::Launch => self.paint_launch(&mut content, ctx, frame.as_deref_mut()),
                    Screen::SendFiles => self.paint_send(&mut content, ctx, frame),
                }
            });
        if self.show_devices_modal || self.show_logs_modal || self.show_diagnostics_modal {
            self.paint_modals(ctx);
        }
    }

    fn paint_rail(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        rail: Rect,
        frame: Option<&mut Frame>,
    ) {
        ui.painter().rect_filled(rail, CornerRadius::ZERO, INK);
        // A slim cyan thread anchors the rail, while the large mark remains the only ornament.
        ui.painter().line_segment(
            [
                Pos2::new(rail.left() + 15.0, rail.top() + 29.0),
                Pos2::new(rail.left() + 15.0, rail.top() + 65.0),
            ],
            Stroke::new(2.0_f32, CYAN),
        );
        paint_brand_mark(
            ui,
            Rect::from_min_size(
                Pos2::new(rail.left() + 26.0, rail.top() + 27.0),
                Vec2::splat(36.0),
            ),
        );
        let brand_x = rail.left() + 70.0;
        ui.painter().text(
            Pos2::new(brand_x, rail.top() + 37.0),
            Align2::LEFT_CENTER,
            "HyperConnect",
            bold(14.5),
            ON_DARK,
        );
        ui.painter().text(
            Pos2::new(brand_x, rail.top() + 53.0),
            Align2::LEFT_CENTER,
            "C Y A N M O D",
            font(8.5),
            CYAN,
        );
        ui.painter().text(
            Pos2::new(rail.left() + 26.0, rail.top() + 84.0),
            Align2::LEFT_CENTER,
            format!("工作台  /  v{}", env!("CARGO_PKG_VERSION")),
            font(10.0),
            DARK_MUTED,
        );

        // The entire rail top is a title-bar drag handle.
        let in_rail_drag = ctx.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer
                    .press_origin()
                    .is_some_and(|p| p.y < 106.0 && p.x < SIDEBAR_W)
        });
        if in_rail_drag {
            self.drag_window(ctx, frame);
        }

        ui.painter().text(
            Pos2::new(rail.left() + 26.0, rail.top() + 137.0),
            Align2::LEFT_CENTER,
            "工作流程",
            font(10.5),
            DARK_MUTED,
        );
        let is_send = self.screen == Screen::SendFiles;
        let labels = [
            ("01", "账户"),
            (
                "02",
                if self.feature_hub_mode {
                    "工作台"
                } else {
                    "偏好设置"
                },
            ),
            ("03", "启动"),
        ];
        let active = match self.screen {
            Screen::Login => 0,
            Screen::Settings => 1,
            Screen::Launch => 2,
            Screen::SendFiles => 3,
        };
        if !is_send {
            for (i, (index, label)) in labels.iter().enumerate() {
                let r = Rect::from_min_size(
                    Pos2::new(rail.left() + 14.0, rail.top() + 156.0 + i as f32 * 48.0),
                    Vec2::new(SIDEBAR_W - 28.0, 42.0),
                );
                let resp = ui.interact(r, ui.id().with(("cyanmod_nav", i)), Sense::click());
                let selected = i == active;
                let fill = if selected {
                    INK_RAISED
                } else if resp.hovered() {
                    Color32::from_rgb(10, 42, 53)
                } else {
                    Color32::TRANSPARENT
                };
                if fill != Color32::TRANSPARENT {
                    ui.painter().rect_filled(r, CornerRadius::same(9), fill);
                }
                if selected {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(r.left(), r.top() + 12.0),
                            Vec2::new(3.0, 18.0),
                        ),
                        CornerRadius::same(2),
                        CYAN,
                    );
                }
                ui.painter().text(
                    Pos2::new(r.left() + 17.0, r.center().y),
                    Align2::LEFT_CENTER,
                    *index,
                    font(10.0),
                    if selected { CYAN } else { DARK_MUTED },
                );
                ui.painter().text(
                    Pos2::new(r.left() + 42.0, r.center().y),
                    Align2::LEFT_CENTER,
                    *label,
                    if selected { bold(13.5) } else { font(13.0) },
                    if selected { ON_DARK } else { DARK_MUTED },
                );
                if resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    match i {
                        0 => self.navigate(ctx, Screen::Login, false),
                        1 => self.open_workbench(ctx),
                        2 => self.navigate(ctx, Screen::Launch, false),
                        _ => {}
                    }
                }
            }
        }
        let tool_label_y = if is_send {
            rail.top() + 154.0
        } else {
            rail.top() + 314.0
        };
        ui.painter().text(
            Pos2::new(rail.left() + 26.0, tool_label_y),
            Align2::LEFT_CENTER,
            "快捷工具",
            font(10.5),
            DARK_MUTED,
        );
        let r = Rect::from_min_size(
            Pos2::new(rail.left() + 14.0, tool_label_y + 18.0),
            Vec2::new(SIDEBAR_W - 28.0, 44.0),
        );
        let resp = ui.interact(r, ui.id().with("cyanmod_nav_send"), Sense::click());
        let selected = is_send;
        let fill = if selected {
            INK_RAISED
        } else if resp.hovered() {
            Color32::from_rgb(10, 42, 53)
        } else {
            Color32::TRANSPARENT
        };
        if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(r, CornerRadius::same(9), fill);
        }
        if selected {
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(r.left(), r.top() + 13.0), Vec2::new(3.0, 18.0)),
                CornerRadius::same(2),
                CYAN,
            );
        }
        draw_send_glyph(
            ui.painter(),
            Pos2::new(r.left() + 24.0, r.center().y),
            if selected { CYAN } else { DARK_MUTED },
        );
        ui.painter().text(
            Pos2::new(r.left() + 43.0, r.center().y),
            Align2::LEFT_CENTER,
            "发送文件",
            if selected { bold(13.5) } else { font(13.0) },
            if selected { ON_DARK } else { DARK_MUTED },
        );
        if resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            self.open_send_from_rail(ctx);
        }
        if is_send {
            let back = Rect::from_min_size(
                Pos2::new(rail.left() + 14.0, tool_label_y + 74.0),
                Vec2::new(SIDEBAR_W - 28.0, 36.0),
            );
            let resp = ui.interact(back, ui.id().with("cyanmod_back_hub"), Sense::click());
            ui.painter().text(
                back.center(),
                Align2::CENTER_CENTER,
                "←  返回工作台",
                font(12.0),
                if resp.hovered() { CYAN } else { DARK_MUTED },
            );
            if resp.hovered() {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                self.open_workbench(ctx);
            }
        }

        // Quiet service signature at the foot of the rail.
        let foot = rail.bottom() - 94.0;
        ui.painter().line_segment(
            [
                Pos2::new(rail.left() + 26.0, foot),
                Pos2::new(rail.right() - 26.0, foot),
            ],
            Stroke::new(1.0_f32, INK_LINE),
        );
        ui.painter()
            .circle_filled(Pos2::new(rail.left() + 30.0, foot + 27.0), 3.5, CYAN);
        ui.painter().text(
            Pos2::new(rail.left() + 42.0, foot + 27.0),
            Align2::LEFT_CENTER,
            "原生 Rust 内核",
            font(11.0),
            ON_DARK,
        );
        ui.painter().text(
            Pos2::new(rail.left() + 26.0, foot + 50.0),
            Align2::LEFT_CENTER,
            "私钥本机保存",
            font(10.5),
            DARK_MUTED,
        );
        ui.painter().text(
            Pos2::new(rail.left() + 26.0, foot + 68.0),
            Align2::LEFT_CENTER,
            "局域网 · 物理网卡直连",
            font(10.5),
            DARK_MUTED,
        );
    }

    fn drag_window(&self, _ctx: &egui::Context, frame: Option<&mut Frame>) {
        #[cfg(target_os = "windows")]
        if let Some(frame) = frame {
            crate::win32_window::begin_drag(frame);
        }
        #[cfg(not(target_os = "windows"))]
        _ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }

    fn open_workbench(&mut self, ctx: &egui::Context) {
        if self.daemon.as_ref().is_some_and(|d| d.is_remote_ipc) {
            crate::ipc::spawn_settings_window();
        } else {
            self.navigate(
                ctx,
                Screen::Settings,
                self.config.setup_completed && !self.preview_mode,
            );
        }
    }

    fn open_send_from_rail(&mut self, ctx: &egui::Context) {
        if self.screen == Screen::SendFiles {
            return;
        }
        if self.daemon.as_ref().is_some_and(|d| d.is_remote_ipc) {
            crate::ipc::spawn_send_window(&[]);
        } else {
            self.send_mode = SendUiMode::InApp;
            self.navigate(ctx, Screen::SendFiles, true);
            if let Some(d) = &self.daemon {
                let _ = d.tx.try_send(crate::daemon::DaemonCommand::RefreshDevices);
            }
        }
    }

    /// Shared page opener: overline, title, supporting sentence, and the window close control.
    pub(super) fn page_header(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        frame: Option<&mut Frame>,
        overline: &str,
        title: &str,
        subtitle: &str,
    ) {
        let origin = ui.min_rect().min;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, 108.0), Sense::hover());
        ui.painter().text(
            Pos2::new(origin.x, origin.y + 28.0),
            Align2::LEFT_CENTER,
            overline,
            font(11.0),
            CYAN_TEXT,
        );
        ui.painter().text(
            Pos2::new(origin.x, origin.y + 57.0),
            Align2::LEFT_CENTER,
            title,
            bold(26.0),
            TEXT,
        );
        ui.painter().text(
            Pos2::new(origin.x, origin.y + 88.0),
            Align2::LEFT_CENTER,
            subtitle,
            font(12.0),
            TEXT2,
        );
        let close_rect = Rect::from_center_size(
            Pos2::new(origin.x + CONTENT_W - 17.0, origin.y + 33.0),
            Vec2::splat(34.0),
        );
        let close = ui.interact(
            close_rect,
            ui.id().with("cyanmod_window_close"),
            Sense::click(),
        );
        let fill = if close.hovered() { RED_SOFT } else { SURFACE };
        ui.painter().circle_filled(close_rect.center(), 17.0, fill);
        if close.has_focus() {
            ui.painter()
                .circle_stroke(close_rect.center(), 18.0, Stroke::new(1.5_f32, CYAN_TEXT));
        }
        let fg = if close.hovered() { RED } else { TEXT2 };
        ui.painter().line_segment(
            [
                Pos2::new(close_rect.center().x - 4.5, close_rect.center().y - 4.5),
                Pos2::new(close_rect.center().x + 4.5, close_rect.center().y + 4.5),
            ],
            Stroke::new(1.6_f32, fg),
        );
        ui.painter().line_segment(
            [
                Pos2::new(close_rect.center().x + 4.5, close_rect.center().y - 4.5),
                Pos2::new(close_rect.center().x - 4.5, close_rect.center().y + 4.5),
            ],
            Stroke::new(1.6_f32, fg),
        );
        if close.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        if close.clicked() {
            self.close_or_hide(ctx);
        }
        let in_header_drag = ctx.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer.press_origin().is_some_and(|p| {
                    p.y < origin.y + 24.0
                        && p.x >= SIDEBAR_W
                        && (p.x < close_rect.left() - 8.0 || p.x > close_rect.right() + 8.0)
                })
        });
        if in_header_drag {
            self.drag_window(ctx, frame);
        }
        let _ = rect;
    }

    pub(super) fn quiet_note(ui: &mut Ui, text: &str) {
        let origin = ui.min_rect().min;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, 24.0), Sense::hover());
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            font(11.0),
            MUTED,
        );
        let _ = origin;
    }
}

fn paint_brand_mark(ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, CornerRadius::same(10), CYAN);
    let c = rect.center();
    let p = ui.painter();
    let s = Stroke::new(2.1_f32, INK);
    p.line_segment([c + Vec2::new(-9.0, -4.0), c + Vec2::new(8.0, -4.0)], s);
    p.line_segment([c + Vec2::new(8.0, -4.0), c + Vec2::new(4.0, -8.0)], s);
    p.line_segment([c + Vec2::new(-8.0, 4.0), c + Vec2::new(9.0, 4.0)], s);
    p.line_segment([c + Vec2::new(-8.0, 4.0), c + Vec2::new(-4.0, 8.0)], s);
}

fn draw_send_glyph(painter: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.6_f32, color);
    let points = [
        c + Vec2::new(-10.0, 1.0),
        c + Vec2::new(10.0, -8.0),
        c + Vec2::new(4.0, 10.0),
        c + Vec2::new(0.0, 2.5),
    ];
    for i in 0..points.len() {
        painter.line_segment([points[i], points[(i + 1) % points.len()]], s);
    }
    painter.line_segment([points[3], points[1]], Stroke::new(1.2_f32, color));
}

pub(super) fn icon_button(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    id: impl std::hash::Hash,
) -> Response {
    let resp = ui.interact(rect, ui.id().with(id), Sense::click());
    widgets::paint_secondary(ui, rect, &resp, label);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}
