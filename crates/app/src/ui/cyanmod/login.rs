//! Account connection: QR canvas / profile card, then concise status and actions.
use super::{MiApp, theme::*, widgets};
pub(super) use crate::ui::ellipsize_path;
use eframe::Frame;
use egui::{Align, Align2, Color32, Layout, Pos2, Rect, Stroke, Ui, Vec2};

impl MiApp {
    pub(super) fn paint_login(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        frame: Option<&mut Frame>,
    ) {
        self.page_header(
            ui,
            ctx,
            frame,
            "01   账户连接",
            "先连接你的小米账号",
            "一次扫码，让手机与电脑在局域网内相遇。",
        );
        ui.add_space(4.0);
        let (card, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, 350.0), egui::Sense::hover());
        widgets::paint_surface(ui, card, 14, SURFACE, BORDER);
        let left = Rect::from_min_size(
            card.min + Vec2::new(26.0, 0.0),
            Vec2::new(238.0, card.height()),
        );
        let mut l = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(left)
                .layout(Layout::top_down(Align::Center)),
        );
        if let Some(acc) = self.account.clone()
            && !self.show_qr_panel
        {
            l.add_space(34.0);
            let (ar, _) = l.allocate_exact_size(Vec2::splat(102.0), egui::Sense::hover());
            if let Some(tex) = &self.avatar_tex {
                l.painter().circle_filled(ar.center(), 51.0, SURFACE_ALT);
                l.painter().image(
                    tex.id(),
                    ar,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                widgets::avatar(&l, ar);
            }
            l.add_space(18.0);
            l.label(
                egui::RichText::new(acc.display_name())
                    .size(21.0)
                    .color(TEXT),
            );
            l.add_space(8.0);
            l.label(
                egui::RichText::new(format!("小米账号  {}", acc.user_id))
                    .size(11.5)
                    .color(MUTED),
            );
            l.add_space(18.0);
            let (pr, _) = l.allocate_exact_size(Vec2::new(174.0, 28.0), egui::Sense::hover());
            widgets::pill(&l, pr, "●  已连接 · 凭证就绪", GREEN_SOFT, GREEN_TEXT, 11.5);
        } else {
            l.add_space(22.0);
            if let Some(tex) = &self.qr_tex {
                let (qr, _) = l.allocate_exact_size(Vec2::splat(156.0), egui::Sense::hover());
                l.painter().image(
                    tex.id(),
                    qr,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else if self.preview_mode {
                widgets::demo_qr(&mut l, 156.0);
            } else {
                let (qr, _) = l.allocate_exact_size(Vec2::splat(148.0), egui::Sense::hover());
                widgets::paint_surface(&l, qr, 10, SURFACE_ALT, BORDER);
                l.painter().text(
                    qr.center(),
                    Align2::CENTER_CENTER,
                    "登录二维码\n在此处生成",
                    font(13.0),
                    MUTED,
                );
            }
            l.add_space(18.0);
            l.add_sized(
                [220.0, 32.0],
                egui::Label::new(egui::RichText::new(&self.qr_status).size(11.0).color(TEXT2))
                    .wrap(),
            );
            l.add_space(12.0);
            if widgets::secondary(&mut l, "生成 / 刷新扫码二维码", Vec2::new(194.0, 34.0)).clicked()
                && let Some(d) = &self.daemon
            {
                let _ = d.tx.try_send(crate::daemon::DaemonCommand::StartQrLogin);
            }
        }
        let right = Rect::from_min_max(
            Pos2::new(left.right() + 22.0, card.top() + 24.0),
            Pos2::new(card.right() - 26.0, card.bottom() - 24.0),
        );
        let mut r = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(right)
                .layout(Layout::top_down(Align::Min)),
        );
        r.label(
            egui::RichText::new(if self.account.is_some() && !self.show_qr_panel {
                "连接状态"
            } else {
                "使用小米手机或平板扫码"
            })
            .size(16.0)
            .color(TEXT),
        );
        r.add_space(8.0);
        let ready = self.account.is_some() && !self.show_qr_panel;
        r.label(
            egui::RichText::new(if ready {
                "凭证已在本机保存，可以继续设置传输与接收偏好。"
            } else {
                "打开手机的小米互联扫一扫；登录仅限于此设备使用。"
            })
            .size(12.0)
            .color(TEXT2),
        );
        r.add_space(22.0);
        let row = |ui: &mut Ui, label: &str, value: String, dot: egui::Color32| {
            let (rr, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), egui::Sense::hover());
            ui.painter().line_segment(
                [
                    Pos2::new(rr.left(), rr.bottom()),
                    Pos2::new(rr.right(), rr.bottom()),
                ],
                Stroke::new(1.0_f32, DIVIDER),
            );
            ui.painter()
                .circle_filled(Pos2::new(rr.left() + 4.0, rr.center().y), 3.0, dot);
            ui.painter().text(
                Pos2::new(rr.left() + 16.0, rr.center().y),
                Align2::LEFT_CENTER,
                label,
                font(11.0),
                MUTED,
            );
            ui.painter().text(
                Pos2::new(rr.right(), rr.center().y),
                Align2::RIGHT_CENTER,
                value,
                font(12.0),
                TEXT,
            );
        };
        row(
            &mut r,
            "后台服务",
            if ready || self.preview_mode {
                "已就绪".into()
            } else {
                "等待登录".into()
            },
            if ready || self.preview_mode {
                GREEN
            } else {
                MUTED
            },
        );
        row(
            &mut r,
            "附近设备",
            format!("{} 台在线", self.devices.len()),
            if self.devices.is_empty() {
                MUTED
            } else {
                CYAN_TEXT
            },
        );
        row(
            &mut r,
            "跨设备剪贴板",
            if self.config.clipboard_sync_enabled {
                "已开启".into()
            } else {
                "已关闭".into()
            },
            if self.config.clipboard_sync_enabled {
                GREEN
            } else {
                MUTED
            },
        );
        r.add_space(16.0);
        r.label(
            egui::RichText::new("连接后，可在「工作台」调整剪贴板、接收目录和托盘行为。")
                .size(11.0)
                .color(MUTED),
        );

        ui.add_space(12.0);
        if let Some(idx) = widgets::links(ui, CONTENT_W, &["切换账号", "退出登录", "刷新"])
        {
            match idx {
                0 => {
                    self.show_qr_panel = true;
                    if let Some(d) = &self.daemon {
                        let _ = d.tx.try_send(crate::daemon::DaemonCommand::StartQrLogin);
                    }
                }
                1 => {
                    self.avatar_tex = None;
                    self.avatar_loaded_path = None;
                    self.show_qr_panel = false;
                    if let Some(d) = &self.daemon {
                        let _ = d.tx.try_send(crate::daemon::DaemonCommand::Logout);
                    }
                }
                2 => {
                    if let Some(d) = &self.daemon {
                        let _ = d.tx.try_send(crate::daemon::DaemonCommand::RefreshDevices);
                    }
                }
                _ => {}
            }
        }
        ui.add_space(8.0);
        if widgets::primary(ui, "继续：偏好设置   →", CONTENT_W, 44.0).clicked() {
            self.navigate(ctx, super::Screen::Settings, false);
        }
        ui.add_space(12.0);
        Self::quiet_note(ui, "凭据仅保存在本机私有目录 · 零原厂二进制依赖");
    }
}
