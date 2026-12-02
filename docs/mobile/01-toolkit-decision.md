# Android toolkit decision

**Decision: continue with native Rust and Makepad.** The app must not add a WebView, browser engine, JavaScript runtime, or HTML/CSS renderer. The existing FastAPI service remains the data source, and the mobile client adapts to its documented contract.

## Constraints

- Keep application id `com.fsociety.mobile` and Makepad revision `506ec05105b9adb08d1d21f9879df181b5244ea7` pinned.
- Keep the workspace Rust version floor at 1.88 unless a decision is recorded in `docs/mobile/decisions.md`.
- Treat source inspection, hosted compilation, Android installation, and visual parity as separate evidence.

## Evidence at this revision

- OpenAPI `0.1.0` was fetched from the deployed API on 2026-12-01. Products have no `variants`; the API has no cart or quote routes. See [api-contract.md](api-contract.md).
- A live product-list fixture decoded, and the Rust API client plus app data worker each fetched two products on the Windows host.
- Formatting, assets/UI-ID check, host-native workspace check/tests (26 tests), and strict Clippy passed. Cargo checks used an isolated source copy pointing to the exact pinned Makepad archive because Git/TLS transport could not fetch that dependency directly.
- The current Android workflow has formatting, Clippy, and asset gates. It has not yet run on GitHub for this branch.
- Android APK, device behavior, API behavior on Android, animation parity, and performance are **unverified (needs device)**. See [baseline](baseline.md) and [overnight report](overnight-report.md).

## Acceptance gates

1. `cargo fmt --all`, `cargo check --workspace`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings` pass.
2. `python apps/mobile/scripts/check-assets.py` passes, and the Android dependency tree contains no browser or JavaScript runtime.
3. The current revision produces arm64 debug and release APKs.
4. Install the APK on an arm64 device and verify API loading/failure states, navigation, scrolling, product images, bag actions, and mascot motion.
5. Record remaining website differences in [parity.md](parity.md).

Gates 1 and the resource/UI-ID check are **verified (local commands)**. The dependency-tree audit, hosted workflow, APK builds, install, and runtime acceptance remain **unverified (needs device)**.

## Pinned renderer references

- [Makepad README](https://github.com/makepad/makepad/blob/506ec05105b9adb08d1d21f9879df181b5244ea7/README.md)
- [Hello World example](https://github.com/makepad/makepad/tree/506ec05105b9adb08d1d21f9879df181b5244ea7/examples/hello_world)
- [Shader example](https://github.com/makepad/makepad/tree/506ec05105b9adb08d1d21f9879df181b5244ea7/examples/shader)
