use chrono::{Duration as ChronoDuration, Utc};

use gh_monitor2::github::events::{GhEvent, GhEventType};
use gh_monitor2::state::store::{EventStore, GroupAnimationState};

fn make_event(event_type: GhEventType, repo: &str, secs_ago: i64) -> GhEvent {
    GhEvent {
        event_type,
        repo: repo.to_string(),
        timestamp: Utc::now() - ChronoDuration::seconds(secs_ago),
        actor: "test_user".to_string(),
        url: None,
    }
}

#[test]
fn test_new_group_gets_new_entry_state() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    let groups = store.group_events_with_animation(&[]);
    assert_eq!(groups.len(), 1);
    assert_eq!(
        groups[0].animation_state,
        GroupAnimationState::NewEntry { progress: 0.0 }
    );
}

#[test]
fn test_updated_group_gets_updated_state() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 60));
    let prev = store.group_events_with_animation(&[]);
    assert_eq!(prev.len(), 1);

    store.add(make_event(GhEventType::MergedPR, "owner/repo", 30));
    let next = store.group_events_with_animation(&prev);
    assert_eq!(next.len(), 1);
    assert_eq!(
        next[0].animation_state,
        GroupAnimationState::Updated { progress: 0.0 }
    );
}

#[test]
fn test_unchanged_group_gets_idle_state() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    let prev = store.group_events_with_animation(&[]);
    assert_eq!(prev.len(), 1);

    let next = store.group_events_with_animation(&prev);
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].animation_state, GroupAnimationState::Idle);
}

#[test]
fn test_removed_group_gets_removing_state() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    let prev = store.group_events_with_animation(&[]);
    assert_eq!(prev.len(), 1);

    store.clear();
    let next = store.group_events_with_animation(&prev);
    let removed = next.iter().find(|g| g.repo == "owner/repo").unwrap();
    assert_eq!(
        removed.animation_state,
        GroupAnimationState::Removing { progress: 0.0 }
    );
}
