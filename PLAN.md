# gh-monitor2 — Project Plan

## Vision

A small, light, native desktop overlay that monitors GitHub repos/orgs and displays a living timeline of activity. Transparent when idle, opaque on hover, with smooth animations that make your repos feel alive.

**No Electron. No Tauri. No web browser wrappers.** Pure native, GPU-accelerated Rust.

## Language & Framework

- **Language:** Rust
- **GUI:** egui/eframe (immediate-mode, GPU-accelerated via wgpu)
- **Window:** Transparent, frameless, always-on-top via eframe/winit
- **Click-through:** Platform-specific via `egui_overlay` or custom winit config
- **Persistence:** SQLite via rusqlite
- **Config:** TOML (serde)
- **HTTP:** reqwest + tokio
- **System tray:** `tray-icon` crate

## Architecture

```
┌──────────────────────────────────────────────┐
│                   UI Layer                     │
│        (egui/eframe transparent overlay)       │
│  ┌──────────┐  ┌──────────┐  ┌────────────┐  │
│  │ Timeline │  │ Settings │  │ System Tray│  │
│  │ View     │  │ Panel    │  │            │  │
│  └──────────┘  └──────────┘  └────────────┘  │
└──────────────────┬───────────────────────────-┘
                   │
┌──────────────────┴───────────────────────────-┐
│              Application Core                  │
│  ┌──────────┐  ┌──────────┐  ┌────────────┐  │
│  │ Event    │  │ State    │  │ Animation  │  │
│  │ Processor│  │ Manager  │  │ Engine     │  │
│  └──────────┘  └──────────┘  └────────────┘  │
└──────────────────┬───────────────────────────-┘
                   │
┌──────────────────┴───────────────────────────-┐
│               Data Layer                       │
│  ┌──────────┐  ┌──────────┐  ┌────────────┐  │
│  │ GitHub   │  │ Config   │  │ SQLite     │  │
│  │ Client   │  │ Store    │  │ Cache      │  │
│  └──────────┘  └──────────┘  └────────────┘  │
└──────────────────────────────────────────────-┘
```

## Event Model

### Event Types
```
NewPR, MergedPR, NewIssue, ClosedIssue,
NewRepo (standalone — never grouped),
NewRelease, Push, StarThreshold
```

### Grouping Rules
- Events from the same repo within a time window are grouped
- Each group shows `(EventType, count)` pairs per repo
- Groups have humanized time ranges: "just now", "1-3 hrs ago", "yesterday"
- `NewRepo` events NEVER group — they always appear standalone
- Groups that exceed threshold split into sub-groups by time

### Timeline Layout
```
┌─────────────────────────────────────┐
│  gh-monitor2                        │
│  ─────────────────────────────────  │
│  🔵 rust-lang/rust                  │
│    3 new PRs, 1 merged   1-3h ago   │
│  🟢 tokio-rs/tokio                  │
│    2 new issues          5-10m ago   │
│  ⭐ NEW REPO: org/project-name      │
│                         just now     │
│  🟣 facebook/react                  │
│    1 new release         2-4h ago    │
└─────────────────────────────────────┘
```

## Animation System

### Tween Engine
- Properties: opacity, y-offset (for slide-in), scale
- Easing: ease-out-cubic (default), ease-in-out-quad, elastic
- Duration: 300-500ms for most animations

### Animation Types
1. **New Element** (most dramatic)
   - Slide in from right + fade in from 0% → 100%
   - Hold at 100% for 500ms
   - Fade to normal opacity (60-80%)

2. **Updated Element** (subtle)
   - Brief opacity pulse: current → 100% → current over 400ms
   - Subtle left-border highlight flash

3. **Removed Element** (fade out)
   - Fade out over 300ms
   - Slide left as it collapses

## File Structure

