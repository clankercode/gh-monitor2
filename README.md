# gh-monitor2

**A transparent, always-on-top desktop overlay that turns your GitHub repos and orgs into a living activity timeline.**

Pure native Rust -- no Electron, no Tauri, no browser wrappers. GPU-accelerated via egui/wgpu, with smooth animations that make your repos feel alive.

---

[![CI](https://github.com/xertrov/gh-monitor2/actions/workflows/ci.yml/badge.svg)](https://github.com/xertrov/gh-monitor2/actions/workflows/ci.yml)
[![Tests](https://img.shields.io/badge/tests-passing-brightgreen)](https://github.com/xertrov/gh-monitor2)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

## Screenshot

```
+-----------------------------------------+
|  gh-monitor2                       [++] |
|  ---------------------------------------|
|                                         |
|  rust-lang/rust                         |
|    3 new PRs, 1 merged       1-3h ago  |
|                                         |
|  tokio-rs/tokio                         |
|    2 new issues               5-10m ago |
|                                         |
|  NEW REPO: org/project-name             |
|                          just now        |
|                                         |
|  facebook/react                         |
|    1 new release              2-4h ago  |
|                                         |
+-----------------------------------------+
```

## Features

- **Transparent overlay** -- frameless, always-on-top window that's see-through when idle, opaque on hover
- **Live activity timeline** -- grouped events from your watched repos and orgs with humanized time ranges
- **Smooth animations** -- new events slide in dramatically, updates pulse subtly, removals fade gracefully
- **Click+drag to reposition** -- move the overlay anywhere on your desktop
- **Click-through** -- transparent areas let clicks pass through to windows below
- **System tray** -- minimize to tray, quick access menu
- **Event grouping** -- related events from the same repo are collapsed into clean summaries
- **GitHub links** -- click any event to open it directly in your browser
- **Cross-platform** -- Linux (X11/Wayland), macOS, Windows
- **Single binary** -- no runtime dependencies, no installer needed

## Installation

### Prerequisites

- [Rust](https://www.rustlang.org/tools/install) (edition 2024, 1.85+)
- System dependencies for Linux:

```bash
# Ubuntu / Debian
sudo apt install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev

# Fedora
sudo dnf install gtk3-devel libxcb-devel openssl-devel

# Arch
sudo pacman -S gtk3 libxcb openssl
```

### Build from source

```bash
git clone https://github.com/xertrov/gh-monitor2.git
cd gh-monitor2

# Release build (recommended)
cargo build --release

# Or use just
just build    # debug build
just run      # build and run
```

The release binary will be at `target/release/gh-monitor2`.

## Usage

### First run

1. Set your GitHub Personal Access Token:
   ```bash
   export GITHUB_TOKEN="ghp_your_token_here"
   ```
   Or enter it in the settings panel (gear icon).

2. Launch the overlay:
   ```bash
   ./gh-monitor2
   ```

3. Click the gear icon to open settings and add the repos and orgs you want to monitor.

### Controls

| Action            | Effect                          |
|-------------------|---------------------------------|
| Click + drag      | Move the overlay                |
| Click an event    | Open it on GitHub in browser    |
| Gear icon         | Toggle settings panel           |
| Escape            | Minimize to system tray         |
| Ctrl+Q            | Quit                            |

### Token scopes

Your GitHub PAT needs these scopes:

- `repo` -- read repository events
- `read:org` -- read organization activity

## Configuration

Config file location: `~/.config/gh-monitor2/config.toml`

```toml
[github]
token = ""                    # Or use GITHUB_TOKEN env var
poll_interval_secs = 60       # How often to check for new events

[ui]
opacity_idle = 0.3            # Overlay opacity when not hovered
opacity_active = 1.0          # Overlay opacity on hover
theme = "hud_dark"            # Color theme

[monitor]
repos = [
    "rust-lang/rust",
    "tokio-rs/tokio",
]
orgs = [
    "example-org",
]

[display]
max_events = 50               # Max events shown in timeline
group_window_mins = 60        # Time window for grouping events
```

## Development

```bash
just test          # run all tests (2 threads)
just test-verbose  # tests with stdout output
just lint          # clippy with warnings as errors
just fmt           # auto-format code
just fmt-check     # check formatting
just ci            # full CI pipeline (fmt + lint + test)
```

### Watch mode

```bash
just watch         # auto-rebuild on file changes
```

## Architecture

```
 UI Layer (egui/eframe transparent overlay)
   |-- Timeline View    |-- Settings Panel    |-- System Tray
                     |
 Application Core
   |-- Event Processor |-- State Manager     |-- Animation Engine
                     |
 Data Layer
   |-- GitHub Client   |-- Config Store      |-- SQLite Cache
```

- **UI Layer** -- egui/eframe handles the transparent, frameless, always-on-top window with immediate-mode rendering
- **Application Core** -- event processing, state management, and a tween-based animation engine (ease-out-cubic, ease-in-out-quad, elastic easing)
- **Data Layer** -- async GitHub API polling via reqwest/tokio, TOML config via serde, SQLite persistence via rusqlite

### Event types

`NewPR` | `MergedPR` | `NewIssue` | `ClosedIssue` | `NewRepo` | `NewRelease` | `Push` | `StarThreshold`

Events from the same repo within a configurable time window are grouped. `NewRepo` events are always standalone.

## License

[MIT](LICENSE)
