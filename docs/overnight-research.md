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
- **Pass 3:** Audit `PortalList` virtualization (`set_item_range` + `next_visible_item` + `list.item`) to replace static `catalogue_row_1..32` / `shoes_row_1..16` slots in `apps/mobile/src/ui.rs` and reduce startup widget count.
- **Pass 4:** Bundle open-source Display & Mono `.ttf` typography in `apps/mobile/resources/` via `crate_resource("self:resources/...")` + `draw_text.text_style.font_family` once verified against Makepad `rev 506ec051` font loader.
- **Pass 5:** Draft concrete diffs or interactive Figma prototypes in `cmw5YTcIIYT3poewDAyDXt` with `get_screenshot` visual inspection before applying to Rust.
