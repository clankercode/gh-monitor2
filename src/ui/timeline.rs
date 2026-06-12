use eframe::egui;

use crate::animation::AnimationManager;
use crate::state::store::EventGroup;
use crate::ui::theme;

pub fn show_timeline(ui: &mut egui::Ui, groups: &[EventGroup], animations: &AnimationManager) {
    if groups.is_empty() {
        let time = ui.ctx().input(|i| i.time);
        let pulse = ((time * 2.0).sin() * 0.5 + 0.5) as f32;
        let alpha = (80.0 + pulse * 175.0) as u8;
        let col = egui::Color32::from_rgba_premultiplied(120, 135, 150, alpha);
        let available = ui.available_size();
        let text = "Waiting for events...";
        ui.vertical_centered(|ui| {
            ui.add_space(available.y * 0.3);
            ui.label(egui::RichText::new(text).color(col).italics().size(14.0));
        });
        return;
    }

    let total_events: usize = groups.iter().map(|g| g.events.len()).sum();

    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for group in groups {
                crate::ui::event_group::show_event_group(ui, group, animations);
                ui.add_space(4.0);
            }
        });

    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("Tracking {} event(s)", total_events))
                .color(theme::TEXT_DIM)
                .small(),
        );
    });
}
