# Android parity tracking

No APK or real-device render has been verified yet. Entries remain **unverified** until observed on an arm64 Android device.

| Web source behavior | Rust target | Status | Evidence / gap |
|---|---|---|---|
| IntroShowreel timeline and dismissal | `crates/fx::intro_showreel` | unverified | Source-timed state model added; no Makepad renderer or Android build yet |
| DepthStackHero entrance, 3D tilt, touch drag | `crates/fx::TouchTilt` and Makepad GPU hero | unverified | Touch transform mapping added; no 3D renderer or device capture yet |
| FireflyField 18-particle animation and pause | `crates/fx::FireflySpec` and Makepad GPU field | unverified | Exact source parameters/keyframes modeled; no particle renderer or Android build yet |
| FallingLeavesField 12 leaves | `apps/mobile` GPU field | unverified | No Android build yet |
| CustomCursor touch ripple/follower | `apps/mobile` touch effect | unverified | No Android build yet |
| CartDrawer and SizeChoiceDialog transitions | `apps/mobile` cart overlays | unverified | No Android build yet |
| SearchModal and NavBar transitions | `apps/mobile` overlays/navigation | unverified | No Android build yet |
| Product images fetched, decoded off-thread, and cached | `apps/mobile/src/images.rs` | unverified | Bounded worker/cache foundation added; not yet wired to product screens |
| Typed API calls and session/profile/cart operations | `apps/mobile/src/data.rs`, `crates/api` | unverified | Background request service added; not yet connected to screen actions |
| OriginDropdown rotation and spring | `apps/mobile` native menu | unverified | No Android build yet |
| Button hover/tap behavior | `apps/mobile` touch feedback | unverified | No Android build yet |
| Diwali campaign countdown | `crates/fx::diwali_countdown` | unverified | Source implementation and unit test added; test suite has not run |
| Three mascot components / two Reality mascots | `apps/mobile` | unverified / source missing | No matching mascot implementation/artwork exists in the checked web source |

The full source inventory and exact web values are in `00-repo-understanding.md`. No row may be marked verified from source inspection alone.
