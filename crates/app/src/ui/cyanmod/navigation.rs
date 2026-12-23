    fn render_header(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        width: f32,
    ) {
        let _ = frame;
        let subtitle = match self.screen {
            Screen::Login => format!("v{} · 轻量后台版", env!("CARGO_PKG_VERSION")),
            Screen::Settings if self.feature_hub_mode => {
                format!("v{} · 功能与设置", env!("CARGO_PKG_VERSION"))
            }
            Screen::Settings => format!("v{} · 偏好设置", env!("CARGO_PKG_VERSION")),
            Screen::Launch => format!("v{} · 启动运行", env!("CARGO_PKG_VERSION")),
            Screen::SendFiles => format!("v{} · 发送文件", env!("CARGO_PKG_VERSION")),
        };

        let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());

        // Close button rect on far right (never overlapped by drag handle!)
        let close_rect = Rect::from_min_size(
            Pos2::new(row_rect.right() - 28.0, row_rect.top() + 2.0),
            Vec2::splat(28.0),
        );
        // Entire top 56px strip (including outer margins) drags the window immediately on press!
        let drag_zone = Rect::from_min_max(Pos2::ZERO, Pos2::new(WIN_W, 56.0));
        let ptr_down_in_drag = ctx.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer
                    .press_origin()
                    .is_some_and(|p| drag_zone.contains(p) && !close_rect.expand(4.0).contains(p))
        });
        if ptr_down_in_drag {
            #[cfg(target_os = "windows")]
            win32_window::begin_drag(frame);
            #[cfg(not(target_os = "windows"))]
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        // Title left
        ui.painter().text(
            Pos2::new(row_rect.left(), row_rect.center().y),
            Align2::LEFT_CENTER,
            "小米互联轻量版",
            FontId::proportional(19.0),
            TEXT_PRIMARY,
        );

        // Version subtitle right of title, left of close button
        ui.painter().text(
            Pos2::new(close_rect.left() - 10.0, row_rect.center().y + 1.0),
            Align2::RIGHT_CENTER,
            subtitle,
            FontId::proportional(12.0),
            TEXT_MUTED,
        );

        // Close × button
        let close_resp = ui.interact(close_rect, ui.id().with("header_close"), Sense::click());
        if close_resp.hovered() {
            ui.painter()
                .rect_filled(close_rect, CornerRadius::same(6), BTN_SOFT_BG);
        }
        let c = close_rect.center();
        let d = 4.8_f32;
        let stroke = Stroke::new(
            1.6_f32,
            if close_resp.hovered() {
                TEXT_PRIMARY
            } else {
                TEXT_MUTED
            },
        );
        ui.painter().line_segment(
            [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
            stroke,
        );
        ui.painter().line_segment(
            [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
            stroke,
        );
        if close_resp.clicked() {
            self.close_or_hide(ctx);
        }
    }

    fn render_step_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, width: f32) {
        let (track, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
        ui.painter()
            .rect_filled(track, CornerRadius::same(9), STEP_TRACK_BG);
        ui.painter().rect_stroke(
            track,
            CornerRadius::same(9),
            Stroke::new(1.0_f32, CARD_BORDER),
            StrokeKind::Inside,
        );

        let seg_w = (width - 8.0) / 3.0;
        let steps = [
            (Screen::Login, "1 账号登录", "● 账号登录"),
            (Screen::Settings, "2 偏好设置", "● 偏好设置"),
            (Screen::Launch, "3 启动运行", "3 启动运行"),
        ];
        let active_idx = match self.screen {
            Screen::Login => 0,
            Screen::Settings | Screen::SendFiles => 1,
            Screen::Launch => 2,
        };

        for (i, (target, label, done_label)) in steps.into_iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(track.left() + 4.0 + i as f32 * seg_w, track.top() + 3.0),
                Vec2::new(seg_w - 2.0, 26.0),
            );
            let is_active = i == active_idx;
            let is_done = i < active_idx;
            let bg = if is_active {
                BLUE
            } else if is_done {
                GREEN_BG
            } else {
                Color32::TRANSPARENT
            };
            let fg = if is_active {
                Color32::WHITE
            } else if is_done {
                GREEN_TEXT
            } else {
                TEXT_MUTED
            };
            if bg != Color32::TRANSPARENT {
                ui.painter().rect_filled(r, CornerRadius::same(7), bg);
            }
            let text = if is_done { done_label } else { label };
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                text,
                FontId::proportional(12.0),
                fg,
            );
            let resp = ui.interact(r, ui.id().with(("step_seg", i)), Sense::click());
            if resp.clicked() && target != self.screen {
                self.navigate(ctx, target, false);
            }
        }
    }

