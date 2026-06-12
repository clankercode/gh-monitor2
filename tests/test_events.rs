use gh_monitor2::github::client::{GitHubApiClient, RawActor, RawGithubEvent, RawRepo};
use gh_monitor2::github::events::{GhEvent, GhEventType};

fn make_raw_event(event_type: &str, payload: serde_json::Value) -> RawGithubEvent {
    RawGithubEvent {
        r#type: event_type.to_string(),
        actor: RawActor {
            login: "test_user".to_string(),
        },
        repo: RawRepo {
            name: "owner/repo".to_string(),
        },
        payload,
        created_at: "2024-01-01T00:00:00Z".to_string(),
    }
}

#[test]
fn test_event_type_icon_returns_non_empty() {
    assert!(!GhEventType::NewPR.icon().is_empty());
}

#[test]
fn test_event_type_label_matches_variant() {
    assert_eq!(GhEventType::NewPR.label(), "New PR");
    assert_eq!(GhEventType::MergedPR.label(), "Merged PR");
    assert_eq!(GhEventType::NewIssue.label(), "New Issue");
    assert_eq!(GhEventType::ClosedIssue.label(), "Closed Issue");
    assert_eq!(GhEventType::NewRepo.label(), "New Repo");
    assert_eq!(GhEventType::NewRelease.label(), "New Release");
    assert_eq!(GhEventType::Push.label(), "Push");
    assert_eq!(GhEventType::StarThreshold.label(), "Star");
}

#[test]
fn test_all_event_types_have_icons() {
    let variants = [
        GhEventType::NewPR,
        GhEventType::MergedPR,
        GhEventType::NewIssue,
        GhEventType::ClosedIssue,
        GhEventType::NewRepo,
        GhEventType::NewRelease,
        GhEventType::Push,
        GhEventType::StarThreshold,
    ];
    for v in &variants {
        assert!(!v.icon().is_empty(), "{v:?} has empty icon");
    }
}

#[test]
fn test_all_event_types_have_labels() {
    let variants = [
        GhEventType::NewPR,
        GhEventType::MergedPR,
        GhEventType::NewIssue,
        GhEventType::ClosedIssue,
        GhEventType::NewRepo,
        GhEventType::NewRelease,
        GhEventType::Push,
        GhEventType::StarThreshold,
    ];
    for v in &variants {
        assert!(!v.label().is_empty(), "{v:?} has empty label");
    }
}

#[test]
fn test_gh_event_serialization_roundtrip() {
    let event = GhEvent {
        event_type: GhEventType::NewPR,
        repo: "owner/repo".to_string(),
        timestamp: "2024-01-01T00:00:00Z".parse().unwrap(),
        actor: "test_user".to_string(),
        url: Some("https://github.com/owner/repo/pull/1".to_string()),
    };
    let json = serde_json::to_string(&event).unwrap();
    let deserialized: GhEvent = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.event_type, event.event_type);
    assert_eq!(deserialized.repo, event.repo);
    assert_eq!(deserialized.actor, event.actor);
    assert_eq!(deserialized.url, event.url);
}

#[test]
fn test_parse_pull_request_opened() {
    let raw = make_raw_event(
        "PullRequestEvent",
        serde_json::json!({
            "action": "opened",
            "number": 42
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(result.event_type, GhEventType::NewPR);
}

#[test]
fn test_parse_pull_request_merged() {
    let raw = make_raw_event(
        "PullRequestEvent",
        serde_json::json!({
            "action": "closed",
            "number": 42,
            "pull_request": { "merged": true, "number": 42 }
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(result.event_type, GhEventType::MergedPR);
}

#[test]
fn test_parse_issue_opened() {
    let raw = make_raw_event(
        "IssuesEvent",
        serde_json::json!({
            "action": "opened",
            "number": 10
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(result.event_type, GhEventType::NewIssue);
}

#[test]
fn test_parse_issue_closed() {
    let raw = make_raw_event(
        "IssuesEvent",
        serde_json::json!({
            "action": "closed",
            "number": 10
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(result.event_type, GhEventType::ClosedIssue);
}

#[test]
fn test_parse_create_event_repository() {
    let raw = make_raw_event(
        "CreateEvent",
        serde_json::json!({
            "ref_type": "repository"
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(result.event_type, GhEventType::NewRepo);
}

#[test]
fn test_parse_release_published() {
    let raw = make_raw_event(
        "ReleaseEvent",
        serde_json::json!({
            "action": "published",
            "release": { "html_url": "https://github.com/owner/repo/releases/tag/v1.0" }
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(result.event_type, GhEventType::NewRelease);
}

#[test]
fn test_parse_push_event() {
    let raw = make_raw_event(
        "PushEvent",
        serde_json::json!({
            "head": "abc123",
            "ref": "refs/heads/main"
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(result.event_type, GhEventType::Push);
}

#[test]
fn test_parse_watch_event_started() {
    let raw = make_raw_event(
        "WatchEvent",
        serde_json::json!({
            "action": "started"
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(result.event_type, GhEventType::StarThreshold);
}

#[test]
fn test_parse_unknown_event_returns_none() {
    let raw = make_raw_event("ForkEvent", serde_json::json!({}));
    assert!(GitHubApiClient::parse_github_event(&raw).is_none());
}

#[test]
fn test_parse_malformed_payload_returns_none() {
    let raw = make_raw_event("PullRequestEvent", serde_json::json!({}));
    assert!(GitHubApiClient::parse_github_event(&raw).is_none());
}

#[test]
fn test_build_event_url_pull_request() {
    let raw = make_raw_event(
        "PullRequestEvent",
        serde_json::json!({
            "action": "opened",
            "number": 42
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(
        result.url,
        Some("https://github.com/owner/repo/pull/42".to_string())
    );
}

#[test]
fn test_build_event_url_issue() {
    let raw = make_raw_event(
        "IssuesEvent",
        serde_json::json!({
            "action": "opened",
            "number": 10
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(
        result.url,
        Some("https://github.com/owner/repo/issues/10".to_string())
    );
}

#[test]
fn test_build_event_url_release() {
    let raw = make_raw_event(
        "ReleaseEvent",
        serde_json::json!({
            "action": "published",
            "release": { "html_url": "https://github.com/owner/repo/releases/tag/v1.0" }
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(
        result.url,
        Some("https://github.com/owner/repo/releases/tag/v1.0".to_string())
    );
}

#[test]
fn test_build_event_url_push() {
    let raw = make_raw_event(
        "PushEvent",
        serde_json::json!({
            "head": "deadbeef",
            "ref": "refs/heads/main"
        }),
    );
    let result = GitHubApiClient::parse_github_event(&raw).unwrap();
    assert_eq!(
        result.url,
        Some("https://github.com/owner/repo/commit/deadbeef".to_string())
    );
}
