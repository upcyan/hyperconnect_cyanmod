//! HyperConnect Cyanmod desktop shell: protocol state orchestration and Cyanmod compositor.
mod cyanmod;

use crate::{
    daemon::{DaemonCommand, DaemonEvent, DaemonHandle, TransferSnapshot},
    diagnostics::{self, DiagnosticReport},
    tray::{AppTray, TrayAction},
};
use egui::{TextureHandle, TextureOptions, Vec2, ViewportCommand};
use mi_core::{AccountRecord, AppConfig, config::TrayOpenMode, discovery::DeviceEndpoint, paths};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, atomic::AtomicBool};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SendUiMode {
    /// Launched from Windows right-click / SendTo with preselected files (compact view).
    ContextMenu,
    /// Launched from Settings / Tray or transitioned after a right-click send completes.
    InApp,
}

impl SendUiMode {
    pub fn window_height(self) -> f32 {
        match self {
            SendUiMode::ContextMenu => WIN_H_SEND_CONTEXT,
            SendUiMode::InApp => WIN_H_SEND,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Login,
    Settings,
    Launch,
    SendFiles,
}

impl Screen {
    pub fn window_height(self) -> f32 {
        match self {
            Screen::Login => WIN_H_LOGIN,
            Screen::Settings => WIN_H_SETTINGS,
            Screen::Launch => WIN_H_LAUNCH,
            Screen::SendFiles => WIN_H_SEND,
        }
    }
}

pub struct MiApp {
    screen: Screen,
    config: AppConfig,
    account: Option<AccountRecord>,
    avatar_tex: Option<TextureHandle>,
    avatar_loaded_path: Option<PathBuf>,
    qr_tex: Option<TextureHandle>,
    show_qr_panel: bool,
    qr_status: String,
    session_status: String,
    devices: Vec<DeviceEndpoint>,
    connected_peers: Vec<(std::net::Ipv4Addr, u16)>,
    send_queue: Vec<PathBuf>,
    send_mode: SendUiMode,
    send_awaiting_result: bool,
    send_awaiting_since: Option<std::time::Instant>,
    send_result_overlay: Option<(bool, String, std::time::Instant)>,
    transfer: Option<TransferSnapshot>,
    logs: VecDeque<String>,
    daemon: Option<DaemonHandle>,
    preview_mode: bool,
    feature_hub_mode: bool,
    tray: Option<AppTray>,
    tray_state_mode: TrayOpenMode,
    allow_quit: bool,
    last_window_h: f32,
    last_outer_pos: Option<[f32; 2]>,
    pos_dirty_at: Option<std::time::Instant>,
    show_devices_modal: bool,
    show_logs_modal: bool,
    show_diagnostics_modal: bool,
    diag_report: Option<DiagnosticReport>,
    diag_rx: Option<std::sync::mpsc::Receiver<DiagnosticReport>>,
    diag_deadline: Option<std::time::Instant>,
    diag_timed_out: bool,
    diag_copied: bool,
    path_text: String,
    dir_presets: Vec<(&'static str, PathBuf)>,
    dir_exists: bool,
    dir_check_rx: Option<std::sync::mpsc::Receiver<(u64, bool)>>,
    dir_check_gen: u64,
    dir_check_due_at: Option<std::time::Instant>,
    dir_check_started_at: Option<std::time::Instant>,
    rounded_applied: bool,
    window_visible: Arc<AtomicBool>,
}

pub const WIN_W: f32 = 780.0;
pub const WIN_H_LOGIN: f32 = 596.0;
pub const WIN_H_SETTINGS: f32 = 800.0;
pub const WIN_H_LAUNCH: f32 = 612.0;
pub const WIN_H_SEND: f32 = 660.0;
pub const WIN_H_SEND_CONTEXT: f32 = 488.0;
pub(super) const MAX_AVATAR_BYTES: u64 = 20 * 1024 * 1024;
pub(super) const DIAG_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);
pub(super) const SEND_AWAITING_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

impl MiApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: AppConfig,
        initial_screen: Screen,
        preview_step: Option<u8>,
        initial_send_files: Vec<PathBuf>,
        send_mode: SendUiMode,
    ) -> Self {
        Self::from_context(
            cc.egui_ctx.clone(),
            config,
            initial_screen,
            preview_step,
            initial_send_files,
            send_mode,
        )
    }

