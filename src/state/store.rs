use std::collections::{HashMap, HashSet};
use std::time::Duration;

use chrono::Utc;

use crate::github::events::{GhEvent, GhEventType};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EventGroupKey {
    pub event_type: GhEventType,
    pub repo: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GroupAnimationState {
    Idle,
    NewEntry { progress: f32 },
    Updated { progress: f32 },
    Removing { progress: f32 },
}

#[derive(Debug, Clone)]
pub struct EventGroup {
    pub repo: String,
    pub events: Vec<GhEvent>,
    pub time_range: String,
    pub counts: HashMap<GhEventType, u64>,
    pub is_standalone: bool,
    pub animation_state: GroupAnimationState,
}

impl EventGroup {
    pub fn animation_id(&self) -> String {
        if self.is_standalone {
            if let Some(first) = self.events.first() {
                format!("{}:s:{}", self.repo, first.timestamp.timestamp())
            } else {
                format!("{}:s:empty", self.repo)
            }
        } else {
            format!("{}:g", self.repo)
        }
    }
}

fn dedup_key(e: &GhEvent) -> String {
    format!(
        "{}:{}:{}:{}",
        e.event_type as u8,
        e.repo,
        e.timestamp.timestamp(),
        e.actor
    )
}

pub struct EventStore {
    events: Vec<GhEvent>,
    max_age: Duration,
    seen_keys: HashSet<String>,
}

impl EventStore {
    pub fn new() -> Self {
        Self::with_max_age(Duration::from_secs(24 * 60 * 60))
    }

    pub fn with_max_age(max_age: Duration) -> Self {
        Self {
            events: Vec::new(),
            max_age,
            seen_keys: HashSet::new(),
        }
    }

    pub fn add(&mut self, event: GhEvent) {
        let key = dedup_key(&event);
        if self.seen_keys.contains(&key) {
            return;
        }
        self.seen_keys.insert(key);
        self.events.push(event);
    }

    pub fn add_batch(&mut self, events: Vec<GhEvent>) {
        let filtered: Vec<GhEvent> = events
            .into_iter()
            .filter(|e| {
                let key = dedup_key(e);
                if self.seen_keys.contains(&key) {
                    false
                } else {
                    self.seen_keys.insert(key);
                    true
                }
            })
            .collect();
        self.events.extend(filtered);
    }

    pub fn group_events(&self) -> Vec<EventGroup> {
        self.build_groups(false)
    }

    pub fn group_events_with_counts(&self) -> Vec<EventGroup> {
        self.build_groups(true)
    }

    pub fn group_events_with_animation(
        &mut self,
        previous_groups: &[EventGroup],
    ) -> Vec<EventGroup> {
        let new_groups = self.build_groups(true);

        let mut prev_map: HashMap<String, &EventGroup> = HashMap::new();
        for g in previous_groups {
            prev_map.insert(g.animation_id(), g);
        }

        let mut seen_keys: HashSet<String> = HashSet::new();
        let mut result = Vec::new();

        for mut group in new_groups {
            let key = group.animation_id();
            seen_keys.insert(key.clone());

            if let Some(prev) = prev_map.get(&key) {
                let count_changed = group.events.len() != prev.events.len();
                let latest_changed = group.events.first().map(|e| e.timestamp)
                    != prev.events.first().map(|e| e.timestamp);
                if count_changed || latest_changed {
                    group.animation_state = GroupAnimationState::Updated { progress: 0.0 };
                } else {
                    group.animation_state = GroupAnimationState::Idle;
                }
            } else {
                group.animation_state = GroupAnimationState::NewEntry { progress: 0.0 };
            }
            result.push(group);
        }

        for prev_group in previous_groups {
            let key = prev_group.animation_id();
            if !seen_keys.contains(&key) {
                let mut removed = prev_group.clone();
                removed.animation_state = GroupAnimationState::Removing { progress: 0.0 };
                result.push(removed);
            }
        }

        result
    }

    fn build_groups(&self, with_counts: bool) -> Vec<EventGroup> {
        let now = Utc::now();
        let max_age_secs = self.max_age.as_secs() as i64;
        let cutoff = now - chrono::Duration::seconds(max_age_secs);

        let mut valid: Vec<&GhEvent> = self
            .events
            .iter()
            .filter(|e| e.timestamp >= cutoff)
            .collect();
        valid.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        let mut repo_map: HashMap<&str, Vec<GhEvent>> = HashMap::new();
        for ev in &valid {
            repo_map.entry(&ev.repo).or_default().push((*ev).clone());
        }

        let mut standalone_groups: Vec<EventGroup> = Vec::new();
        let mut grouped: Vec<EventGroup> = Vec::new();

        for (repo, mut events) in repo_map {
            events.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

            let (standalone_evts, grouped_evts): (Vec<_>, Vec<_>) = events
                .into_iter()
                .partition(|e| e.event_type == GhEventType::NewRepo);

            for ev in standalone_evts {
                let mut counts = HashMap::new();
                if with_counts {
                    counts.insert(GhEventType::NewRepo, 1);
                }
                standalone_groups.push(EventGroup {
                    repo: repo.to_string(),
                    events: vec![ev.clone()],
                    time_range: humanize_time_range(&[ev]),
                    counts,
                    is_standalone: true,
                    animation_state: GroupAnimationState::NewEntry { progress: 0.0 },
                });
            }

            if !grouped_evts.is_empty() {
                let mut counts = HashMap::new();
                if with_counts {
                    for ev in &grouped_evts {
                        *counts.entry(ev.event_type).or_insert(0u64) += 1;
                    }
                }
                let time_range = humanize_time_range(&grouped_evts);
                grouped.push(EventGroup {
                    repo: repo.to_string(),
                    events: grouped_evts,
                    time_range,
                    counts,
                    is_standalone: false,
                    animation_state: GroupAnimationState::NewEntry { progress: 0.0 },
                });
            }
        }

        standalone_groups.append(&mut grouped);
        standalone_groups.sort_by(|a, b| b.events[0].timestamp.cmp(&a.events[0].timestamp));
        standalone_groups
    }

    pub fn prune_old_events(&mut self) {
        let now = Utc::now();
        let max_age_secs = self.max_age.as_secs() as i64;
        let cutoff = now - chrono::Duration::seconds(max_age_secs);
        let pruned_keys: HashSet<String> = self
            .events
            .iter()
            .filter(|e| e.timestamp < cutoff)
            .map(dedup_key)
            .collect();
        self.seen_keys = self
            .seen_keys
            .iter()
            .filter(|k| !pruned_keys.contains(*k))
            .cloned()
            .collect();
        self.events.retain(|e| e.timestamp >= cutoff);
    }

    pub fn clear(&mut self) {
        self.events.clear();
        self.seen_keys.clear();
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

impl Default for EventStore {
    fn default() -> Self {
        Self::new()
    }
}

fn humanize_time_range(events: &[GhEvent]) -> String {
    if events.is_empty() {
        return String::new();
    }
    let now = Utc::now();
    let ages: Vec<i64> = events
        .iter()
        .map(|e| (now - e.timestamp).num_seconds().max(0))
        .collect();
    let min_s = *ages.iter().min().unwrap();
    let max_s = *ages.iter().max().unwrap();

    if max_s < 60 {
        "just now".to_string()
    } else if max_s < 3600 {
        let min_m = (min_s / 60).max(1) as u64;
        let max_m = (max_s / 60).max(1) as u64;
        if min_m == max_m {
            format!("{}m ago", min_m)
        } else {
            format!("{}-{}m ago", min_m, max_m)
        }
    } else if max_s < 86400 {
        let min_h = (min_s / 3600) as u64;
        let max_h = (max_s / 3600) as u64;
        if min_h == max_h {
            format!("{}h ago", min_h)
        } else {
            format!("{}-{}h ago", min_h, max_h)
        }
    } else {
        let min_d = (min_s / 86400) as u64;
        let max_d = (max_s / 86400) as u64;
        if min_d == max_d {
            format!("{}d ago", min_d)
        } else {
            format!("{}-{}d ago", min_d, max_d)
        }
    }
}
