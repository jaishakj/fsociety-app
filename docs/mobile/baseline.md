# Mobile validation baseline

Date: 2026-12-01

## Checkout and environment

- Repository: `C:\Users\M700\fsociety-app-native-rust-source`
- Branch: `codex/quality-overnight`, based on `6597a10` (`Fix product image aspect ratios`)
- Host: Windows PowerShell
- Rust: stable 1.100.1 GNU toolchain installed under a task-local Rust home; portable MinGW linker used for host tests
- Makepad: exact pinned revision `506ec05105b9adb08d1d21f9879df181b5244ea7`

Windows Cargo could not fetch the Makepad Git dependency through the host's Git/TLS transport. To validate code without changing the repository's dependency revision, an isolated copy used the source archive at that exact revision as a local path and a local crates mirror. The copy contains the same workspace Rust sources, fixtures, and manifests apart from the Makepad transport path. Android targets were not built.

## Checks

| Check | Result |
| --- | --- |
| `cargo fmt --all` and `cargo fmt --all -- --check` | **verified (`cargo fmt --all -- --check`)** on the repository checkout |
| `cargo check --workspace` | **verified (isolated source copy)** |
| `cargo test --workspace` | **verified (isolated source copy)** — 26 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | **verified (isolated source copy)** — passed; Cargo still prints unused-dependency manifest warnings for `fsociety-fx`, `fsociety-store`, and `fsociety-theme`, plus an upstream Makepad homepage warning |
| `python apps/mobile/scripts/check-assets.py` | **verified (`check-assets.py`)** — 3 resources, 137 unique live UI IDs |
| `git diff --check` | **verified (`git diff --check`)** |
| Live Rust API client and worker probes | **verified (read-only live probes)** — the client decoded list and detail responses; the data worker delivered two products; endpoint reported 45 total |
| GitHub Actions run | **unverified** — changes are local and have not been pushed |
| Android debug/release APK, install, physical-device behavior | **unverified (needs device)** |

The test suite covers live JSON fixtures captured for product list, categories, topics, concepts list/detail, and related concepts. Auth/profile responses use schema-shaped decode samples; no account was created and no authenticated production request was made.

The checker originally missed four nested thumbnail IDs. It now sees nested Makepad assignments, and the current source check passes. A previous screenshot's “API worker unavailable” message did not reproduce in the Windows live worker probe; Android behavior remains **unverified (needs device)**.

## Runtime measurements

No Android APK, screenshot, frame-time percentile, idle redraw rate, image-cache byte count, or physical-device test was produced. These measurements are **unverified (needs device)**.
