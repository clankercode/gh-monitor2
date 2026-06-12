use std::collections::HashMap;

use eframe::egui;

use crate::animation::{AnimationManager, Property};
use crate::github::events::GhEventType;
use crate::state::store::EventGroup;
use crate::ui::theme;

pub fn show_event_group(ui: &mut egui::Ui, group: &EventGroup, animations: &AnimationManager) {
    let anim_id = group.animation_id();
    let opacity = animations
        .get_value(&anim_id, Property::Opacity)
        .unwrap_or(1.0);
    let slide_offset = animations
        .get_value(&anim_id, Property::SlideY)
        .unwrap_or(0.0);
    let highlight = animations
        .get_value(&anim_id, Property::Highlight)
        .unwrap_or(0.0);
    let highlight_pulse = (highlight * std::f32::consts::PI).sin();

    if slide_offset.abs() > 0.1 {
        ui.add_space(slide_offset);
    }

    let is_standalone = group
        .events
        .first()
        .is_some_and(|e| e.event_type == GhEventType::NewRepo);

    let repo_col = theme::repo_color(&group.repo);
    let border_col = if is_standalone {
        theme::ACCENT_CYAN
    } else {
        repo_col
    };

    let id = ui.id().with(&group.repo).with(group.time_range.clone());

    let is_hovered = ui.rect_contains_pointer(ui.available_rect_before_wrap());
    let hover_t = ui.ctx().animate_bool(id.with("hover"), is_hovered);

    let fill_base = if hover_t > 0.5 {
        theme::BG_HOVER
    } else {
        let t = hover_t;
        let bg_from = theme::BG_GROUP;
        let bg_to = theme::BG_HOVER;
        egui::Color32::from_rgba_premultiplied(
            (bg_from.r() as f32 + (bg_to.r() as f32 - bg_from.r() as f32) * t) as u8,
            (bg_from.g() as f32 + (bg_to.g() as f32 - bg_from.g() as f32) * t) as u8,
            (bg_from.b() as f32 + (bg_to.b() as f32 - bg_from.b() as f32) * t) as u8,
            (bg_from.a() as f32 + (bg_to.a() as f32 - bg_from.a() as f32) * t) as u8,
        )
    };

    let fill = egui::Color32::from_rgba_premultiplied(
        (fill_base.r() as f32 * opacity) as u8,
        (fill_base.g() as f32 * opacity) as u8,
        (fill_base.b() as f32 * opacity) as u8,
        (fill_base.a() as f32 * opacity) as u8,
    );

    let glow_alpha = (hover_t * 40.0 + highlight_pulse * 100.0) as u8;
    let stroke_width = 1.0 + hover_t + highlight_pulse * 2.0;
    let border_stroke = egui::Stroke::new(
        stroke_width,
        egui::Color32::from_rgba_premultiplied(
            border_col.r(),
            border_col.g(),
            border_col.b(),
            (180.0 + glow_alpha as f32 * 0.75).min(255.0) as u8,
        ),
    );

    let frame = egui::Frame::group(ui.style())
        .fill(fill)
        .stroke(border_stroke)
        .inner_margin(egui::Margin::same(6))
        .corner_radius(if is_standalone { 6 } else { 4 });

    let available = ui.available_width();

    let inner = frame.show(ui, |ui| {
        ui.set_min_width(available - 16.0);

        ui.horizontal(|ui: &mut egui::Ui| {
            let icon = if is_standalone {
                "\u{2b50}"
            } else {
                group
                    .events
                    .first()
                    .map(|e| e.event_type.icon())
                    .unwrap_or("\u{1f4cb}")
            };
            ui.label(egui::RichText::new(icon).size(if is_standalone { 16.0 } else { 14.0 }));

            let name_text = if group.repo.chars().count() > 30 {
                let chars: Vec<char> = group.repo.chars().collect();
                let start: String = chars.iter().take(14).collect();
                let end: String = chars
                    .iter()
                    .rev()
                    .take(13)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                format!("{start}...{end}")
            } else {
                group.repo.clone()
            };
            ui.label(
                egui::RichText::new(name_text)
                    .color(repo_col)
                    .strong()
                    .size(if is_standalone { 15.0 } else { 13.0 }),
            );

            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui: &mut egui::Ui| {
                    ui.label(
                        egui::RichText::new(&group.time_range)
                            .color(theme::TEXT_DIM)
                            .small(),
                    );
                },
            );
        });

        if !is_standalone {
            let mut counts: HashMap<GhEventType, usize> = HashMap::new();
            for ev in &group.events {
                *counts.entry(ev.event_type).or_default() += 1;
            }
            let parts: Vec<String> = counts
                .iter()
                .map(|(et, n)| {
                    if *n == 1 {
                        format!("1 {}", et.label())
                    } else {
                        format!("{} {}", n, et.label_plural())
                    }
                })
                .collect();
            let summary = parts.join("  \u{00b7}  ");
            ui.label(egui::RichText::new(summary).color(theme::TEXT_DIM).small());
        }
    });

    let clickable = ui.interact(inner.response.rect, id, egui::Sense::click());
    if clickable.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if clickable.clicked()
        && let Some(url) = group.events.iter().find_map(|e| e.url.as_ref())
    {
        let _ = open::that(url);
    }
}
