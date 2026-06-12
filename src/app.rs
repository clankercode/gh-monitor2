use std::time::Duration;

use eframe::egui;

use crate::animation::tween::{Easing, Tween};
use crate::animation::{AnimationManager, Property};
use crate::config::settings::Settings;
use crate::github::client::GitHubApiClient;
use crate::github::events::GhEvent;
use crate::github::poller::Poller;
use crate::state::db::Database;
use crate::state::store::EventGroup;
use crate::state::store::EventStore;
use crate::state::store::GroupAnimationState;
use crate::ui::overlay::Overlay;
use crate::ui::settings::SettingsState;
use crate::ui::theme;

pub enum ViewMode {
    Timeline,
    Settings,
}

pub struct App {
    pub timeline_state: Vec<EventGroup>,
    pub settings: Settings,
    pub settings_state: SettingsState,
    pub poll_handle: Option<tokio::task::JoinHandle<()>>,
    pub overlay: Overlay,
    pub event_store: EventStore,
    pub view_mode: ViewMode,
    pub event_rx: Option<tokio::sync::mpsc::Receiver<Vec<GhEvent>>>,
    db: Option<Database>,
    runtime: tokio::runtime::Runtime,
    animation_manager: AnimationManager,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply_theme(&cc.egui_ctx);

        let settings = Settings::load().unwrap_or_else(|e| {
            log::warn!("Failed to load settings: {e:#}");
            Settings::default()
        });
        let settings_state = SettingsState::new(&settings);

        let runtime = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");

        let db = Database::open_default()
            .map_err(|e| {
                log::warn!("Failed to open database: {e:#}");
                e
            })
            .ok();

        let mut event_store = EventStore::new();
        if let Some(ref d) = db
            && let Ok(events) =
                d.load_recent_events(chrono::Utc::now() - chrono::Duration::hours(24))
        {
            event_store.add_batch(events);
        }

        let mut app = Self {
            timeline_state: Vec::new(),
            settings,
            settings_state,
            poll_handle: None,
            overlay: Overlay::new(),
            event_store,
            view_mode: ViewMode::Timeline,
            event_rx: None,
            db,
            runtime,
            animation_manager: AnimationManager::new(),
        };

        if !app.settings.repos.is_empty() || !app.settings.orgs.is_empty() {
            app.start_poller();
        }

