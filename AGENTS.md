# gh-monitor2 — Agent Instructions

## Build & Run
- `just build` — debug build
- `just run` — run the app
- `just release` — release build

## Test
- `just test` — run all tests (limited to 2 threads)
- `just test-verbose` — tests with output

## Lint & Format
- `just lint` — clippy with warnings as errors
- `just fmt` — auto-format
- `just fmt-check` — check formatting
- `just ci` — full CI (fmt + lint + test)

## Architecture
- Rust + egui/eframe for transparent overlay
- SQLite for persistence
- tokio for async (GitHub API polling)
- See PLAN.md for full architecture
