pub mod tween;

use std::time::Duration;

use crate::animation::tween::Tween;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Property {
    Opacity,
    SlideY,
    Highlight,
}

struct ActiveTween {
    id: String,
    property: Property,
    tween: Tween,
}

#[derive(Default)]
pub struct AnimationManager {
    active_tweens: Vec<ActiveTween>,
}

impl AnimationManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_animation(&mut self, id: String, property: Property, tween: Tween) {
        self.active_tweens
            .retain(|t| !(t.id == id && t.property == property));
        self.active_tweens.push(ActiveTween {
            id,
            property,
            tween,
        });
    }

    pub fn update(&mut self, delta: Duration) -> Vec<(String, Property, f32)> {
        let mut results = Vec::new();
        self.active_tweens.retain_mut(|t| {
            let finished = t.tween.advance(delta);
            results.push((t.id.clone(), t.property, t.tween.value()));
            !finished
        });
        results
    }

    pub fn get_value(&self, id: &str, property: Property) -> Option<f32> {
        self.active_tweens
            .iter()
            .find(|t| t.id == id && t.property == property)
            .map(|t| t.tween.value())
    }

    pub fn is_animating(&self, id: &str) -> bool {
        self.active_tweens.iter().any(|t| t.id == id)
    }

    pub fn clear(&mut self) {
        self.active_tweens.clear();
    }

    pub fn has_active(&self) -> bool {
        !self.active_tweens.is_empty()
    }
}
