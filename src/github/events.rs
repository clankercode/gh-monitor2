//! GitHub event types and parsing.
//!
//! [`GhEventType`] enumerates the derived event categories surfaced in the
//! timeline; [`GhEvent`] is a single normalized event.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Derived GitHub event categories used by the timeline grouping logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GhEventType {
    /// A new pull request was opened.
    NewPR,
    /// A pull request was merged.
    MergedPR,
    /// A new issue was opened.
    NewIssue,
    /// An issue was closed.
    ClosedIssue,
    /// A newly-discovered repository. These NEVER group — always standalone.
    NewRepo,
    /// A new release was published.
    NewRelease,
    /// A branch push (commit batch).
    Push,
    /// A star-count threshold was crossed.
    StarThreshold,
}

impl GhEventType {
    pub fn icon(&self) -> &'static str {
        match self {
            GhEventType::NewPR => "🔀",
            GhEventType::MergedPR => "✅",
            GhEventType::NewIssue => "🟡",
            GhEventType::ClosedIssue => "🔴",
            GhEventType::NewRepo => "⭐",
            GhEventType::NewRelease => "🏷",
            GhEventType::Push => "📦",
            GhEventType::StarThreshold => "🌟",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            GhEventType::NewPR => "New PR",
            GhEventType::MergedPR => "Merged PR",
            GhEventType::NewIssue => "New Issue",
            GhEventType::ClosedIssue => "Closed Issue",
            GhEventType::NewRepo => "New Repo",
            GhEventType::NewRelease => "New Release",
            GhEventType::Push => "Push",
            GhEventType::StarThreshold => "Star",
        }
    }

    pub fn label_plural(&self) -> &'static str {
        match self {
            GhEventType::NewPR => "New PRs",
            GhEventType::MergedPR => "Merged PRs",
            GhEventType::NewIssue => "New Issues",
            GhEventType::ClosedIssue => "Closed Issues",
            GhEventType::NewRepo => "New Repos",
            GhEventType::NewRelease => "New Releases",
            GhEventType::Push => "Pushes",
            GhEventType::StarThreshold => "Stars",
        }
    }
}

/// A single normalized GitHub event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhEvent {
    /// Derived category.
    pub event_type: GhEventType,
    /// `owner/repo` identifier.
    pub repo: String,
    /// When the event occurred.
    pub timestamp: DateTime<Utc>,
    /// Actor (user) that triggered the event.
    pub actor: String,
    /// Optional deep link (PR/issue/release URL).
    pub url: Option<String>,
}
