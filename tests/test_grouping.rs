use std::time::Duration;

use chrono::{Duration as ChronoDuration, Utc};

use gh_monitor2::github::events::{GhEvent, GhEventType};
use gh_monitor2::state::store::EventStore;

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
fn test_empty_store() {
    let store = EventStore::new();
    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
    assert!(store.group_events().is_empty());
}

#[test]
fn test_single_event() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    assert_eq!(store.len(), 1);
    let groups = store.group_events();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].repo, "owner/repo");
    assert!(!groups[0].is_standalone);
    assert_eq!(groups[0].events.len(), 1);
}

#[test]
fn test_same_repo_groups_together() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    store.add(make_event(GhEventType::MergedPR, "owner/repo", 60));
    store.add(make_event(GhEventType::NewIssue, "owner/repo", 120));
    let groups = store.group_events();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].events.len(), 3);
    assert_eq!(groups[0].repo, "owner/repo");
}

#[test]
fn test_new_repo_standalone() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewRepo, "owner/repo", 30));
    store.add(make_event(GhEventType::NewPR, "owner/repo", 60));
    let groups = store.group_events();
    assert_eq!(groups.len(), 2);
    let standalone = groups.iter().find(|g| g.is_standalone).unwrap();
    assert!(standalone.is_standalone);
    assert_eq!(standalone.events.len(), 1);
    assert_eq!(standalone.events[0].event_type, GhEventType::NewRepo);
    let grouped = groups.iter().find(|g| !g.is_standalone).unwrap();
    assert!(!grouped.is_standalone);
    assert_eq!(grouped.events.len(), 1);
    assert_eq!(grouped.events[0].event_type, GhEventType::NewPR);
}

#[test]
fn test_different_repos_separate_groups() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo1", 30));
    store.add(make_event(GhEventType::NewPR, "owner/repo2", 60));
    let groups = store.group_events();
    assert_eq!(groups.len(), 2);
    assert!(groups.iter().any(|g| g.repo == "owner/repo1"));
    assert!(groups.iter().any(|g| g.repo == "owner/repo2"));
}

#[test]
fn test_humanize_just_now() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 10));
    let groups = store.group_events();
    assert_eq!(groups[0].time_range, "just now");
}

#[test]
fn test_humanize_minutes() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 120));
    let groups = store.group_events();
    assert!(groups[0].time_range.contains("m ago"));
}

#[test]
fn test_humanize_minutes_range() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 120));
    store.add(make_event(GhEventType::MergedPR, "owner/repo", 300));
    let groups = store.group_events();
    assert!(groups[0].time_range.contains("m ago"));
    assert!(groups[0].time_range.contains('-'));
}

#[test]
fn test_humanize_hours() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 7200));
    let groups = store.group_events();
    assert!(groups[0].time_range.contains("h ago"));
}

#[test]
fn test_humanize_hours_range() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 3600));
    store.add(make_event(GhEventType::MergedPR, "owner/repo", 7200));
    let groups = store.group_events();
    assert!(groups[0].time_range.contains("h ago"));
    assert!(groups[0].time_range.contains('-'));
}

#[test]
fn test_humanize_days() {
    let mut store = EventStore::with_max_age(Duration::from_secs(7 * 86400));
    store.add(make_event(GhEventType::NewPR, "owner/repo", 172800));
    let groups = store.group_events_with_counts();
    assert!(groups[0].time_range.contains("d ago"));
}

#[test]
fn test_prune_old_events() {
    let mut store = EventStore::with_max_age(Duration::from_secs(3600));
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    store.add(make_event(GhEventType::NewPR, "owner/repo", 7200));
    assert_eq!(store.len(), 2);
    store.prune_old_events();
    assert_eq!(store.len(), 1);
}

#[test]
fn test_counts_per_event_type() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    store.add(make_event(GhEventType::NewPR, "owner/repo", 60));
    store.add(make_event(GhEventType::MergedPR, "owner/repo", 120));
    let groups = store.group_events_with_counts();
    assert_eq!(groups.len(), 1);
    let counts = &groups[0].counts;
    assert_eq!(*counts.get(&GhEventType::NewPR).unwrap(), 2);
    assert_eq!(*counts.get(&GhEventType::MergedPR).unwrap(), 1);
}

#[test]
fn test_counts_empty_without_flag() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    let groups = store.group_events();
    assert!(groups[0].counts.is_empty());
}

#[test]
fn test_interleaved_by_recency() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo1", 30));
    store.add(make_event(GhEventType::NewRepo, "owner/repo2", 60));
    let groups = store.group_events();
    assert!(!groups[0].is_standalone);
    assert!(groups[1].is_standalone);
    assert_eq!(groups[0].repo, "owner/repo1");
    assert_eq!(groups[1].repo, "owner/repo2");
}

#[test]
fn test_clear() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/repo", 30));
    assert!(!store.is_empty());
    store.clear();
    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
}

#[test]
fn test_add_batch() {
    let mut store = EventStore::new();
    let events = vec![
        make_event(GhEventType::NewPR, "owner/repo1", 30),
        make_event(GhEventType::NewIssue, "owner/repo2", 60),
    ];
    store.add_batch(events);
    assert_eq!(store.len(), 2);
    let groups = store.group_events();
    assert_eq!(groups.len(), 2);
}

#[test]
fn test_multiple_new_repo_events_standalone() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewRepo, "owner/repo1", 30));
    store.add(make_event(GhEventType::NewRepo, "owner/repo2", 60));
    let groups = store.group_events();
    assert_eq!(groups.len(), 2);
    assert!(groups.iter().all(|g| g.is_standalone));
}

#[test]
fn test_grouped_sorted_by_recency() {
    let mut store = EventStore::new();
    store.add(make_event(GhEventType::NewPR, "owner/older", 300));
    store.add(make_event(GhEventType::NewPR, "owner/newer", 30));
    let groups = store.group_events();
    assert_eq!(groups[0].repo, "owner/newer");
    assert_eq!(groups[1].repo, "owner/older");
}

#[test]
fn test_with_max_age_custom() {
    let store = EventStore::with_max_age(Duration::from_secs(60));
    assert!(store.is_empty());
}
