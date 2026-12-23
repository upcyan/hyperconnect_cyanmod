//! In-window overlays: device roster, running logs, and the complete diagnostics workflow.
use super::{MiApp, Screen, SendUiMode, icon_button, theme::*, widgets};
use crate::daemon::DaemonCommand;
use crate::diagnostics::{self, Severity};
use egui::{
    Align2, Color32, Context, CornerRadius, Frame, Id, Layout, Pos2, Rect, Stroke, Ui, Vec2,
};

impl MiApp {
    pub(super) fn paint_modals(&mut self, ctx: &Context) {
        // egui::Modal owns the dimming backdrop and blocks input to the underlying screens.
        if self.show_devices_modal {
            self.paint_devices_modal(ctx);
        }
        if self.show_logs_modal {
            self.paint_logs_modal(ctx);
        }
        if self.show_diagnostics_modal {
            self.paint_diagnostics_modal(ctx);
        }
    }

    fn dialog(
        &mut self,
        ctx: &Context,
        id: &'static str,
        title: &str,
        subtitle: &str,
        size: Vec2,
        content: impl FnOnce(&mut Self, &mut Ui),
    ) {
        let mut close = false;
        // A modal backdrop is input-blocking; the frame stays centered in the fixed shell viewport.
        let modal = egui::Modal::new(Id::new(id))
            .backdrop_color(Color32::from_rgba_unmultiplied(8, 29, 38, 156))
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(20)),
            );
        let _ = modal.show(ctx, |ui| {
            let inner_origin = ui.min_rect().min;
            ui.set_width(size.x);
            ui.set_height(size.y);
            ui.painter().text(
                inner_origin + Vec2::new(0.0, 17.0),
                Align2::LEFT_CENTER,
                title,
                bold(19.0),
                TEXT,
            );
            if icon_button(
                ui,
                Rect::from_min_size(
                    inner_origin + Vec2::new(size.x - 30.0, 1.0),
                    Vec2::splat(28.0),
                ),
                "×",
                ("modal_close", id),
            )
            .clicked()
            {
                close = true;
            }
            ui.painter().text(
                inner_origin + Vec2::new(0.0, 43.0),
                Align2::LEFT_CENTER,
                subtitle,
                font(11.0),
                TEXT2,
            );
            ui.allocate_space(Vec2::new(size.x, 58.0));
            content(self, ui);
        });
        if close {
            if id == "cyanmod_devices" {
                self.show_devices_modal = false;
            }
            if id == "cyanmod_logs" {
                self.show_logs_modal = false;
            }
            if id == "cyanmod_diag" {
                self.show_diagnostics_modal = false;
            }
        }
    }

    fn paint_devices_modal(&mut self, ctx: &Context) {
        let status = self.session_status.clone();
        let devices = self.devices.clone();
        let peers = self.connected_peers.clone();
        let transfer = self.transfer.clone();
        let mut action: Option<DaemonCommand> = None;
        let mut to_send = false;
        let mut diagnose = false;
        self.dialog(ctx, "cyanmod_devices", "局域网设备", &status, Vec2::new(450.0, 280.0), |app, ui| {
            ui.horizontal(|ui| {
                if widgets::secondary(ui, "重新扫描", Vec2::new(90.0, 28.0)).clicked() { action = Some(DaemonCommand::RefreshDevices); }
                if widgets::secondary(ui, "发送文件", Vec2::new(90.0, 28.0)).clicked() { to_send = true; }
            });
            ui.add_space(10.0);
            if devices.is_empty() {
                widgets::paint_surface(ui, Rect::from_min_size(ui.cursor().min, Vec2::new(450.0, 76.0)), 10, BG, BORDER);
                ui.add_space(78.0);
                ui.label(egui::RichText::new("暂未发现设备。请确认手机与电脑连接着同一局域网，并登录了同一个小米账号。").size(12.0).color(TEXT2));
            } else {
                egui::ScrollArea::vertical().id_salt("devices_list").max_height(168.0).show(ui, |ui| {
                    for ep in &devices {
                        let conn = peers.contains(&(ep.ip, ep.port));
                        Frame::new().fill(BG).corner_radius(CornerRadius::same(9)).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                widgets::glyph(ui, ui.cursor().min+Vec2::new(12.0,16.0), ep.device_type, CYAN_TEXT, 0.85);
                                ui.add_space(16.0);
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&ep.name).size(12.5).color(TEXT));
                                    ui.label(egui::RichText::new(format!("{} · {}:{}", if conn { "已连接" } else { "已发现" }, ep.ip, ep.port)).size(10.5).color(if conn { GREEN_TEXT } else { MUTED }));
                                });
                                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                    if widgets::secondary(ui, "发送文件", Vec2::new(72.0, 27.0)).clicked() { to_send = true; }
                                    if widgets::secondary(ui, "连接", Vec2::new(48.0, 27.0)).clicked() { action = Some(DaemonCommand::ConnectDevice(ep.clone())); }
                                });
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
            }
            if let Some(tr) = &transfer {
                ui.add_space(8.0);
                let ratio = (tr.transferred as f32 / tr.total.max(1) as f32).clamp(0.0, 1.0);
                ui.label(egui::RichText::new(format!("{} · {}", tr.status, tr.filename)).size(11.5).color(if tr.failed { RED } else { TEXT2 }));
                let (rect, _) = ui.allocate_exact_size(Vec2::new(450.0, 8.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(4), SURFACE_ALT);
                ui.painter().rect_filled(Rect::from_min_size(rect.min, Vec2::new((450.0_f32*ratio).max(4.0), 8.0)), CornerRadius::same(4), if tr.failed { RED } else { CYAN_TEXT });
                if tr.failed && widgets::secondary(ui, "解析日志定位原因", Vec2::new(140.0, 28.0)).clicked() { diagnose = true; }
            }
            let _ = app;
        });
        if let Some(cmd) = action
            && let Some(d) = &self.daemon
        {
            let _ = d.tx.try_send(cmd);
        }
        if to_send {
            self.show_devices_modal = false;
            self.send_mode = SendUiMode::InApp;
            self.navigate(ctx, Screen::SendFiles, true);
        }
        if diagnose {
            self.show_devices_modal = false;
            self.start_diagnostics(ctx);
            self.show_diagnostics_modal = true;
        }
    }

    fn paint_logs_modal(&mut self, ctx: &Context) {
        let logs: Vec<String> = self.logs.iter().cloned().collect();
        let mut analyze = false;
        let mut open_logs = false;
        self.dialog(
            ctx,
            "cyanmod_logs",
            "运行日志",
            "最近记录优先 · 最多保留 120 条",
            Vec2::new(480.0, 276.0),
            |_app, ui| {
                Frame::new()
                    .fill(INK)
                    .corner_radius(CornerRadius::same(9))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(480.0);
                        ui.set_height(190.0);
                        egui::ScrollArea::vertical()
                            .id_salt("cyanmod_log_scroll")
                            .max_height(190.0)
                            .show(ui, |ui| {
                                if logs.is_empty() {
                                    ui.label(
                                        egui::RichText::new("暂无运行记录")
                                            .size(12.0)
                                            .color(DARK_MUTED),
                                    );
                                }
                                for line in &logs {
                                    ui.label(
                                        egui::RichText::new(line)
                                            .size(11.0)
                                            .color(ON_DARK)
                                            .monospace(),
                                    );
                                    ui.add_space(4.0);
                                }
                            });
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if widgets::secondary(ui, "解析日志", Vec2::new(90.0, 30.0)).clicked() {
                        analyze = true;
                    }
                    if widgets::secondary(ui, "打开日志目录", Vec2::new(108.0, 30.0)).clicked()
                    {
                        open_logs = true;
                    }
                });
            },
        );
        if analyze {
            self.show_logs_modal = false;
            self.start_diagnostics(ctx);
            self.show_diagnostics_modal = true;
        }
        if open_logs {
            let _ = std::fs::create_dir_all(mi_core::paths::logs_dir());
            let _ = open::that(mi_core::paths::logs_dir());
        }
    }

    fn paint_diagnostics_modal(&mut self, ctx: &Context) {
        let report = self.diag_report.clone();
        let running = self.diag_rx.is_some();
        let timed_out = self.diag_timed_out;
        let copied = self.diag_copied;
        let mut retry = false;
        let mut copy: Option<String> = None;
        let mut open_logs = false;
        let mut email = false;
        self.dialog(
            ctx,
            "cyanmod_diag",
            "日志诊断与反馈",
            "在本机解析传输记录，不上传日志或剪贴板内容",
            Vec2::new(540.0, 410.0),
            |_app, ui| {
                if let Some(rep) = &report {
                    let (bg, fg) = match rep.overall {
                        Severity::Ok => (GREEN_SOFT, GREEN_TEXT),
                        Severity::Warn => (AMBER_SOFT, AMBER),
                        Severity::Error => (RED_SOFT, RED),
                    };
                    let (head, _) =
                        ui.allocate_exact_size(Vec2::new(540.0, 42.0), egui::Sense::hover());
                    widgets::pill(
                        ui,
                        Rect::from_min_size(head.min, Vec2::new(86.0, 26.0)),
                        rep.overall_label(),
                        bg,
                        fg,
                        12.0,
                    );
                    ui.painter().text(
                        Pos2::new(head.left() + 100.0, head.center().y),
                        Align2::LEFT_CENTER,
                        format!(
                            "扫描 {} 行 · {} KB",
                            rep.stats.lines_scanned,
                            rep.log_size_bytes / 1024
                        ),
                        font(11.0),
                        MUTED,
                    );
                    if icon_button(
                        ui,
                        Rect::from_min_size(
                            Pos2::new(head.right() - 84.0, head.top() + 3.0),
                            Vec2::new(84.0, 28.0),
                        ),
                        "重新解析",
                        "diag_refresh",
                    )
                    .clicked()
                    {
                        retry = true;
                    }
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "发现 {} · 建连 {} · 成功 {} · 失败 {} · 36018: {} · 超时 {}",
                            rep.stats.discovered_events,
                            rep.stats.sessions_connected,
                            rep.stats.transfers_completed,
                            rep.stats.transfers_failed,
                            rep.stats.code_36018_count,
                            rep.stats.tcp_timeout_count
                        ))
                        .size(10.5)
                        .color(TEXT2),
                    );
                    ui.add_space(8.0);
                }
                if report.is_none() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        if running {
                            ui.add(egui::Spinner::new().size(26.0).color(CYAN_TEXT));
                            ui.add_space(12.0);
                            ui.label(
                                egui::RichText::new("正在分析本机日志与网络，请稍候…")
                                    .size(12.5)
                                    .color(TEXT2),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new(if timed_out {
                                    "日志诊断超时（15 秒），请重试。"
                                } else {
                                    "尚未生成报告，可重新解析。"
                                })
                                .size(12.5)
                                .color(TEXT2),
                            );
                            ui.add_space(12.0);
                            if widgets::secondary(ui, "重新解析", Vec2::new(92.0, 30.0)).clicked()
                            {
                                retry = true;
                            }
                        }
                    });
                } else if let Some(rep) = &report {
                    egui::ScrollArea::vertical()
                        .id_salt("diag_scroll")
                        .max_height(244.0)
                        .show(ui, |ui| {
                            if rep.issues.is_empty() {
                                Frame::new()
                                    .fill(GREEN_SOFT)
                                    .stroke(Stroke::new(1.0_f32, GREEN_LINE))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(egui::Margin::same(12))
                                    .show(ui, |ui| {
                                        ui.set_width(516.0);
                                        ui.label(
                                            egui::RichText::new("近期日志未检测到典型传输错误")
                                                .size(12.5)
                                                .strong()
                                                .color(GREEN_TEXT),
                                        );
                                        ui.label(
                                            egui::RichText::new(
                                                "如刚刚传输失败，请先复现一次后重新解析。",
                                            )
                                            .size(11.0)
                                            .color(TEXT2),
                                        );
                                    });
                            }
                            for issue in &rep.issues {
                                let (bg, line, fg) = match issue.severity {
                                    Severity::Error => (RED_SOFT, RED_LINE, RED),
                                    Severity::Warn => {
                                        (AMBER_SOFT, Color32::from_rgb(248, 219, 158), AMBER)
                                    }
                                    Severity::Ok => (GREEN_SOFT, GREEN_LINE, GREEN_TEXT),
                                };
                                Frame::new()
                                    .fill(bg)
                                    .stroke(Stroke::new(1.0_f32, line))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(egui::Margin::same(12))
                                    .show(ui, |ui| {
                                        ui.set_width(514.0);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{}（{} 次）",
                                                issue.title, issue.count
                                            ))
                                            .size(12.0)
                                            .strong()
                                            .color(fg),
                                        );
                                        if !issue.evidence.is_empty() {
                                            ui.label(
                                                egui::RichText::new(diagnostics::redact_sensitive(
                                                    &issue.evidence,
                                                ))
                                                .size(10.5)
                                                .color(MUTED),
                                            );
                                        }
                                        ui.add_space(4.0);
                                        ui.label(
                                            egui::RichText::new(format!("原因：{}", issue.cause))
                                                .size(11.0)
                                                .color(TEXT),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "建议：{}",
                                                issue.suggestion
                                            ))
                                            .size(11.0)
                                            .color(TEXT2),
                                        );
                                    });
                                ui.add_space(8.0);
                            }
                            if !rep.env_notes.is_empty() {
                                Frame::new()
                                    .fill(BG)
                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(egui::Margin::same(12))
                                    .show(ui, |ui| {
                                        ui.set_width(514.0);
                                        ui.label(
                                            egui::RichText::new("环境检查")
                                                .size(12.0)
                                                .strong()
                                                .color(TEXT),
                                        );
                                        ui.add_space(4.0);
                                        for note in &rep.env_notes {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "• {}",
                                                    diagnostics::redact_sensitive(note)
                                                ))
                                                .size(11.0)
                                                .color(TEXT2),
                                            );
                                            ui.add_space(2.0);
                                        }
                                    });
                            }
                        });
                }
                if report.is_some() {
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if widgets::primary(
                            ui,
                            if copied {
                                "已复制，可再次复制"
                            } else {
                                "复制脱敏报告"
                            },
                            146.0,
                            34.0,
                        )
                        .clicked()
                            && let Some(rep) = &report
                        {
                            copy = Some(rep.to_feedback_markdown());
                        }
                        if widgets::secondary(ui, "打开日志目录", Vec2::new(108.0, 34.0)).clicked()
                        {
                            open_logs = true;
                        }
                        if widgets::link_at(
                            ui,
                            Rect::from_min_size(ui.cursor().min, Vec2::new(70.0, 34.0)),
                            "邮件反馈",
                            "diag_mail",
                        )
                        .clicked()
                        {
                            email = true;
                        }
                    });
                    ui.add_space(7.0);
                    ui.label(
                        egui::RichText::new("报告由本机生成；公开分享前请人工复核。")
                            .size(10.0)
                            .color(MUTED),
                    );
                }
            },
        );
        if retry {
            self.start_diagnostics(ctx);
        }
        if let Some(md) = copy {
            ctx.copy_text(md);
            self.diag_copied = true;
        }
        if open_logs {
            let _ = std::fs::create_dir_all(mi_core::paths::logs_dir());
            let _ = open::that(mi_core::paths::logs_dir());
        }
        if email {
            let _ = open::that(format!(
                "mailto:lizijin542@gmail.com?subject=HyperConnect%20Cyanmod%20v{}%20Feedback",
                env!("CARGO_PKG_VERSION")
            ));
        }
    }
}
