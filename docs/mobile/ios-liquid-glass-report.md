# iOS-Quality Water-Drop Liquid Glass & Controls — Verification Notes

Date: 2026-12-29  
Pinned Makepad rev: `506ec05105b9adb08d1d21f9879df181b5244ea7` (unforked)

## Backdrop Capture & Shader Findings

1. **Source texture:** Subclassing Makepad's `mod.widgets.GaussRoundedView` in `apps/mobile/src/glass.rs` (`WaterDropGlass`) registers the surface with `Window`'s live `GaussStack` capture pass.
2. **Resolution:** `GaussStack` allocates `scene_texture` at `TextureSize::Auto` (1.0× window pass resolution) and refreshes live on every frame while scrolling.
3. **Zero frost (`GLASS_BLUR = 0.0`):** Our custom `pixel:` shader samples texture slot 0 (`scene_texture`) directly — never the blurred mip pyramid (`mip0`..`mip5`). The flat interior (`depth >= 26.0`) has zero displacement, zero colour split, and zero milky white tint (`GLASS_TINT_ALPHA = 0.0`).
4. **Water-drop tokens (`crates/theme/src/lib.rs`):**
   - `GLASS_REFRACTION = 6.5`
   - `GLASS_EDGE_THICKNESS = 26.0`
   - `GLASS_COLOUR_SPLIT = 0.030`
   - `GLASS_BLUR = 0.0`
   - `GLASS_TINT_ALPHA = 0.0`
   - `GLASS_SATURATION = 1.16`
   - `TOGGLE_ON = Rgb(0x34, 0xc7, 0x59)` (iOS green default; single line to switch accent)
   - `TOGGLE_OFF = Rgb(0x39, 0x39, 0x3d)`
   - `DESTRUCTIVE = Rgb(0xff, 0x45, 0x3a)`
5. **Glass placement:** Dock shell (`refraction_scale = 0.25`), search droplet (`1.0`, grows `1.04×` on press with lift refraction `1.25`), header bar (`0.35`), search input/strips (`0.35`), sticky buy bar (`0.35`), bottom sheet (`0.55`). Product cards, list rows, bag rows, and Reality concept cards stay 100% opaque.
6. **Fallback order:** Reduced Motion toggles `opaque_surface = 1.0` (identical geometry, zero layout shift); `MAKEPAD_NO_GAUSS=1` falls back to `fallback_color` natively. If Realme 8 recordings show live backdrop costing frames during scroll, lower shell `refraction_scale` to `0.0` first (refraction only on the search droplet and dock pill), then solid fallback. Never silently ship frosted.

## Device Verification Status

**Pending owner recording** on Realme 8 (release build, 60Hz, Mali-G52). No smoothness, refraction, or frame-time claim is made from code reading alone.

### Recording Checklist
1. Dock & search droplet over bright scrolling photos (rim bends, flat centre sharp, rainbow fringe strictly in outer 26px edge band, zero frost/milky tint).
2. Dock tap (pill leaps on finger-down with droplet lift) & whole-dock drag + settle + tick haptic.
3. Search droplet press (grows `1.04×` with lifted refraction) vs filled button press (`0.97×` shrink).
4. Settings `51×31` toggle: press-hold stretches thumb from edge being left, 1:1 drag, half-position vs flick velocity release, `VirtualKey` haptic only on change.
5. Grouped Settings layout (17sp labels, left-inset 0.5dp hairlines, zero ON/OFF chips).
6. Bottom sheet drag/release/fling over photos (`26dp` top corners, `36×4dp` grab handle at 25%).
7. Segmented control sliding pill + press stretch in Shop Portal sort and Reality difficulty.
8. Search field fixed `46dp` height, panel motion, keyboard coexistence.
9. Reduced Motion ON: static mascots, zero perpetual ambient loops, solid glass fallback, identical layout.
10. Debug `PerfGraph` (debug APK): Shop fling & Shoes idle/scroll pacing against 16.7ms p95 budget.
