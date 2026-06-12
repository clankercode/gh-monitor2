# Build the project
build:
    cargo build

# Build in release mode
release:
    cargo build --release

# Run the app
run:
    cargo run

# Run tests with 2 threads
test:
    cargo test -j2

# Run tests with output
test-verbose:
    cargo test -j2 -- --nocapture

# Lint
lint:
    cargo clippy -- -D warnings

# Format check
fmt-check:
    cargo fmt -- --check

# Format
fmt:
    cargo fmt

# Full CI check (lint + fmt + test)
ci: fmt-check lint test

# Clean build artifacts
clean:
    cargo clean

# Watch for changes and rebuild
watch:
    cargo watch -x build

# Run with release mode
run-release:
    cargo run --release
