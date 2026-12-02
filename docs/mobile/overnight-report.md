# FSOCIETY Android overnight report

Date: 2026-12-02  
Branch: `codex/quality-overnight`  
Base: `6597a10` (`Fix product image aspect ratios`)

## Finished and validated source slices

- WS0: formatting, strict Clippy, asset/UI-ID checks in CI; updated the asset checker and recorded baseline evidence.
- WS1: documented the deployed API contract, removed unsupported cart/quote calls, used local decimal totals and website category sizing, and added API response fixtures.
- WS2 partial: moved app state, navigation, route family logic, and UI DSL into modules; wired the theme crate and added a contrast checker. Existing fixed catalogue slots and one shared scroll container remain.
- WS3 partial: three API workers, duplicate suppression, supersession, stale-while-revalidate caches, 8-second GET budget and one retry; UI wake signals; bounded image-byte cache and Makepad asynchronous decode/downscale path. No device memory or frame measurements were possible.
- WS4 partial: independent Home/Shop/Reality/Account stacks, Android Back behavior, tab reselect-to-root, per-route scroll offsets, retained catalogue UI on Back, and an animated selected-tab style. Full route push/fade and icon navigation are still absent.
- WS6 partial: cart and wishlist snapshots now share one atomic app-private store file. Prices remain decimal strings; account, search, browsable wishlist, line-item controls, and checkout gating remain incomplete.
- WS5 partial: removed glyph characters used as UI icons/selected markers; selected size state uses the existing animated chip style. Added WCAG contrast math and tests for the six active text/button palette pairs.

## Validation

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | **verified** on the source checkout |
| `python apps/mobile/scripts/check-assets.py` | **verified** — 3 bundled resources, 138 unique UI IDs, no inline colors |
| `cargo test --workspace --offline` | **verified** in the isolated Windows test copy — 40 passed, 0 failed |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | **verified** in the isolated Windows test copy |
| `git diff --check` | **verified** before final docs update; rerun on the morning checkout |
| Android APK build, GitHub Actions, install, and runtime | **unverified (needs device / Android toolchain)** |

The repository checkout could not resolve Makepad's pinned Git revision from its local Cargo cache, so Rust tests ran in a synced copy against the exact pinned Makepad source archive. Only the test copy's Makepad dependency transport changes to a local path; app/crate source matches the checkout. Cargo reports the upstream Makepad manifest's redundant `homepage` warning; strict Clippy itself passes.

## Findings F01–F29

No source slice could be committed because Git cannot create `.git/index.lock` in this environment. Therefore the statuses below describe the working tree on `codex/quality-overnight`, not commits.

| ID | Status | Evidence / remaining work |
| --- | --- | --- |
| F01 | partially fixed | Main routes have content; Wishlist/legal/404 and complete auth screens are still absent. |
| F02 | fixed | API contract docs, fixture decodes, local subtotal and category sizing match deployed OpenAPI. |
| F03 | deferred | Auth methods exist in the data layer; account and sign-in UI are not wired. |
| F04 | partially fixed | Cart and wishlist snapshots persist and corrupt JSON falls back safely; no debounced writes or usable wishlist screen yet. |
| F05 | deferred | Search still opens Shop; no query UI or `q` results. |
| F06 | partially fixed | Theme, store, FX, image loader, and UI signal are wired; related concepts and some helpers remain unused. |
| F07 | deferred | Brand font files and licenses were not added; Makepad default font remains. |
| F08 | partially fixed | Stacks, tab reset/selection, scroll retention are tested; full page transition and icons remain. |
| F09 | deferred | Product/category/topic/concept/gallery fixed slots remain. |
| F10 | partially fixed | Main controls use 48dp sizing; small labels and older controls still need an audit. |
| F11 | fixed | UI colors come from `fsociety-theme`; asset checker rejects inline color literals. |
| F12 | partially fixed | Glyph icon/selection markers removed from the app source; vector icon set is not implemented. |
| F13 | deferred | Loading/error strings still expose some raw errors; Retry, skeleton, offline, and image-retry states remain. |
| F14 | deferred | Concept detail is still one text label; sources and related concepts are not interactive. |
| F15 | partially fixed | Local persistent bag and subtotal work; line-item editing, remove, confirm-clear, and auth/shipping gate remain. |
| F16 | partially fixed | Mascot artwork and boop response exist; gaze, blink, ear/gear motion, hero and showreel parity remain. |
| F17 | deferred | Fixed dimensions and preset window remain; responsive layouts need phone/tablet runtime checks. |
| F18 | deferred | Firefly shader is still grid-based and in a strip rather than ambient behind content. |
| F19 | partially fixed | Permanent app/mascot loop removed; visible Home/Shop fireflies still animate continuously and pause/resume is unverified. |
| F20 | fixed | API completion uses Makepad's UI signal instead of the 200 ms polling timer. |
| F21 | partially fixed | Worker pool, coalescing, caches, supersession, timeout and retry are present; runtime load behavior is unmeasured. |
| F22 | partially fixed | Image loading is asynchronous and downscaled; on-device layout shift is unverified. |
| F23 | partially fixed | Encoded-byte cache has LRU and disk caps; Makepad performs the async decode, but decoded memory is not measured. |
| F24 | deferred | Screens still share one scroll tree; lists are not virtualized. |
| F25 | partially fixed | `main.rs` is now a small module entry point; `ui.rs` and `app.rs` remain large. |
| F26 | partially fixed | CI includes format, Clippy, asset and test gates; test count is 40, below 60, and no UI smoke test exists. |
| F27 | partially fixed | README, mobile guide, parity, decision and handoff docs updated; commit state and current Android run remain unavailable. |
| F28 | deferred | No in-app/OS reduce-motion preference or accessibility content-description audit. |
| F29 | unverified (needs device) | Android Keystore initialization has not been exercised on an Android device. |

## What could not be verified

- Android SDK, Java, and Bash were not available in this host shell; no APK was built. No physical device, screenshot, GitHub run, FPS, redraw, memory, or keyboard result is available.
- The live API decoded successfully in earlier host probes, but Android networking remains **unverified (needs device)**.
- UI parity, touch behavior, rotation, Android Back, and real-world persistence remain **unverified (needs device)**.
- No dependency was added in this continuation. The existing `fsociety-store` and `fsociety-fx` crates are now used by the app.

## Git blocker

The branch is `codex/quality-overnight`. The verified source remains uncommitted because Git previously failed to create `.git/index.lock` with `Permission denied`, including after repository metadata write access was granted. The same operation was not retried again. Keep the changes on this branch and use the staging/commit instructions in [PUSH-MANUALLY.md](../../PUSH-MANUALLY.md) once Git metadata writes work.

## Start with coffee

1. Run `git status --short --branch`, review the working diff, then commit the verified slices on `codex/quality-overnight` when `.git/index.lock` can be created.
2. In a Linux or configured Android environment, build the arm64 debug APK, install it, and check: cold start; Shop scroll and category selection; open a product and Back; add to bag, kill and relaunch; wishlist restore; Reality topic open/back; rotate; airplane mode; sign in; search keyboard.
3. Continue with WS6 search/auth and route screens, then WS5 states/typography, WS7 motion/reduce-motion, WS8 quality gates and WS9 acceptance. Do not claim website parity until those checks pass.