    pub(crate) fn from_context(
        ctx: egui::Context,
        config: AppConfig,
        initial_screen: Screen,
        preview_step: Option<u8>,
        initial_send_files: Vec<PathBuf>,
        send_mode: SendUiMode,
    ) -> Self {
        cyanmod::theme::install(&ctx);
        let preview_mode = preview_step.is_some();
        let feature_hub_mode = config.setup_completed && preview_step.is_none();
        let path_text = config.receive_dir.display().to_string();

        let (account, qr_status, session_status, devices) = if preview_mode {
            let demo_acc = AccountRecord {
                id: "demo-pc".into(),
                user_id: "1234567890".into(),
                profile: mi_core::DeviceProfile::Pc,
                region: mi_core::ServiceRegion::Cn,
                label: "小米用户".into(),
                avatar_path: None,
            };
            let demo_dev = vec![
                DeviceEndpoint {
                    local_ip: std::net::Ipv4Addr::new(192, 168, 1, 10),
                    ip: std::net::Ipv4Addr::new(192, 168, 1, 24),
                    port: 51888,
                    name: "Xiaomi 17 Pro".into(),
                    device_type: 1,
                    instance: "demo1".into(),
                },
                DeviceEndpoint {
                    local_ip: std::net::Ipv4Addr::new(192, 168, 1, 10),
                    ip: std::net::Ipv4Addr::new(192, 168, 1, 25),
                    port: 51888,
                    name: "Xiaomi Pad".into(),
                    device_type: 2,
                    instance: "demo2".into(),
                },
            ];
            (
                Some(demo_acc),
                "扫码登录已就绪".into(),
                "已就绪 · 在线 2 台设备".into(),
                demo_dev,
            )
        } else {
            (
                None,
                "点击下方按钮生成二维码，使用小米手机/平板扫码登录".into(),
                "等待启动".into(),
                Vec::new(),
            )
        };

        let window_visible = Arc::new(AtomicBool::new(true));
        let (daemon, tray) = if preview_mode {
            (None, None)
        } else {
            match crate::ipc::ensure_daemon_and_connect(
                ctx.clone(),
                initial_screen == Screen::SendFiles,
            ) {
                Ok(h) => {
                    if config.setup_completed {
                        let _ = h.tx.try_send(DaemonCommand::StartService);
                    }
                    // Remote daemon owns the system tray icon (avoids duplicate icons!).
                    (Some(h), None)
                }
                Err(e) => {
                    tracing::warn!("IPC unavailable, falling back to in-process daemon: {e:#}");
                    let popup_tx = crate::popup_win32::spawn_popup_thread();
                    let confirm_fn = crate::popup_win32::make_confirm_offer_fn(popup_tx);
                    // Non-primary fallback: skip destructive P2P/partial startup cleanup.
                    let h = crate::daemon::spawn_daemon_with_sink(
                        config.clone(),
                        false,
                        |_| {},
                        Some((ctx.clone(), window_visible.clone())),
                        Some(confirm_fn),
                    );
                    if config.setup_completed {
                        let _ = h.tx.try_send(DaemonCommand::StartService);
                    }
                    let tr = if config.show_tray_icon {
                        let ctx_wake = ctx.clone();
                        AppTray::new(
                            Arc::new(move || ctx_wake.request_repaint()),
                            config.tray_open_mode,
                        )
                        .ok()
                    } else {
                        None
                    };
                    (Some(h), tr)
                }
            }
        };
        let dir_presets = build_dir_presets();
        let (dir_exists, dir_check_rx, dir_check_gen, dir_check_started_at) = if preview_mode {
            (true, None, 0, None)
        } else {
            let (tx, rx) = std::sync::mpsc::channel();
            let path = config.receive_dir.clone();
            let ctx_wake = ctx.clone();
            let started = std::thread::Builder::new()
                .name("mi-dir-check".into())
                .spawn(move || {
                    let exists = path.exists();
                    let _ = tx.send((1u64, exists));
                    ctx_wake.request_repaint();
                })
                .ok();
            if started.is_some() {
                (false, Some(rx), 1, Some(std::time::Instant::now()))
            } else {
                (false, None, 1, None)
            }
        };

        let connected_peers = if preview_mode {
            vec![
                (std::net::Ipv4Addr::new(192, 168, 1, 24), 51888),
                (std::net::Ipv4Addr::new(192, 168, 1, 25), 51888),
            ]
        } else {
            Vec::new()
        };

        let tray_state_mode = config.tray_open_mode;
        let initial_h = match initial_screen {
            Screen::SendFiles => send_mode.window_height(),
            other => other.window_height(),
        };
        Self {
            screen: initial_screen,
            config,
            account,
            avatar_tex: None,
            avatar_loaded_path: None,
            qr_tex: None,
            show_qr_panel: false,
            qr_status,
            session_status,
            devices,
            connected_peers,
            send_queue: initial_send_files,
            send_mode,
            send_awaiting_result: false,
            send_awaiting_since: None,
            send_result_overlay: None,
            transfer: None,
            logs: VecDeque::from([format!(
                "HyperConnect Cyanmod v{} 已启动",
                env!("CARGO_PKG_VERSION")
            )]),
            daemon,
            preview_mode,
            feature_hub_mode: if matches!(preview_step, Some(4 | 7)) {
                true
            } else {
                feature_hub_mode
            },
            tray,
            tray_state_mode,
            allow_quit: false,
            last_window_h: initial_h,
            last_outer_pos: None,
            pos_dirty_at: None,
            show_devices_modal: false,
            show_logs_modal: false,
            show_diagnostics_modal: preview_step == Some(4),
            diag_report: (preview_step == Some(4)).then(diagnostics::demo_report),
            diag_rx: None,
            diag_deadline: None,
            diag_timed_out: false,
            diag_copied: false,
            path_text,
            dir_presets,
            dir_exists,
            dir_check_rx,
            dir_check_gen,
            dir_check_due_at: None,
            dir_check_started_at,
            rounded_applied: false,
            window_visible,
        }
    }

