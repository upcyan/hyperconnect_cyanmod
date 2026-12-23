//! Send workspace: file tray, one-click device orbs, and the brief completion state.
use super::login::ellipsize_path;
use super::{MiApp, SendUiMode, icon_button, theme::*, widgets};
use crate::daemon::DaemonCommand;
use eframe::Frame;
use egui::{Align2, CornerRadius, Pos2, Rect, Sense, Stroke, Ui, Vec2};

impl MiApp {
    pub(super) fn paint_send(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        frame: Option<&mut Frame>,
    ) {
        if self.paint_completion(ui, ctx) {
            return;
        }
        let is_ctx = self.send_mode == SendUiMode::ContextMenu;
        if !is_ctx {
            let dropped: Vec<_> = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            });
            for p in dropped {
                if !self.send_queue.contains(&p) {
                    self.send_queue.push(p);
                }
            }
        }
        let hovering = !is_ctx && ctx.input(|i| !i.raw.hovered_files.is_empty());
        let subtitle = if is_ctx {
            "已收到资源管理器选择，点选设备即可投递。"
        } else {
            "把文件放在这里，点一下想投递的设备。"
        };
        self.page_header(
            ui,
            ctx,
            frame,
            "03   发送文件",
            "把文件递给附近的设备",
            subtitle,
        );
        ui.add_space(2.0);
        self.paint_queue(ui, is_ctx, hovering);
        ui.add_space(12.0);
        self.paint_devices(ui, ctx, is_ctx);
        if let Some(tr) = &self.transfer
            && !tr.done
            && tr.direction.starts_with("发送")
        {
            ui.add_space(10.0);
            let ratio = (tr.transferred as f32 / tr.total.max(1) as f32).clamp(0.0, 1.0);
            let (bar, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, 22.0), Sense::hover());
            widgets::paint_surface(ui, bar, 6, SURFACE_ALT, BORDER);
            if ratio > 0.01 {
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        bar.min,
                        Vec2::new((CONTENT_W * ratio).max(8.0), bar.height()),
                    ),
                    CornerRadius::same(6),
                    CYAN_TEXT,
                );
            }
            ui.painter().text(
                bar.center(),
                Align2::CENTER_CENTER,
                format!("{} · {}%", tr.status, (ratio * 100.0).round() as i32),
                font(11.0),
                TEXT,
            );
        }
        ui.add_space(10.0);
        Self::quiet_note(ui, "优先通过物理网卡直连 · 文件不会经过云端");
    }

    fn paint_completion(&mut self, ui: &mut Ui, ctx: &egui::Context) -> bool {
        let Some((ok, detail, expires)) = self.send_result_overlay.clone() else {
            return false;
        };
        let left = expires.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            self.send_result_overlay = None;
            self.transfer = None;
            if self.send_mode == SendUiMode::ContextMenu {
                self.send_mode = SendUiMode::InApp;
                self.sync_window_height(ctx, self.send_mode.window_height());
            }
            return false;
        }
        ctx.request_repaint_after(left.min(std::time::Duration::from_millis(120)));
        let area = Rect::from_min_size(
            ui.min_rect().min,
            Vec2::new(CONTENT_W, ui.available_height()),
        );
        let c = Pos2::new(area.center().x, area.top() + 153.0);
        ui.painter()
            .circle_filled(c, 37.0, if ok { CYAN_SOFT } else { RED_SOFT });
        ui.painter()
            .circle_filled(c, 28.0, if ok { CYAN_TEXT } else { RED });
        let stroke = Stroke::new(3.2_f32, SURFACE);
        if ok {
            ui.painter().line_segment(
                [c + Vec2::new(-11.0, 0.0), c + Vec2::new(-3.0, 8.0)],
                stroke,
            );
            ui.painter().line_segment(
                [c + Vec2::new(-3.0, 8.0), c + Vec2::new(12.0, -8.0)],
                stroke,
            );
        } else {
            ui.painter()
                .line_segment([c + Vec2::new(-9.0, -9.0), c + Vec2::new(9.0, 9.0)], stroke);
            ui.painter()
                .line_segment([c + Vec2::new(9.0, -9.0), c + Vec2::new(-9.0, 9.0)], stroke);
        }
        ui.painter().text(
            Pos2::new(c.x, c.y + 72.0),
            Align2::CENTER_CENTER,
            if ok { "发送成功" } else { "发送失败" },
            bold(23.0),
            TEXT,
        );
        let message = if !detail.is_empty() {
            ellipsize_path(&detail, 36)
        } else if ok {
            "文件已送达对方设备".into()
        } else {
            "请稍后重试，或打开日志诊断".into()
        };
        ui.painter().text(
            Pos2::new(c.x, c.y + 104.0),
            Align2::CENTER_CENTER,
            message,
            font(12.0),
            TEXT2,
        );
        let line_x = c.x - 35.0;
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(line_x, c.y + 132.0), Vec2::new(70.0, 3.0)),
            CornerRadius::same(2),
            BORDER,
        );
        let progress = 1.0 - (left.as_secs_f32() / 2.0).clamp(0.0, 1.0);
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(line_x, c.y + 132.0),
                Vec2::new((70.0_f32 * progress).max(3.0), 3.0),
            ),
            CornerRadius::same(2),
            if ok { CYAN_TEXT } else { RED },
        );
        true
    }

    fn paint_queue(&mut self, ui: &mut Ui, is_ctx: bool, hovering: bool) {
        let card_h = if is_ctx {
            if self.send_queue.len() <= 1 {
                72.0
            } else {
                142.0
            }
        } else {
            186.0
        };
        let (card, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, card_h), Sense::hover());
        widgets::paint_surface(
            ui,
            card,
            12,
            if hovering { CYAN_SOFT } else { SURFACE },
            if hovering { CYAN_TEXT } else { BORDER },
        );
        let title = if is_ctx {
            if self.send_queue.len() <= 1 {
                "当前文件".into()
            } else {
                format!("当前所选 · {} 项", self.send_queue.len())
            }
        } else if self.send_queue.is_empty() {
            "待发送文件".into()
        } else {
            format!("待发送 · {} 项", self.send_queue.len())
        };
        ui.painter().text(
            Pos2::new(card.left() + 18.0, card.top() + 21.0),
            Align2::LEFT_CENTER,
            title,
            font(12.5),
            TEXT,
        );
        if !self.send_queue.is_empty()
            && !is_ctx
            && icon_button(
                ui,
                Rect::from_min_size(
                    Pos2::new(card.right() - 74.0, card.top() + 7.0),
                    Vec2::new(56.0, 28.0),
                ),
                "清空",
                "send_clear",
            )
            .clicked()
        {
            self.send_queue.clear();
        }
        let list_bottom = if is_ctx {
            card.bottom() - 10.0
        } else {
            card.bottom() - 46.0
        };
        let list = Rect::from_min_max(
            Pos2::new(card.left() + 18.0, card.top() + 40.0),
            Pos2::new(card.right() - 18.0, list_bottom),
        );
        if self.send_queue.is_empty() {
            widgets::paint_surface(ui, list, 8, SURFACE_ALT, BORDER);
            ui.painter().text(
                list.center(),
                Align2::CENTER_CENTER,
                "拖拽文件或文件夹到这里",
                font(12.0),
                TEXT2,
            );
        } else {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
            let mut remove = None;
            let row_h = if is_ctx { 23.0 } else { 25.0 };
            egui::ScrollArea::vertical()
                .id_salt("cyanmod_queue_scroll")
                .max_height(list.height())
                .show(&mut child, |ui| {
                    for (i, path) in self.send_queue.iter().enumerate() {
                        let (row, _) = ui.allocate_exact_size(
                            Vec2::new(list.width() - 7.0, row_h),
                            Sense::hover(),
                        );
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path.display().to_string());
                        if is_ctx {
                            ui.painter().text(
                                Pos2::new(row.left(), row.center().y),
                                Align2::LEFT_CENTER,
                                ellipsize_path(&name, 36),
                                font(12.0),
                                TEXT,
                            );
                        } else {
                            ui.painter().rect_filled(
                                Rect::from_center_size(
                                    Pos2::new(row.left() + 10.0, row.center().y),
                                    Vec2::new(20.0, 24.0),
                                ),
                                CornerRadius::same(4),
                                CYAN_SOFT,
                            );
                            widgets::glyph(
                                ui,
                                Pos2::new(row.left() + 10.0, row.center().y),
                                4,
                                CYAN_TEXT,
                                0.62,
                            );
                            let meta = std::fs::metadata(path)
                                .ok()
                                .map(|m| {
                                    if m.is_dir() {
                                        "文件夹".into()
                                    } else {
                                        crate::daemon::format_bytes(m.len())
                                    }
                                })
                                .unwrap_or_else(|| "预览".into());
                            let remove_rect = Rect::from_center_size(
                                Pos2::new(row.right() - 10.0, row.center().y),
                                Vec2::new(24.0, 24.0),
                            );
                            let x = ui.interact(
                                remove_rect,
                                ui.id().with(("send_remove", i)),
                                Sense::click(),
                            );
                            ui.painter().text(
                                remove_rect.center(),
                                Align2::CENTER_CENTER,
                                "×",
                                font(17.0),
                                if x.hovered() { RED } else { MUTED },
                            );
                            if x.clicked() {
                                remove = Some(i);
                            }
                            ui.painter().text(
                                Pos2::new(row.right() - 32.0, row.center().y),
                                Align2::RIGHT_CENTER,
                                meta,
                                font(10.5),
                                MUTED,
                            );
                            ui.painter().line_segment(
                                [
                                    Pos2::new(row.left() + 29.0, row.center().y),
                                    Pos2::new(row.right() - 84.0, row.center().y),
                                ],
                                Stroke::new(1.0_f32, BG),
                            );
                            ui.painter().text(
                                Pos2::new(row.left() + 32.0, row.center().y),
                                Align2::LEFT_CENTER,
                                ellipsize_path(&name, 40),
                                font(12.0),
                                TEXT,
                            );
                        }
                    }
                });
            if let Some(i) = remove {
                self.send_queue.remove(i);
            }
        }
        if !is_ctx {
            let bw = (card.width() - 36.0 - 8.0) * 0.5;
            let y = card.bottom() - 38.0;
            // Shortcuts sit below the filename list, with the same geometry as standard secondary buttons.
            if widgets::secondary_at(
                ui,
                Rect::from_min_size(Pos2::new(card.left() + 18.0, y), Vec2::new(bw, 28.0)),
                "＋ 添加文件...",
                "btn_add_files",
            )
            .clicked()
                && let Some(files) = rfd::FileDialog::new().pick_files()
            {
                for p in files {
                    if !self.send_queue.contains(&p) {
                        self.send_queue.push(p);
                    }
                }
            }
            if widgets::secondary_at(
                ui,
                Rect::from_min_size(
                    Pos2::new(card.left() + 18.0 + bw + 8.0, y),
                    Vec2::new(bw, 28.0),
                ),
                "＋ 添加文件夹...",
                "btn_add_folder",
            )
            .clicked()
                && let Some(dir) = rfd::FileDialog::new().pick_folder()
                && !self.send_queue.contains(&dir)
            {
                self.send_queue.push(dir);
            }
        }
    }

    fn paint_devices(&mut self, ui: &mut Ui, ctx: &egui::Context, is_ctx: bool) {
        let h = 198.0;
        let (card, _) = ui.allocate_exact_size(Vec2::new(CONTENT_W, h), Sense::hover());
        widgets::paint_surface(ui, card, 12, SURFACE, BORDER);
        let heading = if self.devices.is_empty() {
            "附近的小米设备".to_string()
        } else {
            format!("选择接收设备 · {} 台", self.devices.len())
        };
        ui.painter().text(
            Pos2::new(card.left() + 18.0, card.top() + 23.0),
            Align2::LEFT_CENTER,
            heading,
            font(13.0),
            TEXT,
        );
        if icon_button(
            ui,
            Rect::from_min_size(
                Pos2::new(card.right() - 85.0, card.top() + 8.0),
                Vec2::new(68.0, 28.0),
            ),
            "刷新",
            "send_refresh_dev",
        )
        .clicked()
            && let Some(d) = &self.daemon
        {
            let _ = d.tx.try_send(DaemonCommand::RefreshDevices);
        }
        ui.painter().line_segment(
            [
                Pos2::new(card.left() + 18.0, card.top() + 42.0),
                Pos2::new(card.right() - 18.0, card.top() + 42.0),
            ],
            Stroke::new(1.0_f32, DIVIDER),
        );
        let area = Rect::from_min_max(
            Pos2::new(card.left() + 14.0, card.top() + 46.0),
            Pos2::new(card.right() - 14.0, card.bottom() - 8.0),
        );
        let _ = is_ctx;
        if self.devices.is_empty() {
            ui.painter().text(
                Pos2::new(area.center().x, area.center().y - 10.0),
                Align2::CENTER_CENTER,
                "暂未发现小米设备",
                font(13.0),
                TEXT2,
            );
            ui.painter().text(
                Pos2::new(area.center().x, area.center().y + 14.0),
                Align2::CENTER_CENTER,
                "请确认手机与电脑在同一局域网，并已开启互联",
                font(11.0),
                MUTED,
            );
        } else {
            let devices = self.devices.clone();
            let ready = !self.send_queue.is_empty() && !self.send_awaiting_result;
            let gap = 8.0;
            let cw = (area.width() - gap * 2.0) / 3.0;
            let cols = 3usize;
            let rh = 77.0;
            let rows = devices.len().div_ceil(cols);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
            egui::ScrollArea::vertical()
                .id_salt("cyanmod_device_scroll")
                .max_height(area.height())
                .show(&mut child, |ui| {
                    let (grid, _) = ui.allocate_exact_size(
                        Vec2::new(area.width() - 7.0, rows as f32 * rh),
                        Sense::hover(),
                    );
                    for (i, ep) in devices.iter().enumerate() {
                        let col = i % cols;
                        let row = i / cols;
                        let r = Rect::from_min_size(
                            grid.min + Vec2::new(col as f32 * (cw + gap), row as f32 * rh),
                            Vec2::new(cw, rh - 7.0),
                        );
                        let conn = self.connected_peers.contains(&(ep.ip, ep.port));
                        let resp =
                            ui.interact(r, ui.id().with(("cyanmod_device", i)), Sense::click());
                        widgets::paint_surface(
                            ui,
                            r,
                            9,
                            if ready && resp.hovered() {
                                CYAN_SOFT
                            } else {
                                BG
                            },
                            if ready && resp.hovered() {
                                CYAN_TEXT
                            } else if conn {
                                CYAN_LINE
                            } else {
                                BORDER
                            },
                        );
                        let c = Pos2::new(r.center().x, r.top() + 28.0);
                        ui.painter().circle_filled(
                            c,
                            17.0,
                            if resp.hovered() && ready {
                                CYAN_LINE
                            } else {
                                SURFACE
                            },
                        );
                        widgets::glyph(
                            ui,
                            c,
                            ep.device_type,
                            if ready && resp.hovered() {
                                CYAN_DEEP
                            } else if conn {
                                CYAN_TEXT
                            } else {
                                TEXT2
                            },
                            0.9,
                        );
                        ui.painter().circle_filled(
                            Pos2::new(c.x + 13.0, c.y + 12.0),
                            3.4,
                            if conn { GREEN } else { MUTED },
                        );
                        ui.painter().text(
                            Pos2::new(r.center().x, r.top() + 56.0),
                            Align2::CENTER_CENTER,
                            ellipsize_path(&ep.name, 15),
                            font(11.0),
                            if ready && resp.hovered() {
                                CYAN_DEEP
                            } else {
                                TEXT
                            },
                        );
                        if resp.hovered() {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() && ready {
                            if let Some(d) = &self.daemon {
                                let ok =
                                    d.tx.try_send(DaemonCommand::SendFiles(
                                        ep.clone(),
                                        self.send_queue.clone(),
                                    ))
                                    .is_ok();
                                handle_dispatch(
                                    ok,
                                    &mut self.send_awaiting_result,
                                    &mut self.send_awaiting_since,
                                    &mut self.send_result_overlay,
                                    std::time::Instant::now(),
                                );
                                if !ok {
                                    ctx.request_repaint_after(std::time::Duration::from_millis(80));
                                }
                            } else if self.preview_mode {
                                self.send_result_overlay = Some((
                                    true,
                                    format!("发送 → {}", ep.name),
                                    std::time::Instant::now() + std::time::Duration::from_secs(2),
                                ));
                                self.send_queue.clear();
                                ctx.request_repaint_after(std::time::Duration::from_millis(80));
                            }
                        }
                    }
                });
        }
    }
}

pub(super) use crate::ui::handle_send_dispatch_result as handle_dispatch;
