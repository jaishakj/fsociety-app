# Android toolkit decision

**Decision: continue the native Makepad implementation as the Android renderer.** The project already has a Rust/Makepad Android build lane and previously produced successful hosted APK builds. That evidence applies to the revision recorded in `apps/mobile/README.md`, not automatically to later local edits.

## Constraints

- Keep the app native and Rust-rendered. Do not embed a WebView, browser engine, JavaScript runtime, or HTML/CSS renderer.
- Keep the existing FastAPI service and its contracts unchanged.
- Keep application changes inside `apps/mobile` and implementation/parity notes inside `docs/mobile`.
- Treat hosted compilation, installed-device behavior, and visual parity as separate validation gates.

## Current evidence

- The earlier hosted revision passed unit tests, dependency inspection, and arm64 debug/release APK builds (commit `9ae609dfcddfe2d7c4893e829e5696260a7006f8`).
- The mobile shell now includes initial route-specific screens, API-driven product/category/topic display, a small GPU firefly field, the original website mascot images with simple sway/tap feedback, and favicon-derived icons.
- The current local diff has not been compiled or built. This host has no `cargo`, `rustc`, or `rustup`; the new behavior has not been verified on a device.
- The original website mascot components are browser-canvas implementations. Their artwork was copied from the website repository; their full dynamic eye/ear/gear behaviors have not yet been ported. See `parity.md`.

## Acceptance gates

1. Hosted `cargo test --workspace` succeeds.
2. Hosted dependency inspection finds no browser runtime or JavaScript engine.
3. Hosted arm64 debug and release APK builds succeed and APK artifacts install.
4. On a physical arm64 device, verify navigation, API loading/failure states, image loading, scroll behavior, animation stability, and account/bag messaging.
5. Complete the visual/interaction parity checklist in `parity.md`; record any intentional differences.

Until these gates pass for the current revision, report implementation as in progress and device behavior as unverified.

## Pinned renderer references

- [Makepad README](https://github.com/makepad/makepad/blob/506ec05105b9adb08d1d21f9879df181b5244ea7/README.md)
- [Hello World example](https://github.com/makepad/makepad/tree/506ec05105b9adb08d1d21f9879df181b5244ea7/examples/hello_world)
- [Shader example](https://github.com/makepad/makepad/tree/506ec05105b9adb08d1d21f9879df181b5244ea7/examples/shader)