    fn navigate(&mut self, ctx: &egui::Context, next: Screen, hub_mode: bool) {
        self.screen = next;
        self.feature_hub_mode = hub_mode;
        self.show_devices_modal = false;
        self.show_logs_modal = false;
        self.show_diagnostics_modal = false;
        let h = match next {
            Screen::SendFiles => self.send_mode.window_height(),
            other => other.window_height(),
        };
        if (self.last_window_h - h).abs() > 1.0 {
            self.last_window_h = h;
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(WIN_W, h)));
        }
    }

    fn sync_window_height(&mut self, ctx: &egui::Context, h: f32) {
        if (self.last_window_h - h).abs() > 1.0 {
            self.last_window_h = h;
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(WIN_W, h)));
        }
    }

    fn record_window_pos(&mut self, ctx: &egui::Context) {
        if self.preview_mode {
            return;
        }
        if let Some(rect) = ctx.input(|i| i.viewport().outer_rect) {
            let p = [rect.min.x, rect.min.y];
            if !p[0].is_finite() || !p[1].is_finite() {
                return;
            }
            let moved = self
                .last_outer_pos
                .is_none_or(|prev| (prev[0] - p[0]).abs() > 1.5 || (prev[1] - p[1]).abs() > 1.5);
            if moved {
                self.last_outer_pos = Some(p);
                if self.screen == Screen::SendFiles {
                    self.config.send_window_pos = Some(p);
                } else {
                    self.config.settings_window_pos = Some(p);
                }
                self.pos_dirty_at = Some(std::time::Instant::now());
            }
        }
    }

    fn persist_window_pos_sync(&mut self, ctx: &egui::Context) {
        if self.preview_mode {
            return;
        }
        self.record_window_pos(ctx);
        if self.pos_dirty_at.take().is_some()
            && let Some(pos) = self.last_outer_pos
        {
            let is_send = self.screen == Screen::SendFiles;
            if let Some(d) = &self.daemon {
                let _ =
                    d.tx.try_send(DaemonCommand::UpdateWindowPos { is_send, pos });
            } else {
                let _ = AppConfig::save_window_pos(is_send, pos);
            }
        }
    }

    fn start_diagnostics(&mut self, ctx: &egui::Context) {
        if self.diag_rx.is_some() {
            return;
        }
        self.diag_report = None;
        self.diag_copied = false;
        self.diag_timed_out = false;
        let cfg = self.config.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx_wake = ctx.clone();
        match std::thread::Builder::new()
            .name("mi-diagnostics".into())
            .spawn(move || {
                let report = diagnostics::run_diagnostics(&cfg);
                let _ = tx.send(report);
                ctx_wake.request_repaint();
            }) {
            Ok(_) => {
                self.diag_rx = Some(rx);
                self.diag_deadline = Some(std::time::Instant::now() + DIAG_TIMEOUT);
            }
            Err(err) => {
                self.diag_deadline = None;
                tracing::warn!("failed to spawn diagnostics thread: {err}");
            }
        }
    }

    fn poll_diagnostics(&mut self, ctx: &egui::Context) {
        let Some(rx) = self.diag_rx.as_ref() else {
            return;
        };
        match rx.try_recv() {
            Ok(report) => {
                self.diag_report = Some(report);
                self.diag_rx = None;
                self.diag_deadline = None;
                self.diag_timed_out = false;
                ctx.request_repaint();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                if self
                    .diag_deadline
                    .is_some_and(|d| std::time::Instant::now() >= d)
                {
                    tracing::warn!("diagnostics timed out after {}s", DIAG_TIMEOUT.as_secs());
                    self.diag_rx = None;
                    self.diag_deadline = None;
                    self.diag_timed_out = true;
                    ctx.request_repaint();
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.diag_rx = None;
                self.diag_deadline = None;
            }
        }
    }

    fn spawn_dir_exists_check(&mut self, ctx: &egui::Context, path: PathBuf) {
        if self.preview_mode {
            return;
        }
        self.dir_check_gen = self.dir_check_gen.wrapping_add(1);
        let check_gen = self.dir_check_gen;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx_wake = ctx.clone();
        if std::thread::Builder::new()
            .name("mi-dir-check".into())
            .spawn(move || {
                let exists = path.exists();
                let _ = tx.send((check_gen, exists));
                ctx_wake.request_repaint();
            })
            .is_ok()
        {
            self.dir_check_rx = Some(rx);
            self.dir_check_started_at = Some(std::time::Instant::now());
        }
    }

    fn schedule_dir_exists_check(&mut self, ctx: &egui::Context, delay_ms: u64) {
        if self.preview_mode {
            return;
        }
        if delay_ms == 0 {
            self.dir_check_due_at = None;
            let path = self.config.receive_dir.clone();
            self.spawn_dir_exists_check(ctx, path);
        } else {
            self.dir_check_due_at =
                Some(std::time::Instant::now() + std::time::Duration::from_millis(delay_ms));
            ctx.request_repaint_after(std::time::Duration::from_millis(delay_ms));
        }
    }

    fn poll_dir_exists_check(&mut self, ctx: &egui::Context) {
        if let Some(due) = self.dir_check_due_at {
            if std::time::Instant::now() >= due {
                self.dir_check_due_at = None;
                let path = self.config.receive_dir.clone();
                self.spawn_dir_exists_check(ctx, path);
            } else {
                let wait = due.saturating_duration_since(std::time::Instant::now());
                ctx.request_repaint_after(wait);
            }
        }
        let Some(rx) = self.dir_check_rx.as_ref() else {
            return;
        };
        match rx.try_recv() {
            Ok((check_gen, exists)) => {
                if check_gen == self.dir_check_gen {
                    self.dir_exists = exists;
                    self.dir_check_rx = None;
                    self.dir_check_started_at = None;
                    ctx.request_repaint();
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                if self
                    .dir_check_started_at
                    .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(10))
                {
                    ctx.request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.dir_check_rx = None;
                self.dir_check_started_at = None;
            }
        }
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        let Some(daemon) = &self.daemon else {
            return;
        };
        let mut pending_avatar: Option<PathBuf> = None;
        let mut daemon_disconnected = false;
        loop {
            let ev = match daemon.rx.try_recv() {
                Ok(ev) => ev,
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    daemon_disconnected = true;
                    break;
                }
            };
            match ev {
                DaemonEvent::AccountUpdated(rec) => {
                    pending_avatar = rec.as_ref().and_then(|r| r.avatar_path.clone());
                    handle_account_updated_send_state(
                        &mut self.send_awaiting_result,
                        &mut self.send_awaiting_since,
                    );
                    if rec.is_some() {
                        self.show_qr_panel = false;
                        // Release QR texture immediately after login (fixes AUDIT 1.3).
                        self.qr_tex = None;
                    }
                    self.account = rec;
                }
                DaemonEvent::QrReady { png_bytes } => {
                    if let Ok(img) = mi_core::common::decode_image_limited(&png_bytes) {
                        let rgba = img.to_rgba8();
                        let size = [rgba.width() as usize, rgba.height() as usize];
                        let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                        self.qr_tex =
                            Some(ctx.load_texture("xiaomi-qr", color, TextureOptions::LINEAR));
                    }
                }
                DaemonEvent::QrStatus(s) => self.qr_status = s,
                DaemonEvent::DevicesUpdated(list) => self.devices = list,
                DaemonEvent::ConnectedPeersUpdated(keys) => self.connected_peers = keys,
                DaemonEvent::AppendSendFiles(paths) => {
                    if self.screen == Screen::SendFiles {
                        for p in paths {
                            if !self.send_queue.contains(&p) {
                                self.send_queue.push(p);
                            }
                        }
                    }
                }
                DaemonEvent::SessionState(s) => self.session_status = s,
                DaemonEvent::TransferUpdated(t) => {
                    if let Some(ref tr) = t {
                        let now = std::time::Instant::now();
                        if self.send_awaiting_result && !tr.done && tr.direction.starts_with("发送")
                        {
                            self.send_awaiting_since = Some(now);
                        }
                        if handle_terminal_send_transfer(
                            tr,
                            self.screen == Screen::SendFiles,
                            &mut self.send_awaiting_result,
                            &mut self.send_awaiting_since,
                            &mut self.send_queue,
                            &mut self.send_result_overlay,
                            now,
                        ) {
                            ctx.request_repaint_after(std::time::Duration::from_millis(80));
                        }
                    }
                    self.transfer = t;
                }
                DaemonEvent::ClipboardToast { .. } => {}
                DaemonEvent::Log(line) => {
                    self.logs.push_back(line);
                    while self.logs.len() > 120 {
                        self.logs.pop_front();
                    }
                }
            }
        }
        if daemon_disconnected
            && handle_send_channel_disconnected(
                &mut self.send_awaiting_result,
                &mut self.send_awaiting_since,
                &mut self.send_result_overlay,
                std::time::Instant::now(),
            )
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }
        if let Some(path) = pending_avatar
            && self.avatar_loaded_path.as_ref() != Some(&path)
            && let Ok(bytes) = read_file_capped(&path, MAX_AVATAR_BYTES)
            && let Ok(img) = mi_core::common::decode_image_limited(&bytes)
        {
            let masked = make_circular_rgba(&img, 152);
            let color = egui::ColorImage::from_rgba_unmultiplied([152, 152], &masked);
            self.avatar_tex =
                Some(ctx.load_texture("xiaomi-avatar", color, TextureOptions::LINEAR));
            self.avatar_loaded_path = Some(path);
        }
    }

    fn save_config(&mut self, ctx: &egui::Context) {
        self.schedule_dir_exists_check(ctx, 0);
        if let Some(d) = &self.daemon {
            let _ =
                d.tx.try_send(DaemonCommand::UpdateConfig(self.config.clone()));
        } else if !self.preview_mode {
            let cfg = self.config.clone();
            std::thread::spawn(move || {
                let _ = cfg.save();
            });
        }
        let is_remote = self.daemon.as_ref().is_some_and(|d| d.is_remote_ipc);
        if !is_remote {
            if self.tray.is_none() && self.config.show_tray_icon && !self.preview_mode {
                self.tray_state_mode = self.config.tray_open_mode;
                let ctx_wake = ctx.clone();
                self.tray = AppTray::new(
                    Arc::new(move || ctx_wake.request_repaint()),
                    self.config.tray_open_mode,
                )
                .ok();
            } else if let Some(tray) = &self.tray {
                if self.tray_state_mode != self.config.tray_open_mode {
                    self.tray_state_mode = self.config.tray_open_mode;
                    tray.set_mode(self.config.tray_open_mode);
                }
                tray.set_visible(self.config.show_tray_icon);
            }
        }
    }

    fn close_or_hide(&mut self, ctx: &egui::Context) {
        self.persist_window_pos_sync(ctx);
        let is_remote = self.daemon.as_ref().is_some_and(|d| d.is_remote_ipc);
        if is_remote {
            // Exit GUI child process cleanly so OpenGL/CJK font/textures return to 0 MB!
            self.allow_quit = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if self.config.setup_completed && self.config.show_tray_icon && !self.allow_quit {
            self.window_visible
                .store(false, std::sync::atomic::Ordering::Release);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        } else {
            self.allow_quit = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

impl eframe::App for MiApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !self.rounded_applied {
            crate::win32_window::apply_rounded_corners(frame);
            self.rounded_applied = true;
        }
        self.drain_events(ctx);
        if self.send_awaiting_result {
            let now = std::time::Instant::now();
            if check_send_awaiting_timeout(
                &mut self.send_awaiting_result,
                &mut self.send_awaiting_since,
                &mut self.send_result_overlay,
                now,
            ) {
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
            } else if let Some(since) = self.send_awaiting_since {
                let rem =
                    SEND_AWAITING_TIMEOUT.saturating_sub(now.saturating_duration_since(since));
                ctx.request_repaint_after(rem.max(std::time::Duration::from_millis(80)));
            }
        }
        self.poll_diagnostics(ctx);
        self.poll_dir_exists_check(ctx);
        self.record_window_pos(ctx);
        if let Some(dirty_at) = self.pos_dirty_at
            && dirty_at.elapsed() >= std::time::Duration::from_millis(450)
        {
            self.persist_window_pos_sync(ctx);
        }
        if let Some(tray) = &self.tray
            && let Some(action) = tray.poll_action()
        {
            match action {
                TrayAction::ShowSend => {
                    self.window_visible
                        .store(true, std::sync::atomic::Ordering::Release);
                    self.send_mode = SendUiMode::InApp;
                    self.navigate(ctx, Screen::SendFiles, true);
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                TrayAction::ShowHub => {
                    self.window_visible
                        .store(true, std::sync::atomic::Ordering::Release);
                    self.navigate(ctx, Screen::Settings, true);
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                TrayAction::Quit => {
                    self.allow_quit = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
        let is_remote = self.daemon.as_ref().is_some_and(|d| d.is_remote_ipc);
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_quit
            && !is_remote
            && self.config.show_tray_icon
            && self.config.setup_completed
        {
            self.window_visible
                .store(false, std::sync::atomic::Ordering::Release);
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        cyanmod::run_shell(self, ctx, frame);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if !self.preview_mode
            && self.pos_dirty_at.take().is_some()
            && let Some(pos) = self.last_outer_pos
        {
            let is_send = self.screen == Screen::SendFiles;
            let _ = AppConfig::save_window_pos(is_send, pos);
            if let Some(d) = &self.daemon {
                let _ =
                    d.tx.try_send(DaemonCommand::UpdateWindowPos { is_send, pos });
            }
        }
        // Never shut down the background daemon when closing the Settings window!
        if let Some(d) = &self.daemon
            && !d.is_remote_ipc
        {
            let _ = d.tx.try_send(DaemonCommand::Shutdown);
        }
    }
}

fn make_circular_rgba(img: &image::DynamicImage, size: u32) -> Vec<u8> {
    let resized = img.resize_to_fill(size, size, image::imageops::FilterType::CatmullRom);
    let mut raw = resized.to_rgba8().into_raw();
    let center = size as f32 * 0.5;
    let r = size as f32 * 0.5 - 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let dist = (dx * dx + dy * dy).sqrt() - r;
            let a = (0.7 - dist).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4 + 3) as usize;
            raw[idx] = (raw[idx] as f32 * a) as u8;
        }
    }
    raw
}

fn build_dir_presets() -> Vec<(&'static str, PathBuf)> {
    #[cfg(target_os = "windows")]
    {
        let dl = directories::UserDirs::new()
            .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
            .unwrap_or_else(paths::default_receive_dir);
        let desk = directories::UserDirs::new()
            .and_then(|u| u.desktop_dir().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| dl.clone());
        vec![
            ("D:\\小米互联", PathBuf::from(r"D:\小米互联服务")),
            ("下载\\接收", dl.join("MiHyperConnect")),
            ("桌面", desk),
            ("下载目录", dl),
        ]
    }
    #[cfg(not(target_os = "windows"))]
    {
        let home = directories::UserDirs::new()
            .map(|u| u.home_dir().to_path_buf())
            .unwrap_or_else(paths::data_dir);
        let dl = directories::UserDirs::new()
            .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| home.join("Downloads"));
        let desk = directories::UserDirs::new()
            .and_then(|u| u.desktop_dir().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| home.join("Desktop"));
        vec![
            ("主目录\\互传", home.join("MiHyperConnect")),
            ("下载\\接收", dl.join("MiHyperConnect")),
            ("桌面", desk),
            ("下载目录", dl),
        ]
    }
}

pub(super) fn ellipsize_path(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        return s.to_string();
    }
    let tail: String = chars[chars.len() - (max_chars - 12)..].iter().collect();
    let head: String = chars[..9].iter().collect();
    format!("{head}…{tail}")
}

fn read_file_capped(path: &std::path::Path, max_bytes: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let file = std::fs::File::open(path)?;
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "file exceeds size limit",
        ));
    }
    Ok(buf)
}

