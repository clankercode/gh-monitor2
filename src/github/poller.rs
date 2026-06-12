//! Background polling task.

use std::time::Duration;

use tokio::sync::{mpsc, watch};

use crate::github::client::GitHubApiClient;
use crate::github::events::GhEvent;

/// Drives periodic GitHub API polling on a tokio task.
pub struct Poller {
    interval: Duration,
}

impl Poller {
    /// Create a poller with the given interval (in seconds).
    pub fn new(interval_secs: u64) -> Self {
        Self {
            interval: Duration::from_secs(interval_secs),
        }
    }

    /// Spawn the polling loop, returning a receiver for events and a join handle.
    pub fn spawn(
        &self,
        client: GitHubApiClient,
        repos: Vec<String>,
        orgs: Vec<String>,
    ) -> (mpsc::Receiver<Vec<GhEvent>>, tokio::task::JoinHandle<()>) {
        let (tx, rx) = mpsc::channel(256);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let interval = self.interval;

        let handle = tokio::spawn(async move {
            run_poll_loop(client, repos, orgs, tx, shutdown_rx, interval).await;
            drop(shutdown_tx);
        });

        (rx, handle)
    }
}

async fn run_poll_loop(
    client: GitHubApiClient,
    repos: Vec<String>,
    orgs: Vec<String>,
    tx: mpsc::Sender<Vec<GhEvent>>,
    mut shutdown_rx: watch::Receiver<bool>,
    interval: Duration,
) {
    loop {
        if tx.is_closed() {
            break;
        }

        if *shutdown_rx.borrow() {
            break;
        }

        for repo_full in &repos {
            let parts: Vec<&str> = repo_full.splitn(2, '/').collect();
            if parts.len() != 2 {
                log::warn!("Invalid repo format: {repo_full}, expected owner/repo");
                continue;
            }
            match client.fetch_repo_events(parts[0], parts[1]).await {
                Ok(events) if !events.is_empty() => {
                    if tx.send(events).await.is_err() {
                        return;
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    log::warn!("Error fetching repo events for {repo_full}: {e:#}");
                }
            }
        }

        for org in &orgs {
            match client.fetch_org_repos(org).await {
                Ok(org_repos) => {
                    for repo_full in &org_repos {
                        let parts: Vec<&str> = repo_full.splitn(2, '/').collect();
                        if parts.len() != 2 {
                            continue;
                        }
                        match client.fetch_repo_events(parts[0], parts[1]).await {
                            Ok(events) if !events.is_empty() => {
                                if tx.send(events).await.is_err() {
                                    return;
                                }
                            }
                            Ok(_) => {}
                            Err(e) => {
                                log::warn!(
                                    "Error fetching repo events for {repo_full} (org {org}): {e:#}"
                                );
                            }
                        }
                    }
                }
                Err(e) => {
                    log::warn!("Error fetching org repos for {org}: {e:#}");
                }
            }

            match client.fetch_org_events(org).await {
                Ok(events) if !events.is_empty() => {
                    if tx.send(events).await.is_err() {
                        return;
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    log::warn!("Error fetching org events for {org}: {e:#}");
                }
            }
        }

        tokio::select! {
            _ = tokio::time::sleep(interval) => {}
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
        }
    }
}
