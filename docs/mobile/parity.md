# Website to Android parity

This checklist separates assets copied from the website from behaviors that still need implementation or runtime verification. Source references are the public `jaishakj/fsociety` repository, branch `main`.

| Area | Current native work | Status / next verification |
| --- | --- | --- |
| Brand and launcher | Website favicon-derived Makepad icon files; native FSOCIETY header | Source copied; verify launcher appearance on device |
| Home hero | Native text, collection CTA, existing hero image | Implemented in source; build/device layout unverified |
| Ambient effects | GPU shader field intended to draw 18 drifting lights | Implemented in source; confirm shader compilation, pause/resume, and frame pacing on device |
| Hope mascot artwork | Original `mascot-base.png` copied; mobile composite adds eye pupils | Artwork present; verify scaling and transparency on device |
| Hope mascot interaction | Whole-image idle sway and tap-triggered rotation/status text | Partial; original web eye tracking, blinking, and springy ears are not ported |
| Reality mascot artwork | Original `reality-mascot-base.png` and `reality-gear.png` copied; mobile composite adds pupils and gear | Artwork present; verify composition against the source site |
| Reality mascot interaction | Whole-image idle sway and tap-triggered rotation/status text | Partial; original gaze, blink, and independent gear animation are not ported |
| Product listing | API-backed product names, descriptions, category, price, stock/sizes on detail, and first product image | Source wired; verify public API reachability, response mapping, image loading, and error state |
| Categories and Reality topics | API-backed text labels | Source wired; verify response rendering and add dedicated browsing/detail interactions |
| Product details | Detail route and API request for selected first/latest product | Source wired; no per-product cards/selection grid yet; verify image and detail navigation |
| Account | Native informational placeholder | Auth forms, saved session display, shipping profile, and sign-out remain |
| Bag/checkout | Informational route clarifying quote-only behavior | Cart edits, customer cart, quote submission, and quote display remain |
| Website canvas effects | None of the website's HTML/Canvas component runtime is embedded | Port interactions natively and compare with the live site; no WebView/JavaScript is allowed |
| APK | Existing workflow builds arm64 debug/release artifacts | Earlier revision passed; current unpushed diff requires a new green workflow and install check |

## Website source assets

- `apps/web/public/mascot-base.png`
- `apps/web/public/reality-mascot-base.png`
- `apps/web/public/reality-gear.png`
- `apps/web/public/favicon-32.png`, `favicon-48.png`, `apple-touch-icon.png`, and `favicon.ico`
- `apps/web/src/components/mascot/InteractiveHeroMascot.tsx`
- `apps/web/src/components/mascot/InteractiveRealityMascot.tsx`

The image files live under `apps/mobile/assets/`; the Makepad launcher resources live under `apps/mobile/resources/`. Do not report the current mascot or storefront as complete until the remaining rows are implemented and the Android runtime is checked.
