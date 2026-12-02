# Website to Android parity

This checklist records source coverage separately from runtime verification. The website in `jaishakj/fsociety` is the visual reference; the deployed API contract remains authoritative for backend behavior.

| Area | Current source coverage | Status / next step |
| --- | --- | --- |
| Brand and launcher | Native FSOCIETY header and favicon-derived launcher assets | **unverified (needs device)** — inspect launcher icon on an installed APK |
| Home | Collection hero, CTA, featured product content, ambient field, Hope artwork | **unverified (needs device)** — check layout, image loading, animation, and idle behavior |
| Shop | API-backed catalogue text, category controls, product cards and paging | **unverified (needs device)** — exercise categories, long scrolling, and image sizing |
| Product detail | API-backed image and details, quantity, size, save/share and local bag actions | **unverified (needs device)** — verify gallery, stock behavior, and bag UX |
| Reality | API-backed topics/concepts and Reality mascot artwork | **unverified (needs device)** — verify scrolling, opening details, and return navigation |
| Navigation | Per-tab back stacks, tab selection styling, and per-route scroll offsets; product data remains loaded on Back | **unverified (needs device)** — verify Android Back, tab reselect, and scroll restoration; full-screen route transitions are not implemented |
| Mascots | Original Hope and Reality artwork, with boop-only motion | **unverified (needs device)** — website gaze tracking, blinking, ear springs, and independent gear motion are not ported |
| Account and checkout | Local bag actions and persistent snapshots; no native account screens or payment | **blocked** — auth UI, shipping gate, line-item controls, and payment are not available |
| Search and wishlist | Saved-product snapshots persist; no wishlist list or search UI is available | **partially fixed** — verify persistence on device; implement search and a browsable wishlist |
| API contract | OpenAPI snapshot, documented endpoints, local subtotal, category sizing, and response fixtures | **verified (OpenAPI and fixture tests)** — Android runtime remains unverified |
| Motion and performance | On-demand boop frames, result wake-up signals, cached/retried reads, and bounded image cache | **unverified (needs device)** — measure frame pacing, redraws, pause/resume, image decode and reduced motion |
| Android package | GitHub Actions workflow builds arm64 debug and release APKs | **unverified (needs device)** — current workflow has not run for this branch |

## Current validation

On 2026-12-02, `cargo fmt --all -- --check` and the asset checker passed on the checkout. Workspace tests (40 total) and strict Clippy passed against an isolated copy of the same Rust source and the exact Makepad revision archive; that copy uses a local path only for Makepad dependency transport. A live Rust client and data-worker probe each decoded two products from the deployed service. The Android screenshot's “API worker unavailable” state did not reproduce on Windows and remains **unverified (needs device)**.

No APK, physical-device check, screenshot, FPS measurement, idle-redraw measurement, or image-memory measurement was produced. See [baseline](baseline.md), [API contract](api-contract.md), [contrast results](contrast.md), and [overnight report](overnight-report.md).

## Website source references

- Website repository: `jaishakj/fsociety`, `apps/web`
- Sizing rule: `apps/web/src/lib/productSizing.ts`
- Mascot components: `apps/web/src/components/mascot/InteractiveHeroMascot.tsx` and `InteractiveRealityMascot.tsx`
- Firefly and hero motion components in `apps/web/src/components/`
- App mascot and favicon assets are copied into `apps/mobile/resources/`

No browser runtime is included in the Android app; website interactions must be implemented with native Makepad widgets and Rust effects.
