//! Tweening engine for smooth UI animations.

use std::time::Duration;

/// Easing functions supported by [`Tween`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Easing {
    /// Default — snappy deceleration.
    EaseOutCubic,
    /// Smooth in and out.
    EaseInOutQuad,
    /// Overshoot bounce.
    Elastic,
}

/// A scalar tween from `start` to `end` over `duration`.
#[derive(Debug, Clone, Copy)]
pub struct Tween {
    pub start: f32,
    pub end: f32,
    pub duration: Duration,
    pub elapsed: Duration,
    pub easing: Easing,
}

impl Tween {
    /// Create a new tween with the default easing (EaseOutCubic).
    pub fn new(start: f32, end: f32, duration: Duration) -> Self {
        Self {
            start,
            end,
            duration,
            elapsed: Duration::ZERO,
            easing: Easing::EaseOutCubic,
        }
    }

    /// Current interpolated value.
    pub fn value(&self) -> f32 {
        if self.duration.is_zero() {
            return self.end;
        }
        let t = (self.elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0);
        self.start + (self.end - self.start) * self.easing.at(t)
    }

    /// Advance elapsed time by `delta`. Returns `true` once finished.
    pub fn advance(&mut self, delta: Duration) -> bool {
        self.elapsed += delta;
        self.elapsed >= self.duration
    }

    /// Whether the tween has completed.
    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }
}

impl Easing {
    /// Compute the eased progress for raw `t` in `0.0..=1.0`.
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Easing::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Easing::Elastic => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let p = 0.3_f32;
                    -(2.0_f32.powf(-10.0 * t)
                        * ((t * 10.0 - p / 4.0) * std::f32::consts::TAU / p).sin())
                }
            }
        }
    }
}
