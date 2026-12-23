//! Feature hub / preferences: grouped controls on a calm two-column content grid.
use super::{MiApp, icon_button, theme::*, widgets};
use crate::daemon::DaemonCommand;
use eframe::Frame;
use egui::{Align2, Pos2, Rect, Stroke, Ui, Vec2};
use std::path::PathBuf;

impl MiApp {
    pub(super) fn paint_settings(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        frame: Option<&mut Frame>,
    ) {
        let (kicker, title, intro) = if self.feature_hub_mode {
            (
                "02   工作台",
                "连接一次，持续在场",
                "调好互传方式，收起窗口后由原生服务继续值守。",
            )
        } else {
            (
                "02   偏好设置",
                "按你的习惯互传",
                "选择文件去哪里、何时提醒，所有改动即时保存。",
            )
        };
        self.page_header(ui, ctx, frame, kicker, title, intro);
        ui.add_space(2.0);
        self.paint_account_strip(ui, ctx);
        ui.add_space(14.0);
        self.paint_receive_card(ui, ctx);
        ui.add_space(14.0);

        let mut dirty = false;
        let gap = 14.0;
        let cw = (CONTENT_W - gap) * 0.5;
        let (row_rect, _) =
            ui.allocate_exact_size(Vec2::new(CONTENT_W, 300.0), egui::Sense::hover());
        let mut left = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_size(row_rect.min, Vec2::new(cw, 302.0))),
        );
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(
            Pos2::new(row_rect.left() + cw + gap, row_rect.top()),
            row_rect.max + Vec2::new(0.0, 2.0),
        )));
        let rh = 44.0;
        let (lcard, _) = left.allocate_exact_size(Vec2::new(cw, 300.0), egui::Sense::hover());
        widgets::paint_surface(&left, lcard, 12, SURFACE, BORDER);
        paint_group_heading(&left, lcard, "互传体验", "CLIPBOARD & RECEIVE");
        let features: [(&str, &str, &mut bool, &str); 5] = [
            (
                "跨设备剪贴板同步",
                "文字与图片实时双向同步",
                &mut self.config.clipboard_sync_enabled,
                "tg_clip",
            ),
            (
                "剪贴板提示卡片",
                "手机复制后，在桌面右下角显示",
                &mut self.config.show_clipboard_popup,
                "tg_clip_popup",
            ),
            (
                "自动接收文件",
                "跳过确认，直接收下来自设备的新文件",
                &mut self.config.auto_accept_incoming,
                "tg_auto_acc",
            ),
            (
                "传输进度卡片",
                "传文件时在右下角显示实时进度",
                &mut self.config.show_transfer_popup,
                "tg_popup",
            ),
            (
                "接收后打开目录",
                "一批文件接收完成后直接打开文件夹",
                &mut self.config.auto_open_folder_on_receive,
                "tg_open_dir",
            ),
        ];
        for (i, (title, sub, val, id)) in features.into_iter().enumerate() {
            let y = lcard.top() + 38.0 + i as f32 * rh;
            if i > 0 {
                left.painter().line_segment(
                    [
                        Pos2::new(lcard.left() + 16.0, y),
                        Pos2::new(lcard.right() - 16.0, y),
                    ],
                    Stroke::new(1.0_f32, DIVIDER),
                );
            }
            dirty |= widgets::toggle(
                &mut left,
                Rect::from_min_size(Pos2::new(lcard.left(), y), Vec2::new(cw, rh)),
                16.0,
                title,
                sub,
                val,
                id,
            );
        }
        left.painter().line_segment(
            [
                Pos2::new(lcard.left() + 16.0, lcard.bottom() - 35.0),
                Pos2::new(lcard.right() - 16.0, lcard.bottom() - 35.0),
            ],
            Stroke::new(1.0_f32, DIVIDER),
        );
        left.painter().circle_filled(
            Pos2::new(lcard.left() + 22.0, lcard.bottom() - 17.0),
            3.0,
            GREEN,
        );
        left.painter().text(
            Pos2::new(lcard.left() + 34.0, lcard.bottom() - 17.0),
            Align2::LEFT_CENTER,
            "改动即时生效并自动保存",
            font(11.0),
            MUTED,
        );

        let (rcard, _) =
            right.allocate_exact_size(Vec2::new(cw, 38.0 + 4.0 * rh), egui::Sense::hover());
        widgets::paint_surface(&right, rcard, 12, SURFACE, BORDER);
        paint_group_heading(&right, rcard, "系统驻留", "TRAY & STARTUP");
        let system: [(&str, &str, &mut bool, &str); 3] = [
            (
                "开机自动启动",
                "登录系统后，静默运行于后台",
                &mut self.config.auto_start,
                "tg_autostart",
            ),
            (
                "显示系统托盘",
                "隐藏窗口时，保留托盘入口",
                &mut self.config.show_tray_icon,
                "tg_tray",
            ),
            (
                "右键发送入口",
                "资源管理器「发送到」与更多选项",
                &mut self.config.show_shell_menu,
                "tg_shell_menu",
            ),
        ];
        for (i, (title, sub, val, id)) in system.into_iter().enumerate() {
            let y = rcard.top() + 38.0 + i as f32 * rh;
            if i > 0 {
                right.painter().line_segment(
                    [
                        Pos2::new(rcard.left() + 16.0, y),
                        Pos2::new(rcard.right() - 16.0, y),
                    ],
                    Stroke::new(1.0_f32, DIVIDER),
                );
            }
            dirty |= widgets::toggle(
                &mut right,
                Rect::from_min_size(Pos2::new(rcard.left(), y), Vec2::new(cw, rh)),
                16.0,
                title,
                sub,
                val,
                id,
            );
        }
        let y = rcard.top() + 38.0 + 3.0 * rh;
        right.painter().line_segment(
            [
                Pos2::new(rcard.left() + 16.0, y),
                Pos2::new(rcard.right() - 16.0, y),
            ],
            Stroke::new(1.0_f32, DIVIDER),
        );
        dirty |= widgets::tray_mode(
            &mut right,
            Rect::from_min_size(Pos2::new(rcard.left(), y), Vec2::new(cw, rh)),
            16.0,
            &mut self.config.tray_open_mode,
        );
        if dirty {
            self.save_config(ctx);
        }

        right.add_space(10.0);
        let (dcard, _) = right.allocate_exact_size(Vec2::new(cw, 80.0), egui::Sense::hover());
        widgets::paint_surface(&right, dcard, 12, SURFACE, BORDER);
        right.painter().circle_filled(
            Pos2::new(dcard.left() + 19.0, dcard.top() + 26.0),
            4.0,
            if self.devices.is_empty() {
                MUTED
            } else {
                GREEN
            },
        );
        right.painter().text(
            Pos2::new(dcard.left() + 31.0, dcard.top() + 24.0),
            Align2::LEFT_CENTER,
            "附近的小米设备",
            font(12.5),
            TEXT,
        );
        right.painter().text(
            Pos2::new(dcard.left() + 19.0, dcard.top() + 47.0),
            Align2::LEFT_CENTER,
            if self.devices.is_empty() {
                "等待同一局域网内的小米设备".into()
            } else {
                format!("{} 台在线 · 同一局域网内可互传", self.devices.len())
            },
            font(11.0),
            MUTED,
        );
        right.painter().text(
            Pos2::new(dcard.left() + 19.0, dcard.top() + 65.0),
            Align2::LEFT_CENTER,
            "发现方式：mDNS 自动扫描",
            font(10.0),
            MUTED,
        );
        if icon_button(
            &mut right,
            Rect::from_min_size(
                Pos2::new(dcard.right() - 77.0, dcard.center().y - 14.0),
                Vec2::new(60.0, 28.0),
            ),
            "查看 →",
            "open_devices",
        )
        .clicked()
        {
            self.show_devices_modal = true;
            if let Some(d) = &self.daemon {
                let _ = d.tx.try_send(DaemonCommand::RefreshDevices);
            }
        }

        // One consistent footer: save/continue first, optional management links below.
        ui.add_space(12.0);
        let (cta, tip) = if self.feature_hub_mode {
            ("保存并收起至后台", "保存设置后，原生服务会留在托盘继续值守")
        } else {
            (
                "下一步：启动运行",
                "所有偏好已自动保存，下一步确认并启动服务",
            )
        };
        Self::quiet_note(ui, tip);
        ui.add_space(10.0);
        if widgets::primary(ui, &format!("{cta}   →"), CONTENT_W, 40.0).clicked() {
            self.save_config(ctx);
            if self.feature_hub_mode {
                self.close_or_hide(ctx);
            } else {
                self.navigate(ctx, super::Screen::Launch, false);
            }
        }
        ui.add_space(7.0);
        let tools: &[&str] = if self.feature_hub_mode {
            &["局域网设备", "解析日志", "运行日志", "退出程序"]
        } else {
            &["← 返回账号登录", "解析日志", "运行日志", "退出程序"]
        };
        if let Some(index) = widgets::links(ui, CONTENT_W, tools) {
            match tools[index] {
                "退出程序" => {
                    self.persist_window_pos_sync(ctx);
                    if let Some(d) = &self.daemon {
                        d.send_shutdown_and_flush(std::time::Duration::from_millis(800));
                    }
                    self.allow_quit = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                "解析日志" => {
                    self.start_diagnostics(ctx);
                    self.show_diagnostics_modal = true;
                }
                "运行日志" => {
                    self.show_logs_modal = true;
                }
                "局域网设备" => {
                    self.show_devices_modal = true;
                    if let Some(d) = &self.daemon {
                        let _ = d.tx.try_send(DaemonCommand::RefreshDevices);
                    }
                }
                "← 返回账号登录" => self.navigate(ctx, super::Screen::Login, false),
                _ => {}
            }
        }
        ui.add_space(16.0);
        ui.label(
            egui::RichText::new(format!(
                "HyperConnect Cyanmod  ·  v{}",
                env!("CARGO_PKG_VERSION")
            ))
            .size(10.0)
            .color(MUTED),
        );
        ui.allocate_space(Vec2::new(CONTENT_W, 0.0));
    }

    fn paint_account_strip(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let (strip, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, 38.0), egui::Sense::hover());
        widgets::paint_surface(ui, strip, 10, SURFACE_ALT, BORDER);
        let linked = self.account.is_some();
        ui.painter().circle_filled(
            Pos2::new(strip.left() + 18.0, strip.center().y),
            3.5,
            if linked { GREEN } else { MUTED },
        );
        let msg = self
            .account
            .as_ref()
            .map(|a| format!("{}  ·  账号已连接", a.display_name()))
            .unwrap_or_else(|| "尚未登录小米账号".into());
        ui.painter().text(
            Pos2::new(strip.left() + 30.0, strip.center().y),
            Align2::LEFT_CENTER,
            msg,
            font(12.0),
            TEXT,
        );
        if icon_button(
            ui,
            Rect::from_min_size(
                Pos2::new(strip.right() - 111.0, strip.top() + 5.0),
                Vec2::new(100.0, 28.0),
            ),
            "账号与登录 →",
            "account_strip_link",
        )
        .clicked()
        {
            self.navigate(ctx, super::Screen::Login, false);
        }
    }

    fn paint_receive_card(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let (card, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, 152.0), egui::Sense::hover());
        widgets::paint_surface(ui, card, 12, SURFACE, BORDER);
        let x = card.left() + 18.0;
        ui.painter()
            .circle_filled(Pos2::new(x + 3.0, card.top() + 23.0), 3.0, CYAN_TEXT);
        ui.painter().text(
            Pos2::new(x + 13.0, card.top() + 23.0),
            Align2::LEFT_CENTER,
            "接收与发送",
            font(12.5),
            TEXT,
        );
        ui.painter().text(
            Pos2::new(card.right() - 18.0, card.top() + 23.0),
            Align2::RIGHT_CENTER,
            if self.dir_exists {
                "●  目录可用"
            } else {
                "○  将自动创建"
            },
            font(11.0),
            if self.dir_exists { GREEN_TEXT } else { AMBER },
        );
        let field = Rect::from_min_size(
            Pos2::new(x, card.top() + 42.0),
            Vec2::new(card.width() - 36.0 - 76.0, 36.0),
        );
        widgets::paint_surface(ui, field, 8, SURFACE_ALT, BORDER);
        let mut edit_ui =
            ui.new_child(egui::UiBuilder::new().max_rect(field.shrink2(Vec2::new(10.0, 2.0))));
        let te = egui::TextEdit::singleline(&mut self.path_text)
            .desired_width(field.width() - 20.0)
            .font(font(12.5))
            .text_color(TEXT)
            .vertical_align(egui::Align::Center)
            .frame(false)
            .margin(egui::Margin::symmetric(0, 6));
        let edit_resp = edit_ui.add_sized(Vec2::new(field.width() - 20.0, 28.0), te);
        if edit_resp.changed() {
            self.config.receive_dir = PathBuf::from(&self.path_text);
            self.schedule_dir_exists_check(ctx, 250);
        }
        if edit_resp.lost_focus() {
            let typed = PathBuf::from(&self.path_text);
            if self.config.receive_dir != typed {
                self.config.receive_dir = typed;
            }
            self.save_config(ctx);
        }
        if widgets::secondary_at(
            ui,
            Rect::from_min_size(
                Pos2::new(field.right() + 8.0, field.top()),
                Vec2::new(68.0, 36.0),
            ),
            "浏览...",
            "browse_dir",
        )
        .clicked()
            && let Some(dir) = rfd::FileDialog::new().pick_folder()
        {
            self.path_text = dir.display().to_string();
            self.config.receive_dir = dir;
            self.save_config(ctx);
        }
        ui.painter().text(
            Pos2::new(x, card.top() + 95.0),
            Align2::LEFT_CENTER,
            "接收目录",
            font(11.0),
            MUTED,
        );
        let open_r = Rect::from_min_size(
            Pos2::new(card.right() - 103.0, card.top() + 82.0),
            Vec2::new(86.0, 26.0),
        );
        if icon_button(ui, open_r, "打开文件夹", "open_receive_dir").clicked() {
            let _ = std::fs::create_dir_all(&self.config.receive_dir);
            let _ = open::that(&self.config.receive_dir);
        }
        if self.feature_hub_mode
            && widgets::secondary_at(
                ui,
                Rect::from_min_size(
                    Pos2::new(card.right() - 187.0, card.top() + 81.0),
                    Vec2::new(76.0, 28.0),
                ),
                "发文件",
                "hub_send",
            )
            .clicked()
        {
            if self.daemon.as_ref().is_some_and(|d| d.is_remote_ipc) {
                crate::ipc::spawn_send_window(&[]);
            } else {
                self.send_mode = super::SendUiMode::InApp;
                self.navigate(ctx, super::Screen::SendFiles, true);
                if let Some(d) = &self.daemon {
                    let _ = d.tx.try_send(DaemonCommand::RefreshDevices);
                }
            }
        }

        let presets = self.dir_presets.clone();
        let mut preset_click = None;
        let gap = 8.0;
        let avail = card.right() - 24.0 - x - if self.feature_hub_mode { 196.0 } else { 0.0 };
        let pw = ((avail - gap * 3.0) / 4.0).max(68.0);
        for (i, (label, path)) in presets.into_iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(x + i as f32 * (pw + gap), card.top() + 118.0),
                Vec2::new(pw, 24.0),
            );
            let resp = ui.interact(r, ui.id().with(("preset_dir", i)), egui::Sense::click());
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                font(10.5),
                if resp.hovered() { CYAN_DEEP } else { TEXT2 },
            );
            if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                preset_click = Some(path);
            }
        }
        if let Some(path) = preset_click {
            self.path_text = path.display().to_string();
            self.config.receive_dir = path;
            self.save_config(ctx);
        }
    }
}

fn paint_group_heading(ui: &Ui, card: Rect, title: &str, caption: &str) {
    ui.painter().circle_filled(
        Pos2::new(card.left() + 19.0, card.top() + 19.0),
        3.0,
        CYAN_TEXT,
    );
    ui.painter().text(
        Pos2::new(card.left() + 30.0, card.top() + 19.0),
        Align2::LEFT_CENTER,
        title,
        font(13.0),
        TEXT,
    );
    ui.painter().text(
        Pos2::new(card.right() - 16.0, card.top() + 19.0),
        Align2::RIGHT_CENTER,
        caption,
        font(8.5),
        MUTED,
    );
    ui.painter().line_segment(
        [
            Pos2::new(card.left(), card.top() + 38.0),
            Pos2::new(card.right(), card.top() + 38.0),
        ],
        Stroke::new(1.0_f32, DIVIDER),
    );
}
