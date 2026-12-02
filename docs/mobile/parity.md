# Website to Android parity

This checklist records source coverage separately from runtime verification. The website in `jaishakj/fsociety` is the visual reference; the deployed API contract remains authoritative for backend behavior.

| Area | Current source coverage | Status / next step |
| --- | --- | --- |
| Brand and launcher | Native FSOCIETY header uses the PNG mark; density-specific and adaptive Android launcher icons are generated from the favicon | **source complete, runtime unverified** — inspect icon on an installed APK |
| Home | Collection hero, featured pieces, dress edit with animated shimmer skeletons, Hope artwork, irregular amber fireflies, and a short title reveal | **source complete, runtime unverified** — check layout, image loading, shader appearance, and motion |
| Shop | API-backed catalogue, category controls, uniform 350px cards, whole-card taps, loading shimmer, and scrolling/paging | **source complete, runtime unverified** — exercise filters, long scrolling, card taps, and image sizing |
| Product detail | API-backed image and details, swipe gallery, quantity/size selection, save/share, local bag actions, and fixed buy bar | **source complete, runtime unverified** — verify gallery, choose-size hint, stock behavior, and bag UX |
| Reality | API-backed topics/concepts and Reality mascot artwork | **unverified (needs device)** — verify scrolling, opening details, and return navigation |
| Navigation | Per-tab back stacks, tab selection styling, and per-route scroll offsets; product data remains loaded on Back | **unverified (needs device)** — verify Android Back, tab reselect, and scroll restoration; full-screen route transitions are not implemented |
| Mascots | Original Hope and Reality artwork, tilt on boop, and brief heart-burst feedback | **partial** — website gaze tracking, blinking, ear springs, and independent gear motion are not ported |
| Account | Native sign-in and registration use the website customer API; session tokens use Android Keystore; shipping profile is API-backed | **source complete, runtime unverified** — verify sign-in, profile load/save, and sign-out on Android |
| Bag and checkout | Local bag actions and persistent snapshots; no cart API, checkout, quote, or payment endpoint | **partial** — items do not sync across devices; backend support is required |
| Search and wishlist | Saved-product snapshots persist locally; no search UI or browsable wishlist | **partial** — implement those screens and add backend cart/wishlist persistence before cross-device sync |
| API contract | OpenAPI snapshot, documented endpoints, local subtotal, category sizing, and response fixtures | **verified (OpenAPI and fixture tests)** — Android runtime remains unverified |
| Motion and performance | On-demand hero decrypt, boop, and shimmer frames; result wake-up signals; cached/retried reads; and bounded image cache | **unverified (needs device)** — measure frame pacing, redraws, pause/resume, image decode and reduced motion; native haptics are not exposed in this Makepad Android target |
| Android package | GitHub Actions workflow builds arm64 debug and release APKs | **unverified (needs device)** — current workflow has not run for this branch |

## Current validation

On 2026-12-02, the workspace test suite passed (41 tests), `cargo check -p fsociety-mobile`, strict workspace Clippy, direct `rustfmt --check`, and Android icon resource validation passed using the exact pinned Makepad source snapshot from the local cache. The API retry test helper now closes its local Windows sockets gracefully. Android APK build and device behavior remain **unverified**.

No APK, physical-device check, screenshot, FPS measurement, idle-redraw measurement, or image-memory measurement was produced. See [baseline](baseline.md), [API contract](api-contract.md), [contrast results](contrast.md), and [overnight report](overnight-report.md).

## Website source references

- Website repository: `jaishakj/fsociety`, `apps/web`
- Sizing rule: `apps/web/src/lib/productSizing.ts`
- Mascot components: `apps/web/src/components/mascot/InteractiveHeroMascot.tsx` and `InteractiveRealityMascot.tsx`
- Firefly and hero motion components in `apps/web/src/components/`
- App mascot and favicon assets are copied into `apps/mobile/resources/`

No browser runtime is included in the Android app; website interactions must be implemented with native Makepad widgets and Rust effects.
