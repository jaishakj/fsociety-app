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
- **Pass 2:** Inspect `Project-Robius/robrix`, `moxin-org/Moxin-Studio`, and `Project-Robius-China/makepad-component` shader & `PortalList` files via Context7/web search for production mobile responsive & card elevation patterns.
- **Pass 3:** Design the multi-layer 2.5D/3D zone-rigged `LiveMascot` shader + higher-res parted/foreground sneaker layers for Kaiyo, HOPE, and Reality.
- **Pass 4:** Prototype `product_screen` interactive gallery (`PageFlip` + hotspot specs + `crates/fx` Hold-to-Add fill track).
- **Pass 5:** Draft concrete diffs or interactive Figma prototypes in `cmw5YTcIIYT3poewDAyDXt` with `get_screenshot` visual inspection before applying to Rust.
