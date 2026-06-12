use chrono::{Duration as ChronoDuration, Utc};

use gh_monitor2::github::events::{GhEvent, GhEventType};
use gh_monitor2::state::db::Database;

fn test_db() -> Database {
    let db = Database::open(":memory:").unwrap();
    db.init().unwrap();
    db
}

fn make_event(repo: &str, event_type: GhEventType) -> GhEvent {
    GhEvent {
        event_type,
        repo: repo.to_string(),
        timestamp: Utc::now(),
        actor: "test_user".to_string(),
        url: None,
    }
}

#[test]
fn test_db_init_creates_tables() {
    let db = test_db();
    let result = db.save_config("test_key", "test_value");
    assert!(result.is_ok());
}

#[test]
fn test_db_save_and_load_event() {
    let db = test_db();
    let event = make_event("owner/repo", GhEventType::NewPR);
    db.save_event(&event).unwrap();
    let loaded = db
        .load_recent_events(Utc::now() - ChronoDuration::hours(1))
        .unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].repo, "owner/repo");
    assert_eq!(loaded[0].event_type, GhEventType::NewPR);
}

#[test]
fn test_db_save_events_batch() {
    let db = test_db();
    let events = vec![
        make_event("owner/repo1", GhEventType::NewPR),
        make_event("owner/repo2", GhEventType::NewIssue),
        make_event("owner/repo3", GhEventType::Push),
    ];
    db.save_events(&events).unwrap();
    let loaded = db
        .load_recent_events(Utc::now() - ChronoDuration::hours(1))
        .unwrap();
    assert_eq!(loaded.len(), 3);
}

#[test]
fn test_db_load_recent_events_filters_by_time() {
    let db = test_db();
    let mut old_event = make_event("owner/old", GhEventType::NewPR);
    old_event.timestamp = Utc::now() - ChronoDuration::hours(48);
    let new_event = make_event("owner/new", GhEventType::NewIssue);
    db.save_event(&old_event).unwrap();
    db.save_event(&new_event).unwrap();
    let loaded = db
        .load_recent_events(Utc::now() - ChronoDuration::hours(24))
        .unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].repo, "owner/new");
}

#[test]
fn test_db_has_seen_event_false_initially() {
    let db = test_db();
    assert!(!db.has_seen_event("event_123").unwrap());
}

#[test]
fn test_db_mark_event_seen() {
    let db = test_db();
    db.mark_event_seen("event_123").unwrap();
    assert!(db.has_seen_event("event_123").unwrap());
}

#[test]
fn test_db_has_seen_event_true_after_mark() {
    let db = test_db();
    assert!(!db.has_seen_event("event_456").unwrap());
    db.mark_event_seen("event_456").unwrap();
    assert!(db.has_seen_event("event_456").unwrap());
    db.mark_event_seen("event_456").unwrap();
    assert!(db.has_seen_event("event_456").unwrap());
}

#[test]
fn test_db_prune_old_events() {
    let db = test_db();
    let mut old_event = make_event("owner/old", GhEventType::NewPR);
    old_event.timestamp = Utc::now() - ChronoDuration::hours(48);
    let new_event = make_event("owner/new", GhEventType::NewIssue);
    db.save_event(&old_event).unwrap();
    db.save_event(&new_event).unwrap();
    let pruned = db
        .prune_old_events(Utc::now() - ChronoDuration::hours(24))
        .unwrap();
    assert_eq!(pruned, 1);
    let remaining = db
        .load_recent_events(Utc::now() - ChronoDuration::hours(72))
        .unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].repo, "owner/new");
}

#[test]
fn test_db_save_and_load_config() {
    let db = test_db();
    assert!(db.load_config("my_key").unwrap().is_none());
    db.save_config("my_key", "my_value").unwrap();
    assert_eq!(
        db.load_config("my_key").unwrap(),
        Some("my_value".to_string())
    );
    db.save_config("my_key", "updated_value").unwrap();
    assert_eq!(
        db.load_config("my_key").unwrap(),
        Some("updated_value".to_string())
    );
}
