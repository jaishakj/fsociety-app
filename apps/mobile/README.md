# Fsociety Mobile

Native Android client written in Rust with Makepad. It must not embed a WebView, browser engine, JavaScript runtime, or HTML/CSS renderer. The existing FastAPI service remains the source of product and Reality data.

## Requirements

- Rust stable toolchain 1.88 or later (`rustup`, `cargo`, `rustc`)
- Git
- Android SDK/NDK and Java; Makepad's Android toolchain installer can provide the Android build components
- Android arm64 device with USB debugging enabled for installation and device verification

## Build an APK

From the repository root, first install Makepad's Android toolchain once:

```sh
cargo install --git https://github.com/makepad/makepad.git --rev 506ec05105b9adb08d1d21f9879df181b5244ea7 cargo-makepad
cargo makepad android --abi=aarch64 install-toolchain
```

Build a debug or release APK (arm64-v8a):

```sh
bash apps/mobile/scripts/build-android.sh debug
bash apps/mobile/scripts/build-android.sh release
```

The script will place the APK at `apps/mobile/dist/fsociety-{debug|release}-arm64.apk`. To install the debug build on a connected device:

```sh
adb install -r apps/mobile/dist/fsociety-debug-arm64.apk
```

## API URL

The default API base is `https://api-fsociety.vercel.app/api/v1`. Override it at build time with `FSOCIETY_API_URL`, for example:

```sh
FSOCIETY_API_URL=https://example.invalid/api/v1 bash apps/mobile/scripts/build-android.sh debug
```

This app calls the existing backend; it does not create or change backend data contracts. It must preserve the website's checkout state, which only quotes merchandise and does not place an order or take payment.

## Validation

Run the Rust unit suite and dependency audit:

```sh
cargo test --workspace
cargo tree --workspace --target aarch64-linux-android
```

The dependency tree must contain no WebView/browser or JavaScript engine crates. Motion and visual parity are `unverified` until checked on a real arm64 Android device; see `../../docs/mobile/parity.md`.

In the current staging environment these commands have not completed: `cargo`/`rustc` are not installed. The hosted workflow runs the unit suite, dependency audit, and both APK builds when the branch is pushed. Treat its result as the first compile validation, not as device verification.

## Source status

This repository's app implementation is under construction. Do not interpret this README as evidence that an APK has already built or that the phone UI has been device-verified.
