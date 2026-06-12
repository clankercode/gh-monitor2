use eframe::egui;

use crate::config::settings::Settings;
use crate::ui::theme;

pub struct SettingsState {
    repo_input: String,
    org_input: String,
    pub token_input: String,
    remove_repo_idx: Option<usize>,
    remove_org_idx: Option<usize>,
    pub save_flash: Option<f32>,
}

impl SettingsState {
    pub fn new(settings: &Settings) -> Self {
        Self {
            repo_input: String::new(),
            org_input: String::new(),
            token_input: settings.token.clone().unwrap_or_default(),
            remove_repo_idx: None,
            remove_org_idx: None,
            save_flash: None,
        }
    }

    pub fn apply_removals(&mut self, settings: &mut Settings) {
        if let Some(idx) = self.remove_repo_idx.take()
            && idx < settings.repos.len()
        {
            settings.repos.remove(idx);
        }
        if let Some(idx) = self.remove_org_idx.take()
            && idx < settings.orgs.len()
        {
            settings.orgs.remove(idx);
        }
    }
}

pub fn show_settings(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    state: &mut SettingsState,
) -> bool {
    ui.heading(
        egui::RichText::new("Settings")
            .color(theme::ACCENT_CYAN)
            .strong(),
    );
    ui.add_space(8.0);

    ui.label(
        egui::RichText::new("Repositories")
            .color(theme::TEXT_PRIMARY)
            .strong(),
    );
    ui.add_space(2.0);

    egui::Frame::group(ui.style())
        .fill(theme::BG_GROUP)
        .corner_radius(4u8)
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            if settings.repos.is_empty() {
                ui.label(
                    egui::RichText::new("No repos tracked")
                        .color(theme::TEXT_DIM)
                        .small(),
                );
            } else {
                let mut to_remove: Option<usize> = None;
                for (i, repo) in settings.repos.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let col = theme::repo_color(repo);
                        ui.label(egui::RichText::new("\u{1f4c1}").small());
                        ui.label(egui::RichText::new(repo.as_str()).color(col).small());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(egui::RichText::new("\u{2715}").color(theme::ERROR).small())
                                .clicked()
                            {
                                to_remove = Some(i);
                            }
                        });
                    });
                }
                if let Some(idx) = to_remove {
                    state.remove_repo_idx = Some(idx);
                }
            }
        });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let input = egui::TextEdit::singleline(&mut state.repo_input)
            .hint_text("owner/repo")
            .desired_width(180.0);
        ui.add(input);
        if ui.button("Add").clicked() && !state.repo_input.trim().is_empty() {
            settings.repos.push(state.repo_input.trim().to_string());
            state.repo_input.clear();
        }
    });

    ui.add_space(8.0);
    ui.label(
        egui::RichText::new("Organizations")
            .color(theme::TEXT_PRIMARY)
            .strong(),
    );
    ui.add_space(2.0);

    egui::Frame::group(ui.style())
        .fill(theme::BG_GROUP)
        .corner_radius(4u8)
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            if settings.orgs.is_empty() {
                ui.label(
                    egui::RichText::new("No orgs tracked")
                        .color(theme::TEXT_DIM)
                        .small(),
                );
            } else {
                let mut to_remove: Option<usize> = None;
                for (i, org) in settings.orgs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("\u{1f3e2}").small());
                        ui.label(
                            egui::RichText::new(org.as_str())
                                .color(theme::ACCENT_GREEN)
                                .small(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(egui::RichText::new("\u{2715}").color(theme::ERROR).small())
                                .clicked()
                            {
                                to_remove = Some(i);
                            }
                        });
                    });
                }
                if let Some(idx) = to_remove {
                    state.remove_org_idx = Some(idx);
                }
            }
        });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let input = egui::TextEdit::singleline(&mut state.org_input)
            .hint_text("org-name")
            .desired_width(180.0);
        ui.add(input);
        if ui.button("Add").clicked() && !state.org_input.trim().is_empty() {
            settings.orgs.push(state.org_input.trim().to_string());
            state.org_input.clear();
        }
    });

    ui.add_space(8.0);
    ui.label(
        egui::RichText::new("GitHub Token")
            .color(theme::TEXT_PRIMARY)
            .strong(),
    );
    ui.add_space(2.0);
    let token_input = egui::TextEdit::singleline(&mut state.token_input)
        .password(true)
        .hint_text("ghp_...")
        .desired_width(ui.available_width());
    ui.add(token_input);

    ui.add_space(8.0);
    ui.label(
        egui::RichText::new("Poll Interval")
            .color(theme::TEXT_PRIMARY)
            .strong(),
    );
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        let slider = egui::Slider::new(&mut settings.poll_interval, 10..=3600)
            .text("seconds")
            .step_by(10.0);
        ui.add(slider);
    });

    ui.add_space(12.0);
    ui.vertical_centered(|ui| {
        let btn = egui::Button::new(
            egui::RichText::new("Save Settings")
                .color(theme::BG_DARK)
                .strong(),
        );
        let response = ui.add(btn);
        if response.clicked() {
            state.save_flash = Some(1.0);
            return true;
        }
        if let Some(ref mut flash) = state.save_flash {
            *flash -= 0.02;
            if *flash > 0.0 {
                ui.label(
                    egui::RichText::new("Saved")
                        .color(theme::ACCENT_GREEN)
                        .small(),
                );
            } else {
                state.save_flash = None;
            }
        }
        false
    });
    false
}
