use std::time::Duration;

use gh_monitor2::animation::tween::{Easing, Tween};

#[test]
fn test_tween_starts_at_start_value() {
    let tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    assert_eq!(tween.value(), 0.0);
}

#[test]
fn test_tween_ends_at_end_value() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    tween.advance(Duration::from_secs(1));
    let val = tween.value();
    assert!((val - 100.0).abs() < 0.001, "expected ~100.0, got {val}");
}

#[test]
fn test_tween_interpolates_linear() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_millis(1000));
    tween.easing = Easing::EaseOutCubic;
    tween.advance(Duration::from_millis(500));
    let val = tween.value();
    assert!(
        val > 0.0 && val < 100.0,
        "expected intermediate value, got {val}"
    );
}

#[test]
fn test_tween_is_finished_after_duration() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    assert!(!tween.is_finished());
    tween.advance(Duration::from_secs(1));
    assert!(tween.is_finished());
}

#[test]
fn test_tween_zero_duration_returns_end() {
    let tween = Tween::new(0.0, 100.0, Duration::ZERO);
    assert_eq!(tween.value(), 100.0);
}

#[test]
fn test_easing_out_cubic_at_zero_is_zero() {
    let val = Easing::EaseOutCubic.at(0.0);
    assert!((val - 0.0).abs() < 0.001, "expected 0.0, got {val}");
}

#[test]
fn test_easing_out_cubic_at_one_is_one() {
    let val = Easing::EaseOutCubic.at(1.0);
    assert!((val - 1.0).abs() < 0.001, "expected 1.0, got {val}");
}

#[test]
fn test_easing_out_cubic_midpoint() {
    let val = Easing::EaseOutCubic.at(0.5);
    let expected = 1.0 - (1.0 - 0.5f32).powi(3);
    assert!(
        (val - expected).abs() < 0.001,
        "expected {expected}, got {val}"
    );
    assert!(val > 0.5, "EaseOutCubic at 0.5 should be > 0.5, got {val}");
}

#[test]
fn test_easing_in_out_quad_at_zero_and_one() {
    let at_zero = Easing::EaseInOutQuad.at(0.0);
    let at_one = Easing::EaseInOutQuad.at(1.0);
    assert!((at_zero - 0.0).abs() < 0.001, "expected 0.0, got {at_zero}");
    assert!((at_one - 1.0).abs() < 0.001, "expected 1.0, got {at_one}");
}

#[test]
fn test_elastic_at_boundaries() {
    let at_zero = Easing::Elastic.at(0.0);
    let at_one = Easing::Elastic.at(1.0);
    assert!((at_zero - 0.0).abs() < 0.001, "expected 0.0, got {at_zero}");
    assert!((at_one - 1.0).abs() < 0.001, "expected 1.0, got {at_one}");
}

#[test]
fn test_tween_advance_increments_elapsed() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(2));
    assert_eq!(tween.elapsed, Duration::ZERO);
    tween.advance(Duration::from_millis(500));
    assert_eq!(tween.elapsed, Duration::from_millis(500));
    tween.advance(Duration::from_millis(300));
    assert_eq!(tween.elapsed, Duration::from_millis(800));
}

#[test]
fn test_tween_advance_returns_true_when_finished() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    let finished = tween.advance(Duration::from_millis(500));
    assert!(!finished);
    let finished = tween.advance(Duration::from_millis(500));
    assert!(finished);
}
