# FSOCIETY Android

Native Android storefront written in Rust with Makepad. The app uses the existing FSOCIETY API and does not embed a WebView, browser, or JavaScript runtime.

## Current state

The current source includes API-backed products and Reality content, product details, a locally persisted bag and wishlist, decimal-exact bag subtotal, the website mascot artwork, and native motion effects. The deployed API does not expose cart or quote routes; checkout/payment, native account screens, and full website motion parity remain incomplete. Installed-device behavior remains **unverified (needs device)**.

## Validation on 2026-12-02

- `cargo fmt --all -- --check`: **verified (`cargo fmt --all -- --check`)** on this checkout.
- `python apps/mobile/scripts/check-assets.py`: **verified (`check-assets.py`)** — 3 bundled resources and 138 UI IDs.
- `cargo test --workspace --offline` (40 tests) and `cargo clippy --workspace --all-targets --offline -- -D warnings`: **verified (isolated Windows build copy)** using the exact pinned Makepad revision from its source archive. The copy changes only Makepad's dependency transport to a local path; the Rust source matches this checkout.
- `cargo fmt --all -- --check`: **verified (`cargo fmt --all -- --check`)** on this checkout.
- Public API response decoding and the mobile data worker both returned live products on this host. The Android screenshot's “API worker unavailable” state was not reproduced here; Android runtime behavior is **unverified (needs device)**.
- Current branch has not been run in GitHub Actions. Android SDK/Java/Bash were not available through this host, so no APK or device result was produced in this session.

See [the API contract](docs/mobile/api-contract.md), [baseline](docs/mobile/baseline.md), and [overnight report](docs/mobile/overnight-report.md) for evidence and limitations.

## Build and install

Requirements: Rust stable 1.88 or later, Git, Android SDK/NDK and Java 17. From the repository root:

```sh
cargo install --git https://github.com/makepad/makepad.git --rev 506ec05105b9adb08d1d21f9879df181b5244ea7 cargo-makepad
cargo makepad android --abi=aarch64 install-toolchain
bash apps/mobile/scripts/build-android.sh debug
adb install -r apps/mobile/dist/fsociety-debug-arm64.apk
```

See [the mobile build guide](apps/mobile/README.md) for release builds and validation commands. The APK targets arm64-v8a.
