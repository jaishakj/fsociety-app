# Website to Android parity

This checklist separates assets copied from the website from behaviors that still need implementation or runtime verification. Source references are the public `jaishakj/fsociety` repository, branch `main`.

| Area | Current native work | Status / next verification |
| --- | --- | --- |
| Brand and launcher | Website favicon-derived Makepad icon files; native FSOCIETY header | Files are in Makepad's `resources/` bundle; verify launcher appearance on device |
| Home hero | Native text, collection CTA, original site hero image | References use Makepad `crate_resource("self:resources/…")`; verify image decoding and layout on device |
| Ambient effects | GPU shader field intended to draw 18 drifting lights | Implemented in source; confirm shader compilation, pause/resume, and frame pacing on device |
| Hope mascot artwork | Original `mascot-base.png` copied; mobile composite adds eye pupils | Bundled from `resources/`; verify scaling and transparency on device |
| Hope mascot interaction | Whole-image idle sway and tap-triggered rotation/status text | Partial; original web eye tracking, blinking, and springy ears are not ported |
| Reality mascot artwork | Original `reality-mascot-base.png` and `reality-gear.png` copied; mobile composite adds pupils and gear | Bundled from `resources/`; verify composition against the source site |
| Reality mascot interaction | Whole-image idle sway and tap-triggered rotation/status text | Partial; original gaze, blink, and independent gear animation are not ported |
| Product listing | API-backed product names, descriptions, category, price, stock/sizes on detail, and first product image | Source wired; verify public API reachability, response mapping, image loading, and error state |
| Categories and Reality topics | API-backed text labels | Source wired; verify response rendering and add dedicated browsing/detail interactions |
| Product details | Detail route and API request for selected first/latest product | Source wired; no per-product cards/selection grid yet; verify image and detail navigation |
| Account | Native informational placeholder | Auth forms, saved session display, shipping profile, and sign-out remain |
| Bag/checkout | Informational route clarifying quote-only behavior | Cart edits, customer cart, quote submission, and quote display remain |
| Website canvas effects | None of the website's HTML/Canvas component runtime is embedded | Port interactions natively and compare with the live site; no WebView/JavaScript is allowed |
| APK | Existing workflow builds arm64 debug/release artifacts | Earlier revision passed; current unpushed diff requires a new green workflow and install check |

## Fixes made after the device screenshots

- The static UI image URIs pointed at `crate://self/assets/...`, while Makepad packages the mobile crate's `resources/` directory. The image files are now copied into `apps/mobile/resources/`, and the UI resolves them from there.
- The first resource-path correction still used the wrong handle constructor. The pinned Makepad image examples use `crate_resource("self:resources/…")`; the UI now uses that constructor and the source check rejects the old `dep("crate://…")` form.
- A previous screen edit accidentally gave the Reality panel the Home mascot's live ID. The screens now have distinct IDs, and the Home mascot is placed in the Home hero; the Reality mascot stays on Reality.
- The firefly shader returned amber RGB with varying alpha through an opaque quad, which rendered as a solid gold panel on Android. It now outputs the page background color plus the light contribution with opaque alpha.
- `apps/mobile/scripts/check-assets.py` checks local resource resolution and unique/referenced live UI IDs.

These fixes pass the source-level checks listed in the README, but remain unverified in a new APK until the updated commit is built and installed.

## Website source assets

- `apps/web/public/mascot-base.png`
- `apps/web/public/reality-mascot-base.png`
- `apps/web/public/reality-gear.png`
- `apps/web/public/favicon-32.png`, `favicon-48.png`, `apple-touch-icon.png`, and `favicon.ico`
- `apps/web/src/components/mascot/InteractiveHeroMascot.tsx`
- `apps/web/src/components/mascot/InteractiveRealityMascot.tsx`

Original image files live under `apps/mobile/assets/`; runtime copies referenced by Makepad live under `apps/mobile/resources/`. `python apps/mobile/scripts/check-assets.py` checks that all local `dep(...)` image paths resolve within the bundled resource directory. Do not report the current mascot or storefront as complete until the remaining rows are implemented and the Android runtime is checked.
