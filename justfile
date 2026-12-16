set shell := ["bash", "-euo", "pipefail", "-c"]

# List recipes
default:
    @just --list

# Build the app (release)
build:
    cargo build --release

# Run the app (debug build)
dev:
    cargo run

# Run every test
test:
    cargo test

# Format the code
fmt:
    cargo fmt

# Check formatting and run clippy with warnings as errors
lint:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings

# Everything that must pass before a commit
check: lint test

# Remove build output
clean:
    cargo clean