        app
    }

    pub fn start_poller(&mut self) {
        self.stop_poller();

        let token = self.settings.token_or_env();
        let client = match GitHubApiClient::new(token) {
            Ok(c) => c,
            Err(e) => {
                log::warn!("Failed to create GitHub API client: {e:#}");
                return;
            }
        };

        let poller = Poller::new(self.settings.poll_interval);
        let repos = self.settings.repos.clone();
        let orgs = self.settings.orgs.clone();

        let _guard = self.runtime.enter();
        let (rx, handle) = poller.spawn(client, repos, orgs);

        self.event_rx = Some(rx);
        self.poll_handle = Some(handle);
    }

    pub fn stop_poller(&mut self) {
        if let Some(handle) = self.poll_handle.take() {
            handle.abort();
        }
        self.event_rx = None;
    }

    fn process_incoming_events(&mut self) {
        let mut got_new = false;
        if let Some(rx) = &mut self.event_rx {
            while let Ok(batch) = rx.try_recv() {
                if let Some(ref db) = self.db
                    && let Err(e) = db.save_events(&batch)
                {
                    log::warn!("Failed to persist events: {e:#}");
                }
                self.event_store.add_batch(batch);
                got_new = true;
            }
        }
        if got_new {
            self.event_store.prune_old_events();
            let previous: Vec<EventGroup> = self
                .timeline_state
                .iter()
                .filter(|g| !matches!(g.animation_state, GroupAnimationState::Removing { .. }))
                .cloned()
                .collect();
            self.timeline_state = self.event_store.group_events_with_animation(&previous);
            self.start_group_animations();
        }
    }

    fn start_group_animations(&mut self) {
        let mgr = &mut self.animation_manager;
        let groups = &self.timeline_state;
        for group in groups {
            let id = group.animation_id();
            match &group.animation_state {
                GroupAnimationState::NewEntry { .. } => {
                    mgr.start_animation(
                        id.clone(),
                        Property::Opacity,
                        Tween::new(0.0, 1.0, Duration::from_millis(400)),
                    );
                    mgr.start_animation(
                        id.clone(),
                        Property::SlideY,
                        Tween::new(20.0, 0.0, Duration::from_millis(400)),
                    );
                }
                GroupAnimationState::Updated { .. } => {
                    let mut tween = Tween::new(0.0, 1.0, Duration::from_millis(600));
                    tween.easing = Easing::EaseInOutQuad;
                    mgr.start_animation(id.clone(), Property::Highlight, tween);
                }
                GroupAnimationState::Removing { .. } => {
                    let current = mgr.get_value(&id, Property::Opacity).unwrap_or(1.0);
                    mgr.start_animation(
                        id.clone(),
                        Property::Opacity,
                        Tween::new(current, 0.0, Duration::from_millis(300)),
                    );
                }
                GroupAnimationState::Idle => {}
            }
        }
    }

    fn handle_keyboard_input(&self, ctx: &egui::Context) {
        let (minimize, quit) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::Q) && i.modifiers.ctrl,
            )
        });
        if minimize {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        self.handle_keyboard_input(&ctx);
        self.overlay.update(&ctx);
        self.process_incoming_events();

        let delta = Duration::from_secs_f32(ui.input(|i| i.stable_dt));
        let _ = self.animation_manager.update(delta);

        {
            let am = &self.animation_manager;
            self.timeline_state.retain(|g| {
                if matches!(g.animation_state, GroupAnimationState::Removing { .. }) {
                    am.is_animating(&g.animation_id())
                } else {
                    true
                }
            });
        }

        if self.animation_manager.has_active() {
            ui.ctx().request_repaint();
        }

        let opacity = self.overlay.opacity;
        let bg_with_opacity =
            egui::Color32::from_rgba_premultiplied(11, 15, 19, (opacity * 225.0) as u8);

        egui::Frame::NONE
            .inner_margin(egui::Margin::same(8))
            .fill(bg_with_opacity)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let title_rect = ui.heading(
                        egui::RichText::new(" gh-monitor2")
                            .color(theme::ACCENT_GREEN)
                            .strong(),
                    );
                    let drag =
                        ui.interact(title_rect.rect, ui.id().with("drag"), egui::Sense::drag());
                    if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if drag.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(
                                egui::RichText::new("\u{2715}")
                                    .color(theme::ERROR)
                                    .size(14.0),
                            )
                            .clicked()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        if ui
                            .button(
                                egui::RichText::new("\u{2500}")
                                    .color(theme::TEXT_DIM)
                                    .size(14.0),
                            )
                            .clicked()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }

                        let gear_text = match self.view_mode {
                            ViewMode::Timeline => "\u{2699}",
                            ViewMode::Settings => "\u{2190}",
                        };
                        if ui
                            .button(
                                egui::RichText::new(gear_text)
                                    .color(theme::TEXT_PRIMARY)
                                    .size(16.0),
                            )
                            .clicked()
                        {
                            self.view_mode = match self.view_mode {
                                ViewMode::Timeline => ViewMode::Settings,
                                ViewMode::Settings => ViewMode::Timeline,
                            };
                        }
                    });
                });

                ui.add_space(2.0);

                ui.separator();
                ui.add_space(4.0);

                match self.view_mode {
                    ViewMode::Timeline => {
                        crate::ui::timeline::show_timeline(
                            ui,
                            &self.timeline_state,
                            &self.animation_manager,
                        );
                    }
                    ViewMode::Settings => {
                        let saved = crate::ui::settings::show_settings(
                            ui,
                            &mut self.settings,
                            &mut self.settings_state,
                        );
                        self.settings_state.apply_removals(&mut self.settings);
                        if saved {
                            if self.settings_state.token_input.trim().is_empty() {
                                self.settings.token = None;
                            } else {
                                self.settings.token =
                                    Some(self.settings_state.token_input.trim().to_string());
                            }
                            if let Err(e) = self.settings.save() {
                                log::warn!("Failed to save settings: {e:#}");
                            } else {
                                log::info!(
                                    "Settings saved to {}",
                                    Settings::config_path().display()
                                );
                            }
                            if !self.settings.repos.is_empty() || !self.settings.orgs.is_empty() {
                                self.start_poller();
                            } else {
                                self.stop_poller();
                            }
                        }
                    }
                }
            });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
}