```
gh-monitor2/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── app.rs              # Main App struct (eframe::App)
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── overlay.rs      # Transparent overlay window setup
│   │   ├── timeline.rs     # Timeline view widget
│   │   ├── event_group.rs  # Single grouped event widget
│   │   ├── settings.rs     # Settings panel
│   │   └── theme.rs        # Custom HUD dark theme
│   ├── github/
│   │   ├── mod.rs
│   │   ├── client.rs       # REST API client
│   │   ├── events.rs       # Event types + parsing
│   │   └── poller.rs       # Background polling task
│   ├── state/
│   │   ├── mod.rs
│   │   ├── store.rs        # In-memory event store
│   │   └── db.rs           # SQLite persistence
│   ├── config/
│   │   ├── mod.rs
│   │   └── settings.rs     # TOML config
│   ├── animation/
│   │   ├── mod.rs
│   │   └── tween.rs        # Tweening engine
│   └── platform/
│       ├── mod.rs          # Platform abstraction
│       ├── linux.rs
│       ├── macos.rs
│       └── windows.rs
├── tests/
│   ├── test_events.rs
│   ├── test_grouping.rs
│   ├── test_humanize.rs
│   └── test_animation.rs
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── assets/
│   ├── fonts/
│   └── icons/
└── justfile
```

## GitHub API Strategy

### Authentication
- Personal Access Token (PAT) stored in config or env var
- Fine-grained PAT with `read:org`, `repo` scopes

### Polling
- Default interval: 60 seconds (configurable)
- Use conditional requests (ETag/If-Modified-Since) for efficiency
- Use Events API for repo events
- Use org API to discover new repos
- Graceful rate-limit handling (back off, show indicator)

### Event Sources
- `/repos/{owner}/{repo}/events` — repo-level events
- `/orgs/{org}/events` — org-level events
- `/users/{username}/events` — user events
- `/orgs/{org}/repos` — discover repos in org

## GitHub CI/CD

### CI Workflow (`ci.yml`)
- Trigger: push to main, PRs
- Jobs: lint (clippy + rustfmt), test, build on all platforms
- Matrix: ubuntu-latest, macos-latest, windows-latest

### Release Workflow (`release.yml`)
- Trigger: push tag `v*`
- Build release binaries for all platforms
- Create GitHub Release with artifacts
- Linux: binary + AppImage
- macOS: .app bundle (unsigned for now)
- Windows: .exe

## Testing Strategy

- **Unit tests:** Event parsing, grouping logic, time humanization, animation math
- **Integration tests:** GitHub API client with mock responses, state management
- **Property tests:** Fuzz event combinations for grouping edge cases
- **UI tests:** Snapshot-style tests for egui rendering
- Target: >80% code coverage on core logic

## Implementation Phases

### Phase 1: Foundation
- Cargo project + dependencies
- Core types (events, config, error)
- Justfile for dev workflow
- CI pipeline
- Basic eframe window

### Phase 2: GitHub Integration
- REST API client (reqwest + serde)
- Event type definitions + parsing
- Background poller (tokio task)
- Rate limit handling
- Auth (PAT)

### Phase 3: State & Grouping
- Event store (in-memory)
- Grouping algorithm (repo + time window)
- Time humanization ("1-3 hrs ago")
- SQLite persistence

### Phase 4: UI Foundation
- Transparent window config (eframe)
- Custom HUD theme
- Timeline layout
- Event group rendering
- Drag-to-move
- Click-through toggle on hover
- Click to open links

### Phase 5: Animations
- Tween engine
- New element animation
- Update animation (pulse)
- Removal animation (fade out)
- Smooth layout transitions

### Phase 6: Settings & Tray
- Settings panel UI
- Config persistence (TOML)
- System tray icon + menu
- Add/remove repos and orgs
- Polling interval config

### Phase 7: Polish & Ship
- Custom fonts (JetBrains Mono or similar)
- Event type icons
- Keyboard shortcuts
- Window position persistence
- Release CI
- Documentation

---

## SUMMARY

- **What:** Transparent desktop overlay showing compressed GitHub activity timeline
- **Stack:** Rust + egui/eframe, SQLite, reqwest, tokio
- **Key features:** Click+drag, click-through transparency, smooth animations, event grouping by repo, humanized time ranges, standalone NewRepo events, system tray
- **Platforms:** Linux (X11 + Wayland fallback), macOS, Windows
- **Distribution:** Single binary per platform, automated GitHub releases on tag push
- **CI:** Lint + test + build on all platforms, automated release artifacts
- **No existing app does this** — transparent overlay + GitHub monitoring is novel
- **Animation philosophy:** new elements are dramatic (slide+fade), updates are subtle (pulse), removals are graceful (fade out)
- **7 implementation phases** from foundation through polish
- **Testing:** unit + integration + property-based, targeting >80% core coverage
