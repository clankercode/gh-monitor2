//! GitHub REST API client.

use std::collections::HashMap;

use anyhow::{Result, anyhow};
use chrono::{DateTime, Utc};
use reqwest::header::{ETAG, IF_NONE_MATCH};
use serde::Deserialize;

use crate::github::events::{GhEvent, GhEventType};

const GITHUB_API_BASE: &str = "https://api.github.com";

#[derive(Debug, Deserialize)]
pub struct RawGithubEvent {
    pub r#type: String,
    pub actor: RawActor,
    pub repo: RawRepo,
    pub payload: serde_json::Value,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct RawActor {
    pub login: String,
}

#[derive(Debug, Deserialize)]
pub struct RawRepo {
    pub name: String,
}

#[derive(Debug, Deserialize)]
struct RawRepoItem {
    full_name: String,
}

/// Thin wrapper around [`reqwest::Client`] authenticated with an optional PAT.
pub struct GitHubApiClient {
    client: reqwest::Client,
    token: Option<String>,
    etags: std::sync::Mutex<HashMap<String, String>>,
}

impl GitHubApiClient {
    /// Build a new client with the given optional personal access token.
    pub fn new(token: Option<String>) -> Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("gh-monitor2/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            client,
            token,
            etags: std::sync::Mutex::new(HashMap::new()),
        })
    }

    fn with_token_header(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.token {
            Some(t) => builder.header("Authorization", format!("Bearer {t}")),
            None => builder,
        }
    }

    fn etag_key(kind: &str, identifier: &str) -> String {
        format!("{kind}:{identifier}")
    }

    /// Fetch recent events for `owner/repo`.
    pub async fn fetch_repo_events(&self, owner: &str, repo: &str) -> Result<Vec<GhEvent>> {
        let path = format!("{GITHUB_API_BASE}/repos/{owner}/{repo}/events");
        let key = Self::etag_key("repo", &format!("{owner}/{repo}"));
        self.fetch_events(&path, &key).await
    }

    /// Fetch recent events for an organization.
    pub async fn fetch_org_events(&self, org: &str) -> Result<Vec<GhEvent>> {
        let path = format!("{GITHUB_API_BASE}/orgs/{org}/events");
        let key = Self::etag_key("org", org);
        self.fetch_events(&path, &key).await
    }

    /// Fetch repos for an organization, returning `owner/repo` strings.
    pub async fn fetch_org_repos(&self, org: &str) -> Result<Vec<String>> {
        let url = format!("{GITHUB_API_BASE}/orgs/{org}/repos?per_page=100");
        let mut builder = self.client.get(&url);
        builder = self.with_token_header(builder);

        let resp = builder.send().await?;

        if resp.status() == reqwest::StatusCode::FORBIDDEN {
            let remaining = resp
                .headers()
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            if remaining == Some(0) {
                return Err(anyhow!("GitHub API rate limit exceeded"));
            }
        }

        let status = resp.status();
        if !status.is_success() {
            return Err(anyhow!("GitHub API error fetching org repos: {status}"));
        }

        let repos: Vec<RawRepoItem> = resp.json().await?;
        Ok(repos.into_iter().map(|r| r.full_name).collect())
    }

    async fn fetch_events(&self, url: &str, etag_key: &str) -> Result<Vec<GhEvent>> {
        let mut builder = self.client.get(url);
        builder = self.with_token_header(builder);

        if let Some(etag) = self
            .etags
            .lock()
            .ok()
            .and_then(|m| m.get(etag_key).cloned())
        {
            builder = builder.header(IF_NONE_MATCH, etag);
        }

        let resp = builder.send().await?;

        if resp.status() == reqwest::StatusCode::NOT_MODIFIED {
            return Ok(Vec::new());
        }

        if resp.status() == reqwest::StatusCode::FORBIDDEN {
            let remaining = resp
                .headers()
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            if remaining == Some(0) {
                return Err(anyhow!("GitHub API rate limit exceeded"));
            }
        }

        let status = resp.status();
        if !status.is_success() {
            return Err(anyhow!("GitHub API error: {status}"));
        }

        if let Some(etag_val) = resp.headers().get(ETAG).cloned()
            && let Ok(etag_str) = etag_val.to_str()
            && let Ok(mut map) = self.etags.lock()
        {
            map.insert(etag_key.to_string(), etag_str.to_string());
        }

        let raw: Vec<RawGithubEvent> = resp.json().await?;
        let events = raw.iter().filter_map(Self::parse_github_event).collect();
        Ok(events)
    }

    pub fn parse_github_event(raw: &RawGithubEvent) -> Option<GhEvent> {
        let event_type = match raw.r#type.as_str() {
            "PullRequestEvent" => {
                let action = raw.payload.get("action")?.as_str()?;
                match action {
                    "opened" => Some(GhEventType::NewPR),
                    "closed" => {
                        let merged = raw
                            .payload
                            .get("pull_request")
                            .and_then(|pr| pr.get("merged"))
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        if merged {
                            Some(GhEventType::MergedPR)
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            }
            "IssuesEvent" => {
                let action = raw.payload.get("action")?.as_str()?;
                match action {
                    "opened" => Some(GhEventType::NewIssue),
                    "closed" => Some(GhEventType::ClosedIssue),
                    _ => None,
                }
            }
            "CreateEvent" => {
                let ref_type = raw.payload.get("ref_type")?.as_str()?;
                if ref_type == "repository" {
                    Some(GhEventType::NewRepo)
                } else {
                    None
                }
            }
            "ReleaseEvent" => {
                let action = raw.payload.get("action")?.as_str()?;
                if action == "published" {
                    Some(GhEventType::NewRelease)
                } else {
                    None
                }
            }
            "PushEvent" => Some(GhEventType::Push),
            "WatchEvent" => {
                let action = raw.payload.get("action")?.as_str()?;
                if action == "started" {
                    Some(GhEventType::StarThreshold)
                } else {
                    None
                }
            }
            _ => None,
        }?;

        let timestamp = raw
            .created_at
            .parse::<DateTime<Utc>>()
            .unwrap_or_else(|_| Utc::now());

        let url = Self::build_event_url(&raw.r#type, &raw.repo.name, &raw.payload);

        Some(GhEvent {
            event_type,
            repo: raw.repo.name.clone(),
            timestamp,
            actor: raw.actor.login.clone(),
            url,
        })
    }

    fn build_event_url(
        event_type: &str,
        repo_name: &str,
        payload: &serde_json::Value,
    ) -> Option<String> {
        let number = payload.get("number").and_then(|v| v.as_u64()).or_else(|| {
            payload
                .get("pull_request")
                .and_then(|pr| pr.get("number"))
                .and_then(|v| v.as_u64())
        });

        match event_type {
            "PullRequestEvent" => {
                number.map(|n| format!("https://github.com/{repo_name}/pull/{n}"))
            }
            "IssuesEvent" => number.map(|n| format!("https://github.com/{repo_name}/issues/{n}")),
            "ReleaseEvent" => payload
                .get("release")
                .and_then(|r| r.get("html_url"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            "PushEvent" => {
                let sha = payload.get("head").and_then(|v| v.as_str()).unwrap_or("");
                if !sha.is_empty() {
                    Some(format!("https://github.com/{repo_name}/commit/{sha}"))
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}
