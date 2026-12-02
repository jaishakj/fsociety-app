# FSOCIETY Mobile

Native Android client written in Rust with Makepad. It calls the existing FastAPI service and does not embed a WebView, browser engine, JavaScript runtime, or HTML/CSS renderer.

## Requirements

- Rust stable 1.88 or later (`rustup`, `cargo`, `rustc`)
- Git
- Java 17 and Android SDK/NDK for APK builds
- An arm64 Android device for installation and runtime checks

## Build an APK

From the repository root, install Makepad's Android toolchain once:

```sh
cargo install --git https://github.com/makepad/makepad.git --rev 506ec05105b9adb08d1d21f9879df181b5244ea7 cargo-makepad
cargo makepad android --abi=aarch64 install-toolchain
```

Build and install a debug APK:

```sh
bash apps/mobile/scripts/build-android.sh debug
adb install -r apps/mobile/dist/fsociety-debug-arm64.apk
```

The release APK is built with `bash apps/mobile/scripts/build-android.sh release`. Both builds target arm64-v8a and write to `apps/mobile/dist/`.

## API and bag behavior

The default base URL is `https://api-fsociety.vercel.app/api/v1`. The API contract snapshot and response fixtures are documented in [api-contract.md](../../docs/mobile/api-contract.md). Product sizes follow the website category rule because the API returns product-level stock and no variants. Bag totals are calculated locally from loaded catalogue prices. The API currently provides no cart persistence, quote, checkout, or payment endpoints.

## Implementation status

The source contains the FSOCIETY header and icon assets, Home and Shop content, product detail and bag actions, API-fed product/category/topic content, and mascot artwork with basic motion. The bag and saved-product snapshots persist in app-private JSON. This is not full website parity. Account and payment checkout remain incomplete; the website mascots' gaze, blink, ear, and gear behaviors, and other route details still need implementation or device verification. See [the parity checklist](../../docs/mobile/parity.md).

## Validation

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
python apps/mobile/scripts/check-assets.py
cargo tree --workspace --target aarch64-linux-android
bash apps/mobile/scripts/build-android.sh debug
bash apps/mobile/scripts/build-android.sh release
```

On 2026-12-02 formatting and the asset checker passed on this checkout. Tests (40 passed) and strict Clippy passed in an isolated copy using the exact pinned Makepad source snapshot. Android APK build, CI, install, and runtime behavior remain **unverified (needs device)**. See [baseline](../../docs/mobile/baseline.md) and [overnight report](../../docs/mobile/overnight-report.md).