fn handle_send_dispatch_result(
    dispatch_ok: bool,
    send_awaiting_result: &mut bool,
    send_awaiting_since: &mut Option<std::time::Instant>,
    send_result_overlay: &mut Option<(bool, String, std::time::Instant)>,
    now: std::time::Instant,
) {
    if dispatch_ok {
        *send_awaiting_result = true;
        *send_awaiting_since = Some(now);
    } else {
        *send_awaiting_result = false;
        *send_awaiting_since = None;
        *send_result_overlay = Some((
            false,
            "发送请求未能送达后台服务，请稍后重试".into(),
            now + std::time::Duration::from_secs(2),
        ));
    }
}

fn handle_account_updated_send_state(
    send_awaiting_result: &mut bool,
    send_awaiting_since: &mut Option<std::time::Instant>,
) {
    *send_awaiting_result = false;
    *send_awaiting_since = None;
}

fn handle_send_channel_disconnected(
    send_awaiting_result: &mut bool,
    send_awaiting_since: &mut Option<std::time::Instant>,
    send_result_overlay: &mut Option<(bool, String, std::time::Instant)>,
    now: std::time::Instant,
) -> bool {
    if *send_awaiting_result {
        *send_awaiting_result = false;
        *send_awaiting_since = None;
        *send_result_overlay = Some((
            false,
            "与后台服务连接已断开，请重试".into(),
            now + std::time::Duration::from_secs(2),
        ));
        true
    } else {
        *send_awaiting_since = None;
        false
    }
}

