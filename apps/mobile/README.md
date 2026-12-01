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

## Current implementation and validation

The current native screen includes the FSOCIETY wordmark/favicon, the collection landing screen, a GPU-rendered 18-light background, API-backed product/category/topic text, a product detail screen with the API image, the two original website mascot images, mascot tap feedback and gentle rotation, an account information screen, and a bag information screen. The mascots were copied from the public website repository (`apps/web/public/mascot-base.png`, `reality-mascot-base.png`, and `reality-gear.png`); their transparent source images are preserved in `assets/`, and the images used by Makepad are copied into `resources/` so the Android bundle can resolve them. Launcher icon files are derived from the website favicon and touch icon.

This is an implementation slice, not a complete storefront. The account and bag screens are informational placeholders. Sign-in/sign-up/profile persistence, cart editing and quote submission, category filters, full topic/concept navigation, and complete parity with the website's canvas mascots (gaze tracking, blinking, ear motion, and animated gear) are not wired into these screens yet. The current mascot motion is a small whole-image sway and a tap reaction. Product/API image loading and UI behavior still need a successful Android build and device verification.

The last known successful hosted Android build was the earlier repository revision `9ae609dfcddfe2d7c4893e829e5696260a7006f8`; it does not verify the current unpushed edits. See `../../docs/mobile/parity.md` for the current checklist.

## Validation

Run the Rust unit suite and dependency audit:

```sh
cargo test --workspace
cargo tree --workspace --target aarch64-linux-android
```

The dependency tree must contain no WebView/browser or JavaScript engine crates. Motion and visual parity are `unverified` until checked on a real arm64 Android device; see `../../docs/mobile/parity.md`.

Check static Makepad asset references with:

```sh
python apps/mobile/scripts/check-assets.py
```

For the current local changes, `cargo test --workspace` could not start because `cargo` is not installed on this host. No compile, APK, or device verification has been performed for these edits. Push the changes from your checkout to run the hosted workflow; a green workflow will establish compilation and APK packaging, while an installed-device check is still needed for runtime behavior.
