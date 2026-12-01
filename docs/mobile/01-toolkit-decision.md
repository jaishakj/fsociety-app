# Android toolkit spike

**Status: candidate scaffold only; not validated.** A preliminary Makepad app shell and Android build lane now exist, but no Rust compilation, APK build, or Android device run has succeeded. Makepad remains the first candidate to evaluate, not a validated toolkit decision. Official Android workflow and GPU shader examples establish plausibility, not that this app builds or meets the required frame pacing.

## Required spike gates

The Makepad candidate must be built as an arm64 Android package and demonstrate:

1. A 15-second, multi-stage showreel timeline with overlap, interruption, and skip.
2. A 1000px-perspective layered image tilt driven by touch drag, plus reset/idle behavior.
3. Eighteen moving luminous particles with pause/resume.
4. A continuously animated mascot scene.

The source scaffold currently contains a static shell and route model only. No app scene implements these four gates yet. No APK, frame capture, device run, or FPS measurement exists. Do not report any gate as proven. The checked-in web source does not contain mascot components or mascot artwork; a generic animated placeholder can test renderer mechanics but cannot establish visual parity.

## Candidate and source references

- **Candidate 1: Makepad**, pinned for evaluation to upstream `makepad/makepad` commit `506ec05105b9adb08d1d21f9879df181b5244ea7` (observed upstream `main`, 2026-10-31). Its current `examples/hello_world` uses `makepad-widgets` 2.0 and `app_main!`; `examples/shader` implements a GPU full-screen shader with a frame loop. Official Android instructions use `cargo makepad android ... install-toolchain` and `cargo makepad android run`.
- Fallbacks if the Android spike fails for documented technical reasons: Slint, then custom wgpu.
- A WebView, browser engine, HTML/CSS renderer, and JavaScript engine are disallowed.

References: [Makepad README](https://github.com/makepad/makepad/blob/506ec05105b9adb08d1d21f9879df181b5244ea7/README.md), [Hello World example](https://github.com/makepad/makepad/tree/506ec05105b9adb08d1d21f9879df181b5244ea7/examples/hello_world), [Shader example](https://github.com/makepad/makepad/tree/506ec05105b9adb08d1d21f9879df181b5244ea7/examples/shader).

## Build access blocker

The local host has `adb`, but no `cargo`, `rustc`, `rustup`, Java, Gradle, Android SDK, or NDK. Direct downloads fail TLS in the shell environment. The user has pushed the initial project to `jaishakj/fsociety-app`; the connected GitHub app can read the repository but writes still fail with `403 Resource not accessible by integration`. Changes to the workflow must be pushed by the user from their checkout.

`cargo test --workspace` was attempted again after the shared-store update and failed before compilation because PowerShell cannot find `cargo`. Manifest parsing succeeds; this is not a Rust test result.

## Hosted Android build failures

The first GitHub Actions run failed in Makepad's Linux host dependency `wayland-sys`: `pkg-config` could not find `wayland-client.pc`. The workflow now installs Makepad's Ubuntu Linux development packages (including `libwayland-dev`, `wayland-protocols`, X11, EGL/GLES, DRM/GBM, and audio headers) before Cargo runs.

After the Linux dependency fix, the workflow passed unit tests and Android toolchain installation. The next run passed Makepad's standalone Android wrapper manifest generation and reached compilation of `fsociety-api`. Earlier, `apps/mobile/Cargo.toml` had used workspace-inherited package metadata, unavailable to that standalone wrapper, and Makepad warned about missing icons. The package metadata is now explicit, and the required PNG/ICO app icons are under `apps/mobile/resources`.

The latest Android compile reported `keyring::Entry` and `keyring::Error` missing, followed by unsized `str` errors from password retrieval. The Android dependency enabled keyring's `cli` feature (needed for its Android native-store initializer) but omitted `v1`, which exports the `Entry` and `Error` API used here. The dependency now enables both features. This compile fix has not been rerun yet.

The Android workflow is repository build infrastructure added because the local host cannot compile Android; application implementation remains under `apps/mobile` and port notes under `docs/mobile`. The build script is under `apps/mobile/scripts` to respect the original write boundary.
