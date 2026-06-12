use std::time::Duration;

use gh_monitor2::animation::tween::Tween;
use gh_monitor2::animation::{AnimationManager, Property};

#[test]
fn test_manager_starts_empty() {
    let mgr = AnimationManager::new();
    assert!(!mgr.has_active());
    assert!(!mgr.is_animating("anything"));
    assert_eq!(mgr.get_value("anything", Property::Opacity), None);
}

#[test]
fn test_start_animation_get_value() {
    let mut mgr = AnimationManager::new();
    mgr.start_animation(
        "group1".to_string(),
        Property::Opacity,
        Tween::new(0.0, 1.0, Duration::from_millis(200)),
    );
    assert!(mgr.has_active());
    assert!(mgr.is_animating("group1"));
    let val = mgr.get_value("group1", Property::Opacity).unwrap();
    assert_eq!(val, 0.0);
}

#[test]
fn test_start_animation_replaces_existing() {
    let mut mgr = AnimationManager::new();
    mgr.start_animation(
        "group1".to_string(),
        Property::Opacity,
        Tween::new(0.0, 1.0, Duration::from_millis(200)),
    );
    mgr.start_animation(
        "group1".to_string(),
        Property::Opacity,
        Tween::new(0.5, 1.0, Duration::from_millis(300)),
    );
    let updates = mgr.update(Duration::ZERO);
    assert_eq!(updates.len(), 1);
    let val = updates[0].2;
    assert!((val - 0.5).abs() < 0.001, "expected 0.5, got {val}");
}

#[test]
fn test_update_advances_tweens() {
    let mut mgr = AnimationManager::new();
    mgr.start_animation(
        "group1".to_string(),
        Property::Opacity,
        Tween::new(0.0, 1.0, Duration::from_millis(1000)),
    );
    let results = mgr.update(Duration::from_millis(500));
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0, "group1");
    assert_eq!(results[0].1, Property::Opacity);
    let val = results[0].2;
    assert!(
        val > 0.0 && val < 1.0,
        "expected intermediate value, got {val}"
    );
    assert!(mgr.has_active());
}

#[test]
fn test_update_returns_values() {
    let mut mgr = AnimationManager::new();
    let tween = Tween::new(0.0, 100.0, Duration::from_millis(200));
    mgr.start_animation("id".to_string(), Property::SlideY, tween);
    let results = mgr.update(Duration::from_millis(100));
    assert_eq!(results.len(), 1);
    assert!((results[0].2 - 0.0).abs() > 0.001 || results[0].2 > 0.0);
    let val = results[0].2;
    assert!(val > 0.0, "expected >0, got {val}");
}

#[test]
fn test_is_animating_true_when_active() {
    let mut mgr = AnimationManager::new();
    mgr.start_animation(
        "g1".to_string(),
        Property::Opacity,
        Tween::new(0.0, 1.0, Duration::from_secs(1)),
    );
    assert!(mgr.is_animating("g1"));
    mgr.update(Duration::from_millis(500));
    assert!(mgr.is_animating("g1"));
}

#[test]
fn test_is_animating_false_when_done() {
    let mut mgr = AnimationManager::new();
    mgr.start_animation(
        "g1".to_string(),
        Property::Opacity,
        Tween::new(0.0, 1.0, Duration::from_millis(200)),
    );
    mgr.update(Duration::from_millis(200));
    assert!(!mgr.is_animating("g1"));
    assert!(!mgr.has_active());
}

#[test]
fn test_clear_removes_all() {
    let mut mgr = AnimationManager::new();
    mgr.start_animation(
        "a".to_string(),
        Property::Opacity,
        Tween::new(0.0, 1.0, Duration::from_secs(1)),
    );
    mgr.start_animation(
        "b".to_string(),
        Property::SlideY,
        Tween::new(0.0, 50.0, Duration::from_secs(1)),
    );
    assert!(mgr.has_active());
    mgr.clear();
    assert!(!mgr.has_active());
    assert!(!mgr.is_animating("a"));
    assert!(!mgr.is_animating("b"));
}

#[test]
fn test_has_active() {
    let mut mgr = AnimationManager::new();
    assert!(!mgr.has_active());
    mgr.start_animation(
        "x".to_string(),
        Property::Highlight,
        Tween::new(0.0, 1.0, Duration::from_millis(100)),
    );
    assert!(mgr.has_active());
    mgr.update(Duration::from_millis(100));
    assert!(!mgr.has_active());
}

#[test]
fn test_multiple_properties_same_id() {
    let mut mgr = AnimationManager::new();
    mgr.start_animation(
        "grp".to_string(),
        Property::Opacity,
        Tween::new(0.0, 1.0, Duration::from_millis(300)),
    );
    mgr.start_animation(
        "grp".to_string(),
        Property::SlideY,
        Tween::new(10.0, 0.0, Duration::from_millis(300)),
    );
    let opacity = mgr.get_value("grp", Property::Opacity).unwrap();
    let slide = mgr.get_value("grp", Property::SlideY).unwrap();
    assert_eq!(opacity, 0.0);
    assert_eq!(slide, 10.0);
    let results = mgr.update(Duration::from_millis(150));
    assert_eq!(results.len(), 2);
    assert!(mgr.is_animating("grp"));
    let op_val = mgr.get_value("grp", Property::Opacity).unwrap();
    let sl_val = mgr.get_value("grp", Property::SlideY).unwrap();
    assert!(op_val > 0.0, "opacity should have advanced, got {op_val}");
    assert!(sl_val < 10.0, "slide should have decreased, got {sl_val}");
}

#[test]
fn test_get_value_returns_none_for_unknown() {
    let mgr = AnimationManager::new();
    assert_eq!(mgr.get_value("nope", Property::Opacity), None);
    let mut mgr = AnimationManager::new();
    mgr.start_animation(
        "exists".to_string(),
        Property::Opacity,
        Tween::new(0.0, 1.0, Duration::from_secs(1)),
    );
    assert_eq!(mgr.get_value("exists", Property::SlideY), None);
    assert_eq!(mgr.get_value("other", Property::Opacity), None);
}
