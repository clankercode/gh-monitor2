use eframe::egui;

pub struct Overlay {
    pub hovered: bool,
    pub opacity: f32,
    pub target_opacity: f32,
}

impl Default for Overlay {
    fn default() -> Self {
        Self {
            hovered: false,
            opacity: 0.3,
            target_opacity: 0.3,
        }
    }
}

impl Overlay {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        let hover_pos = ctx.input(|i| i.pointer.hover_pos());
        let content_rect = ctx.input(|i| i.content_rect());
        self.hovered = hover_pos.is_some_and(|pos| content_rect.contains(pos));

        if self.hovered {
            self.target_opacity = 0.95;
        } else {
            self.target_opacity = 0.3;
        }

        let diff = self.target_opacity - self.opacity;
        if diff.abs() > 0.001 {
            self.opacity += diff * 0.1;
            ctx.request_repaint();
        } else {
            self.opacity = self.target_opacity;
        }

        self.opacity = self.opacity.clamp(0.0, 1.0);
    }

    pub fn is_interactive(&self) -> bool {
        self.opacity > 0.5
    }
}
