# Mobile implementation decisions

## 2026-12-01: local bag totals use `rust_decimal`

The deployed API's OpenAPI document has no cart or merchandise-quote routes. The
mobile bag therefore keeps the catalogue price loaded with each product and
calculates its subtotal locally. `rust_decimal` is a direct mobile dependency so
price multiplication and addition remain decimal-exact. This is a display-only
subtotal; it does not reserve stock or create an order.

## 2026-12-01: sizes come from category rules

The deployed `ProductOut` schema has no `variants` field. The app follows the
website's `productSizing.ts` rule: footwear has no apparel size selector, dresses
use XS through XXL, and other categories use S through XXL. The API only reports
product-level stock, so the app does not claim per-size stock availability.

## 2026-12-02: Makepad colors come from the native theme crate

The pinned Makepad `script_mod!` macro supports Rust-value interpolation, and
its script runtime accepts a packed `RRGGBBAA` color value. The app now converts
`fsociety-theme::Rgb` constants to that format and injects them into the DSL.
The existing palette values remain unchanged; additional named surface, border,
image, hover, pressed, and price tokens cover colors already used by the UI.
`check-assets.py` rejects inline Makepad `#x` color literals so future screens
cannot drift from the Rust theme constants.

## 2026-12-02: persist cart and wishlist snapshots locally

The public API has no cart endpoint. `fsociety_store::PersistentState` stores
the cart and wishlist snapshots in one app-private JSON file using the store
crate's atomic temporary-file replacement. The app does not persist auth
credentials. Prices are retained as decimal strings and totals are recalculated
with `rust_decimal`. There is no debounce yet; writes happen only after a bag
or saved-item mutation. Corrupt JSON falls back to an empty state and is covered
by a store test.

## 2026-12-02: mobile dependencies must not inherit workspace entries

The pinned `cargo-makepad` Android builder creates a standalone wrapper
manifest from `apps/mobile/Cargo.toml` and appends an empty `[workspace]`; it
copies only root `[patch.*]` sections, not `[workspace.dependencies]`. Thus
`rust_decimal.workspace = true` failed during the APK build before compilation.
The mobile package now declares the same compatible `rust_decimal` version and
Serde feature directly. The resource/ID checker rejects workspace-inherited
fields in the mobile manifest to catch this wrapper-specific constraint before
the Android build step.