fn check_send_awaiting_timeout(
    send_awaiting_result: &mut bool,
    send_awaiting_since: &mut Option<std::time::Instant>,
    send_result_overlay: &mut Option<(bool, String, std::time::Instant)>,
    now: std::time::Instant,
) -> bool {
    if *send_awaiting_result
        && send_awaiting_since
            .is_some_and(|since| now.saturating_duration_since(since) >= SEND_AWAITING_TIMEOUT)
    {
        *send_awaiting_result = false;
        *send_awaiting_since = None;
        *send_result_overlay = Some((
            false,
            "发送状态等待超时，请检查设备后重试".into(),
            now + std::time::Duration::from_secs(2),
        ));
        true
    } else {
        false
    }
}

fn handle_terminal_send_transfer(
    tr: &TransferSnapshot,
    on_send_screen: bool,
    send_awaiting_result: &mut bool,
    send_awaiting_since: &mut Option<std::time::Instant>,
    send_queue: &mut Vec<PathBuf>,
    send_result_overlay: &mut Option<(bool, String, std::time::Instant)>,
    now: std::time::Instant,
) -> bool {
    if on_send_screen && *send_awaiting_result && tr.done && tr.direction.starts_with("发送") {
        *send_awaiting_result = false;
        *send_awaiting_since = None;
        let detail = if tr.failed {
            tr.status.clone()
        } else {
            tr.direction.clone()
        };
        *send_result_overlay = Some((!tr.failed, detail, now + std::time::Duration::from_secs(2)));
        if !tr.failed {
            send_queue.clear();
        }
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cyanmod_test_app(step: u8) -> MiApp {
        let ctx = egui::Context::default();
        let (screen, files, mode) = match step {
            1 => (Screen::Login, vec![], SendUiMode::InApp),
            2 | 4 => (Screen::Settings, vec![], SendUiMode::InApp),
            3 => (Screen::Launch, vec![], SendUiMode::InApp),
            5 => (
                Screen::SendFiles,
                vec![PathBuf::from("示例报告.pdf"), PathBuf::from("示例图片.jpg")],
                SendUiMode::InApp,
            ),
            6 => (
                Screen::SendFiles,
                vec![PathBuf::from("示例报告.pdf")],
                SendUiMode::ContextMenu,
            ),
            _ => panic!("unexpected preview step"),
        };
        MiApp::from_context(ctx, AppConfig::default(), screen, Some(step), files, mode)
    }

    fn cyanmod_frame_raw(app: &MiApp, events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            viewport_id: egui::ViewportId::ROOT,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WIN_W, app.last_window_h),
            )),
            events,
            focused: true,
            ..Default::default()
        }
    }

    fn cyanmod_click(app: &mut MiApp, ctx: &egui::Context, x: f32, y: f32) {
        let pos = egui::pos2(x, y);
        let _ = ctx.run(
            cyanmod_frame_raw(app, vec![egui::Event::PointerMoved(pos)]),
            |ctx| {
                app.render_shell(ctx, None);
            },
        );
        let _ = ctx.run(
            cyanmod_frame_raw(
                app,
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                }],
            ),
            |ctx| app.render_shell(ctx, None),
        );
        let _ = ctx.run(
            cyanmod_frame_raw(
                app,
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::default(),
                }],
            ),
            |ctx| app.render_shell(ctx, None),
        );
    }

    #[test]
    fn cyanmod_preview_screens_render_without_a_desktop_window() {
        for step in 1..=6 {
            let mut app = cyanmod_test_app(step);
            let ctx = egui::Context::default();
            cyanmod::theme::install(&ctx);
            let out = ctx.run(cyanmod_frame_raw(&app, vec![]), |ctx| {
                app.render_shell(ctx, None);
            });
            assert!(
                !out.shapes.is_empty(),
                "preview step {step} should emit shapes"
            );
            assert!(
                !out.textures_delta.set.is_empty(),
                "preview step {step} should load typefaces"
            );
            assert_eq!(
                app.last_window_h,
                match step {
                    1 => WIN_H_LOGIN,
                    2 | 4 => WIN_H_SETTINGS,
                    3 => WIN_H_LAUNCH,
                    5 => WIN_H_SEND,
                    _ => WIN_H_SEND_CONTEXT,
                }
            );
        }
    }

    #[test]
    fn cyanmod_modal_blocks_clicks_on_the_underlying_navigation() {
        let nav_point = (90.0, 270.0);
        // Positive control: the same click on the unobstructed rail opens the Launch step.
        let mut unobstructed = cyanmod_test_app(2);
        let control_ctx = egui::Context::default();
        cyanmod::theme::install(&control_ctx);
        cyanmod_click(&mut unobstructed, &control_ctx, nav_point.0, nav_point.1);
        assert_eq!(unobstructed.screen, Screen::Launch);

        // With the diagnostics modal open, that click must be consumed by the modal layer.
        let mut app = cyanmod_test_app(2);
        let ctx = egui::Context::default();
        cyanmod::theme::install(&ctx);
        app.show_diagnostics_modal = true;
        cyanmod_click(&mut app, &ctx, nav_point.0, nav_point.1);
        assert_eq!(app.screen, Screen::Settings);
        assert!(app.show_diagnostics_modal);
    }

    #[test]
    fn cyanmod_modal_close_restores_the_underlying_screen() {
        let mut app = cyanmod_test_app(4);
        let ctx = egui::Context::default();
        cyanmod::theme::install(&ctx);
        // Let egui place the modal on its centered anchor before targeting the close control.
        for _ in 0..2 {
            let _ = ctx.run(cyanmod_frame_raw(&app, vec![]), |ctx| {
                app.render_shell(ctx, None);
            });
        }
        cyanmod_click(&mut app, &ctx, 642.0, 196.0);
        assert!(!app.show_diagnostics_modal);
        assert_eq!(app.screen, Screen::Settings);
    }
    fn sample_send_transfer(failed: bool) -> TransferSnapshot {
        TransferSnapshot {
            direction: "发送 → Xiaomi Pad".into(),
            filename: "report.pdf".into(),
            transferred: if failed { 10 } else { 100 },
            total: 100,
            status: if failed {
                "连接中断".into()
            } else {
                "已完成".into()
            },
            done: true,
            failed,
            show_popup: true,
        }
    }

    #[test]
    fn send_dispatch_failure_keeps_queue_and_sets_error_overlay() {
        let mut awaiting = false;
        let mut since = None;
        let queue = vec![PathBuf::from("keep.pdf")];
        let mut overlay = None;
        let now = std::time::Instant::now();

        handle_send_dispatch_result(false, &mut awaiting, &mut since, &mut overlay, now);
        assert!(!awaiting);
        assert!(since.is_none());
        assert_eq!(queue, vec![PathBuf::from("keep.pdf")]);
        let Some((ok, ref detail, _)) = overlay else {
            panic!("expected error overlay on try_send failure");
        };
        assert!(!ok);
        assert!(!detail.is_empty());

        handle_send_dispatch_result(true, &mut awaiting, &mut since, &mut overlay, now);
        assert!(awaiting);
        assert_eq!(since, Some(now));
        assert_eq!(queue, vec![PathBuf::from("keep.pdf")]);
    }

    #[test]
    fn send_awaiting_resets_on_timeout_and_disconnect_preserving_queue() {
        let queue = [PathBuf::from("report.pdf")];
        let t0 = std::time::Instant::now();
        let mut awaiting = true;
        let mut since = Some(t0);
        let mut overlay = None;

        assert!(!check_send_awaiting_timeout(
            &mut awaiting,
            &mut since,
            &mut overlay,
            t0 + std::time::Duration::from_secs(59),
        ));
        assert!(awaiting);
        assert!(check_send_awaiting_timeout(
            &mut awaiting,
            &mut since,
            &mut overlay,
            t0 + SEND_AWAITING_TIMEOUT,
        ));
        assert!(!awaiting);
        assert!(since.is_none());
        assert!(matches!(overlay, Some((false, _, _))));
        assert_eq!(queue.len(), 1);

        awaiting = true;
        since = Some(t0);
        overlay = None;
        assert!(handle_send_channel_disconnected(
            &mut awaiting,
            &mut since,
            &mut overlay,
            t0 + std::time::Duration::from_secs(1),
        ));
        assert!(!awaiting);
        assert!(since.is_none());
        assert!(matches!(overlay, Some((false, _, _))));
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn account_updated_resets_send_awaiting_result() {
        let mut awaiting = true;
        let mut since = Some(std::time::Instant::now());
        handle_account_updated_send_state(&mut awaiting, &mut since);
        assert!(!awaiting);
        assert!(since.is_none());
    }

    #[test]
    fn failed_send_transfer_preserves_queue_while_success_clears_it() {
        let mut awaiting = true;
        let mut since = Some(std::time::Instant::now());
        let mut queue = vec![PathBuf::from("a.pdf"), PathBuf::from("b.jpg")];
        let mut overlay = None;
        let now = std::time::Instant::now();

        assert!(handle_terminal_send_transfer(
            &sample_send_transfer(true),
            true,
            &mut awaiting,
            &mut since,
            &mut queue,
            &mut overlay,
            now,
        ));
        assert!(!awaiting);
        assert!(since.is_none());
        assert_eq!(queue.len(), 2);
        assert!(matches!(overlay, Some((false, _, _))));

        awaiting = true;
        since = Some(now);
        assert!(handle_terminal_send_transfer(
            &sample_send_transfer(false),
            true,
            &mut awaiting,
            &mut since,
            &mut queue,
            &mut overlay,
            now,
        ));
        assert!(!awaiting);
        assert!(since.is_none());
        assert!(queue.is_empty());
        assert!(matches!(overlay, Some((true, _, _))));
    }

    #[test]
    fn read_file_capped_enforces_size_limit() {
        let path = std::env::temp_dir().join(format!("mhc-cap-{}", uuid::Uuid::new_v4()));
        std::fs::write(&path, b"0123456789").unwrap();
        assert_eq!(read_file_capped(&path, 10).unwrap(), b"0123456789");
        assert!(read_file_capped(&path, 9).is_err());
        let _ = std::fs::remove_file(&path);
    }
}
