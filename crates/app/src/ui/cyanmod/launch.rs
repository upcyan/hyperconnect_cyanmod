//! Launch review: one summary of what the background service will do.
use super::login::ellipsize_path;
use super::{MiApp, theme::*, widgets};
use crate::daemon::DaemonCommand;
use eframe::Frame;
use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Stroke, Ui, Vec2};

impl MiApp {
    pub(super) fn paint_launch(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        frame: Option<&mut Frame>,
    ) {
        self.page_header(
            ui,
            ctx,
            frame,
            "03   启动运行",
            "现在，交给后台就好",
            "确认设置后启动服务，关闭窗口，互传继续运行。",
        );
        ui.add_space(2.0);
        let (banner, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, 108.0), egui::Sense::hover());
        widgets::paint_surface(ui, banner, 12, INK, INK);
        // A restrained descending rise motif echoes the brand's two directional arrows.
        for (i, w) in [0.26f32, 0.38, 0.52, 0.66, 0.82].into_iter().enumerate() {
            let x = banner.right() - 21.0 - (4 - i) as f32 * 15.0;
            let h = banner.height() * w;
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(x, banner.bottom() - h), Vec2::new(7.0, h)),
                CornerRadius::same(3),
                if i == 4 {
                    CYAN
                } else if i == 3 {
                    Color32::from_rgb(33, 169, 185)
                } else {
                    INK_LINE
                },
            );
        }
        ui.painter().circle_filled(
            Pos2::new(banner.left() + 38.0, banner.center().y),
            17.0,
            CYAN,
        );
        let c = Pos2::new(banner.left() + 38.0, banner.center().y);
        let stroke = Stroke::new(2.4_f32, INK);
        ui.painter().line_segment(
            [
                Pos2::new(c.x - 7.0, c.y + 0.5),
                Pos2::new(c.x - 1.5, c.y + 6.0),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                Pos2::new(c.x - 1.5, c.y + 6.0),
                Pos2::new(c.x + 8.0, c.y - 5.5),
            ],
            stroke,
        );
        ui.painter().text(
            Pos2::new(banner.left() + 72.0, banner.top() + 36.0),
            Align2::LEFT_CENTER,
            "服务待命，准备互传",
            bold(18.0),
            ON_DARK,
        );
        ui.painter().text(
            Pos2::new(banner.left() + 72.0, banner.top() + 64.0),
            Align2::LEFT_CENTER,
            "文件传输 · 剪贴板同步 · 托盘入口",
            font(11.5),
            DARK_MUTED,
        );
        ui.add_space(14.0);

        let acc = self
            .account
            .as_ref()
            .map(|a| a.display_name())
            .unwrap_or_else(|| "未登录".into());
        let rows = [
            (
                "账户",
                acc,
                if self.account.is_some() {
                    GREEN_TEXT
                } else {
                    AMBER
                },
            ),
            (
                "接收位置",
                ellipsize_path(&self.config.receive_dir.display().to_string(), 34),
                TEXT,
            ),
            (
                "剪贴板",
                if self.config.clipboard_sync_enabled {
                    "双向同步已开启".into()
                } else {
                    "已关闭".into()
                },
                if self.config.clipboard_sync_enabled {
                    GREEN_TEXT
                } else {
                    MUTED
                },
            ),
            (
                "系统驻留",
                format!(
                    "{} · {}",
                    if self.config.auto_start {
                        "开机自启"
                    } else {
                        "手动启动"
                    },
                    if self.config.show_tray_icon {
                        "托盘可见"
                    } else {
                        "托盘隐藏"
                    }
                ),
                TEXT,
            ),
            (
                "文件接收",
                if self.config.auto_accept_incoming {
                    "自动接收".into()
                } else {
                    "接收前询问".into()
                },
                TEXT,
            ),
        ];
        let (card, _) =
            ui.allocate_exact_size(Vec2::new(CONTENT_W, 46.0 * 5.0 + 1.0), egui::Sense::hover());
        widgets::paint_surface(ui, card, 12, SURFACE, BORDER);
        for (i, (key, value, color)) in rows.into_iter().enumerate() {
            let y = card.top() + i as f32 * 46.0;
            if i > 0 {
                ui.painter().line_segment(
                    [
                        Pos2::new(card.left() + 18.0, y),
                        Pos2::new(card.right() - 18.0, y),
                    ],
                    Stroke::new(1.0_f32, DIVIDER),
                );
            }
            ui.painter().text(
                Pos2::new(card.left() + 18.0, y + 23.0),
                Align2::LEFT_CENTER,
                key,
                font(12.0),
                MUTED,
            );
            ui.painter().text(
                Pos2::new(card.right() - 18.0, y + 23.0),
                Align2::RIGHT_CENTER,
                value,
                font(12.0),
                color,
            );
        }
        ui.add_space(16.0);
        if widgets::primary(ui, "启动服务并关闭窗口", CONTENT_W, 44.0).clicked() {
            self.config.setup_completed = true;
            self.save_config(ctx);
            if let Some(d) = &self.daemon {
                let _ = d.tx.try_send(DaemonCommand::StartService);
            }
            self.feature_hub_mode = true;
            self.screen = super::Screen::Settings;
            self.close_or_hide(ctx);
        }
        ui.add_space(10.0);
        if widgets::links(ui, CONTENT_W, &["← 返回偏好设置"]).is_some() {
            self.navigate(ctx, super::Screen::Settings, false);
        }
        ui.add_space(6.0);
        Self::quiet_note(ui, "关闭窗口不会退出互传 · 随时可从托盘重新打开");
    }
}
