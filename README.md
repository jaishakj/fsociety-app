<div align="center">

<img src="apps/mobile/assets/favicon.svg" alt="FSOCIETY Logo" width="96" height="96" />

# FSOCIETY Mobile

**Native Android storefront and editorial app built in pure Rust with Makepad.**

[![Android APK CI](https://github.com/jaishakj/fsociety-app/actions/workflows/android.yml/badge.svg)](https://github.com/jaishakj/fsociety-app/actions/workflows/android.yml)
![Version](https://img.shields.io/badge/version-0.1.0-FF2E43?style=flat)
![Rust](https://img.shields.io/badge/rust-1.88%2B-0B0B0E?style=flat&logo=rust)
![Platform](https://img.shields.io/badge/android-arm64--v8a-0B0B0E?style=flat&logo=android)
![License](https://img.shields.io/badge/license-MIT-EDEDE8?style=flat)

No WebView. No embedded browser engine. No JavaScript runtime.

</div>

---

## Overview

FSOCIETY Mobile (`com.fsociety.mobile`) is a hardware-accelerated native Android application rendered directly through **Makepad** over OpenGL ES 2.0+ and backed by the live FSOCIETY FastAPI service (`https://api-fsociety.vercel.app/api/v1`).

| Property | Value |
| :--- | :--- |
| **App Name** | `Fsociety` |
| **Package ID** | `com.fsociety.mobile` |
| **App Version** | `0.1.0` |
| **Target ABI** | `arm64-v8a` (`aarch64-linux-android`) |
| **Android SDK** | Min SDK `26` (Android 8.0+) · Target SDK `35` |
| **Rust Toolchain** | Stable `1.88+` (Edition `2021`) |
| **UI Framework** | Makepad (`rev 506ec051`) |
| **License** | MIT (`Cargo.toml`) |

---

## Features

- **Home & Live Shop Storefront**
  - Rotating per-launch category spotlight rail (`Dress`, `Foot Wears`, `Inner Wears`, `Saree`, `Skirts`, `T-Shirts`, `Tops`), fresh mixed showcase grid, and `Recently Viewed` shelf
  - Dock-side Search toggle with up to 5 recent-search history chips (`RecentSearches`) and an inline Shop `CLEAR ACTIVE SEARCH` reset button
  - Category filter chips, sort controls (`NEWEST`, `LOW → HIGH`, `HIGH → LOW`), `IN STOCK` filter chip, paginated browsing, and infinite-scroll prefetching
  - Uniform 3:4 portrait product cards with Liquid Glass styling, skeleton shimmer loaders, and bounded image caching
- **Dedicated Kicks / Footwear Experience (`Tab::Shoes`)**
  - Separate acid-volt, cyber-mint, violet & magenta colorway with custom single-pass Liquid Glass (`KicksGlassPanel`, `KicksGlassChip`, `KicksGlassButton`, `KicksNameplate`, `KicksCard`)
  - Animated `KicksStage` & `KicksSpotlight` GPU shaders: sweeping energy ribbons, spinning orbital halo ring, pulsing cyber reticle, swinging lace cords, hazard HUD rails, and tap-triggered neon shockwaves
  - Interactive **Kaiyo** Sneakerhead Mascot (`shoes-directions.webp` / `shoes-reactions.webp`) with beat-groove bounce, gaze tracking, and air-walk boop reactions
  - Live `Foot Wears` drop spotlight (`NEXT DROP` cycler), filter/sort bar (`ALL KICKS`, `LOW → HIGH`, `HIGH → LOW`, `IN STOCK`), and uncropped sneaker grid
- **Product Detail & Saved Wishlist**
  - Swipeable full-ratio image gallery with thumbnail strip and indicator counters
  - Category-aware size selection, stock badges, sticky `ADD TO BAG` footer, share action, related pieces, and Wishlist saving
  - Dedicated **Saved** screen accessible from the header heart button, ordering newest saved pieces first, showing category counts and cached stock/low-stock notes
- **Bag & Payment Status**
  - Live header bag badge, per-item quantity steppers (`-` / `+`) capped against cached product stock, `Save for later` and `×` remove actions, shipping hint, and decimal-exact piece-count subtotal via `rust_decimal`
  - **Checkout** action routes to an explicit payment-status view while server-side order and payment endpoints remain unimplemented on the backend
- **Reality Knowledge Hub**
  - Filterable topics, difficulty chips (`ALL`, `BEGINNER`, `INTERMEDIATE`, `ADVANCED`), paginated concept cards, and detailed concept views with sources
- **Interactive Live Mascots (`Hope` & `Reality Companion`)**
  - Custom `LiveMascot` widget animated with dual sprite atlases (`-directions.webp` and `-reactions.webp`) featuring pointer/touch gaze tracking, blinking, spring squash-and-stretch physics, and tap/boop reactions
- **Account, Collector Milestones & Settings**
  - Customer sign-in and registration against the shared FSOCIETY API, Android Keystore credential storage, shipping address editing, and local **Collector Milestones** tier card (`First Look`, `Curator`, `Insider`, `Archivist`)
  - Dedicated **Settings** screen with persistent defaults (`default_sort`, `default_size`, `hide_out_of_stock`, `show_stock_badges`, `restock_watch_alerts`, `auto_open_bag_on_add`, `rotate_home_category`, `show_recently_viewed`, `mascots_enabled`, `ambient_fireflies`, `reduced_motion`, `show_greeting`, `show_style_milestones`, `include_price_in_share`), cache/data clearing actions, and Privacy/Terms views
- **Smooth Mobile UX**
  - Tuned inertial touch scrolling, shader firefly background effects, title decrypt transitions, and a Liquid Glass curved bottom navigation bar (`Home`, `Shop`, `Reality`, `Account`) + adjacent floating Search button

---

## Workspace Architecture

```text
fsociety-app/
├── apps/mobile/                 # Android & desktop Makepad UI application (v0.1.0)
│   ├── assets/                  # Web-derived brand icons & favicon SVG
│   ├── resources/               # Bundled SVGs, sprite atlases (.webp), and Android manifest/icons
│   │   └── android/             # Custom AndroidManifest.xml.template & adaptive mipmap icons
│   ├── scripts/                 # build-android.sh & check-assets.py validator
│   └── src/
│       ├── main.rs              # App entry point using FontSet::System
│       ├── app.rs               # Event loop, touch inertia, and screen state
│       ├── app/nav.rs           # Typed routing, visibility sync, and Collector Milestones card
│       ├── mascot.rs            # Animated LiveMascot widget & spring/gaze math
│       ├── kicks_fx.rs          # GPU shader stage, spotlight suspension & pulse effects for Kicks
│       ├── images.rs            # Multi-worker bounded HTTPS image loader & LRU/disk cache
│       ├── data.rs              # Background API worker with request deduplication & cancellation
│       ├── routes.rs            # Typed routes and per-tab navigation stacks
│       ├── ui.rs                # Makepad live DSL layout, Liquid Glass theme & shaders
│       └── app/screens/         # Screen controllers (bag, catalogue, events, product, reality, settings, wishlist)
├── crates/
│   ├── api/                     # Typed blocking REST client, AuthSession & Keystore persistence
│   ├── store/                   # Persistent cart, wishlist, settings, history & atomic JSON storage
│   ├── theme/                   # Design system color tokens & contrast tests
│   └── fx/                      # Reusable animation easing & spring math primitives
└── docs/mobile/                 # API contract, parity matrix, security audit & design docs
```

---

## Security & Build Hardening

- **Least-Privilege Android Manifest**: Ships a custom [AndroidManifest.xml.template](apps/mobile/resources/android/AndroidManifest.xml.template) requesting only `INTERNET` and `ACCESS_NETWORK_STATE`, with `android:allowBackup="false"` and `android:usesCleartextTraffic="false"`.
- **Network & SSRF Protections**: Enforces HTTPS (`rustls-tls`) in release builds, blocks embedded URL credentials, private/loopback IPv4, bracketed IPv6 (`[::1]`, `[fe80::1]`), and IPv4-mapped IPv6 (`[::ffff:127.0.0.1]`) addresses in image loading, validates API path slugs against traversal/delimiters, and bounds response sizes (`8 MiB` API / `16 MiB` images) with same-origin redirect limits.
- **APK Size Optimization**: Configures `app_main!(App, font_set: System)` to use Android `/system/fonts/` fallback instead of bundling ~46 MB of CJK/Emoji font files, alongside `[profile.release]` (`opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = "debuginfo"`).

---

## Getting Started

### Prerequisites

- **Rust** `1.88+` (`rustup`, `cargo`, `rustc`)
- **Java 17** & **Android SDK / NDK** (automatically provisioned by `cargo-makepad`)
- **Git** & an `arm64-v8a` Android device (with `adb` for local install)

### 1. Install `cargo-makepad` & Android Toolchain

Run from the repository root:

```bash
cargo install --git https://github.com/makepad/makepad.git --rev 506ec05105b9adb08d1d21f9879df181b5244ea7 cargo-makepad
cargo makepad android --abi=aarch64 install-toolchain
```

### 2. Build & Install the APK

```bash
# Release build (recommended for everyday use)
bash apps/mobile/scripts/build-android.sh release
adb install -r apps/mobile/dist/fsociety-release-arm64.apk

# Debug build (for development diagnostics only)
bash apps/mobile/scripts/build-android.sh debug
adb install -r apps/mobile/dist/fsociety-debug-arm64.apk
```

Artifacts are written to `apps/mobile/dist/`:
- **Release (`fsociety-release-arm64.apk`)**: Optimized, `debuggable="false"`, HTTPS-only. Note that CI release APKs without a `--keystore` flag are signed with Makepad's test keystore—sign with your own private release keystore before Play Store or public distribution.
- **Debug (`fsociety-debug-arm64.apk`)**: Unoptimized (`opt-level = 0`), larger binary with DWARF debug info, `debuggable="true"`, and loopback HTTP support enabled.

---

## Validation & CI Checks

GitHub Actions ([`.github/workflows/android.yml`](.github/workflows/android.yml)) enforces every check below on pushes to `main` and `codex/**`:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
python apps/mobile/scripts/check-assets.py
cargo test --workspace
cargo tree --workspace --target aarch64-linux-android
```

---

## Documentation

- [Mobile Build & API Notes](apps/mobile/README.md)
- [API Contract](docs/mobile/api-contract.md)
- [Parity Matrix](docs/mobile/parity.md)
- [Security Audit](docs/mobile/security-audit.md)
- [Architecture Decisions](docs/mobile/decisions.md)
