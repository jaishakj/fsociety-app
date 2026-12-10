# FSOCIETY Mobile — Overnight Architecture & Upgrade Log

## Pass 1 — Baseline Verification & Verified Makepad (`rev 506ec051`) Capabilities

**Branch / HEAD inspected:** `codex/quality-overnight` @ `0ea2492`
**Asset Check (`python apps/mobile/scripts/check-assets.py`):** Passed (17 resources, 600 unique live UI IDs, 0 inline colors, 0 workspace-inherited fields).

### Verified Makepad API Patterns for Next Implementation
1. **`PortalList` Virtualization (replaces 120+ static widgets in `apps/mobile/src/ui.rs`)**
   - DSL config: `scan: [@Row, @HeroPoster, @SectionHeader]`, `scroll_bar: ScrollBar{}`, `drag_scrolling: true`.
   - Rust `draw_walk`: `list.set_item_range(cx, 0, count)` -> `while let Some(item_id) = list.next_visible_item(cx)` -> `let item = list.item(cx, item_id, template_id);` -> `item.draw_all(cx, &mut Scope::empty());`.
2. **Display & Mono Font Bundling (`apps/mobile/src/main.rs` + `script_mod!`)**
   - Currently `app_main!(App, font_set: System)` falls back to Android system Roboto because `apps/mobile/resources/` has 0 `.ttf`/`.otf` files (`check-assets.py` confirmed).
   - `draw_text.text_style.font_family` (`FontFamilyId`) in Splash DSL supports bundled `.ttf` via `crate_resource("self:resources/...")`. Note: never use legacy `dep("crate://...")` (`check-assets.py` rejects it).
3. **Shader & GPU Mascot Invariants (`apps/mobile/src/mascot.rs`, `kicks_fx.rs`)**
   - `#[derive(Script, ScriptHook)] #[repr(C)]`: every `#[rust]` field MUST precede `#[deref] draw_super: DrawQuad` and every `#[live]` GPU field MUST follow it (`DrawVars::as_slice()`).
   - Moving from `360x360` 3x3 sprite atlases to layered zone kinematics (`head/headphones`, `torso/jacket`, `legs/sneakers`, `ground spotlight`) with independent spring lag and continuous 2.5D parallax removes sprite popping and sticker vibes while keeping zero-FBO 60/120fps scroll performance.
4. **Native Gallery & Transitions**
   - Makepad natively ships `PageFlip` (`active_page`, `lazy_init`), `ImageBlend` (`image_a`, `image_b`), and `Animator` `Loop` timelines without requiring FBO window blur passes.

### Pending Overnight Tracks for Next Scheduled Runs
- **Pass 2 (Completed):** Researched Makepad 2.0 `ImageBlend` / `PageFlip`, `DrawQuad` Splash shader invariants (`clamp(vec3, vec3, vec3)`, `#[repr(C)]` field ordering), and GOAT/Nike SNKRS PDP inspection & drop mechanics. Implemented interactive GOAT/SNKRS `ProductStage` + `ProductThumbRing` GPU shaders in `apps/mobile/src/kicks_fx.rs`, wired `crates/fx::TouchTilt` into live product stage spotlight parallax, added active thumbnail ring highlighting, segmented gallery angle progress bar, dual Footwear Vault (Volt/Mint/Violet) vs. Editorial Apparel (Crimson Signal) studio palettes, 3-tile product spec strip (`EDITION` / `STATUS` / `VERIFY`), and `"ADDED ✓"` confirmation shockwave + timed CTA feedback in `product.rs` / `ui.rs` / `app.rs` / `nav.rs`.
- **Pass 3 (Completed):** Researched `Project-Robius/robrix` `PortalList` virtualization (`next_visible_item` + `set_item_range` + `list.item`), Makepad 2.0 `theme.font_*` / `app_main!` typography patterns, and Nike SNKRS/GOAT editorial feed card hierarchy. Shipped `EditorialStage` GPU shader (`apps/mobile/src/kicks_fx.rs`) behind HOPE (`home_mascot_screen`) and Reality (`reality_mascot_art`) with touch-reactive spotlight, grounded stage ring, and boop shockwave pulses (`events.rs`, `nav.rs`), upgraded `featured_product_showcase` on Home into a Flagship Drop spotlight card (`featured_product_name`, `featured_product_price`, `featured_product_stock`, whole-card tap routing in `catalogue.rs`), and added Liquid Glass specular dome + crimson/glass rim SDF shading to `CatalogueCard` (`apps/mobile/src/ui.rs`).
- **Pass 4:** Refactor `shop_screen` (`catalogue_row_1..32`) and `shoes_screen` (`shoes_row_1..16`) onto virtualized `PortalList` (`set_item_range` + `next_visible_item` + `list.item`) to cut startup widget count.
- **Pass 5:** Bundle open-source Display & Mono `.ttf` typography in `apps/mobile/resources/` via `crate_resource("self:resources/...")` + `draw_text.text_style.font_family` once verified against Makepad `rev 506ec051` font loader, and inspect Figma (`cmw5YTcIIYT3poewDAyDXt`) screenshots.
