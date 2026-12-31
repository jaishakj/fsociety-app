#!/usr/bin/env python3
"""Check mobile resources, UI IDs, inline colors, and wrapper manifest constraints."""

from pathlib import Path
from collections import Counter
import re
import sys


ROOT = Path(__file__).resolve().parents[3]
SOURCE_ROOT = ROOT / "apps" / "mobile" / "src"
RESOURCE_ROOT = ROOT / "apps" / "mobile" / "resources"
MOBILE_MANIFEST = ROOT / "apps" / "mobile" / "Cargo.toml"


def main() -> int:
    source_files = sorted(SOURCE_ROOT.rglob("*.rs"))
    source = "\n".join(path.read_text(encoding="utf-8") for path in source_files)
    references = sorted(set(re.findall(r'crate_resource\("self:resources/([^\"]+)"\)', source)))
    stale = re.findall(r'(?:dep\("crate://self/(?:assets|resources)/[^\"]+"\)|crate_resource\("self:assets/[^\"]+"\))', source)
    raw_colors = []
    for path in source_files:
        for line_number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
            for color in re.findall(r"#x[0-9a-fA-F]{6,8}\b", line):
                raw_colors.append(f"{path.relative_to(ROOT)}:{line_number}: {color}")
    missing = [name for name in references if not (RESOURCE_ROOT / name).is_file()]
    # Makepad permits nested widgets on one line (for example
    # `frame := View{ child := Image{...}}`), so do not anchor this at line
    # starts. The negative lookbehind avoids matching an identifier suffix.
    # Custom DSL widgets (for example PrimaryButton and ChipButton) are also
    # valid live-ID assignments; all Makepad widget constructors are PascalCase.
    ids = re.findall(r"(?<![\w])([A-Za-z_]\w*)\s*:=\s*[A-Z][A-Za-z0-9_]*\b", source)
    duplicate_ids = sorted(name for name, count in Counter(ids).items() if count > 1)
    referenced_ids = set(re.findall(r"ids!\((\w+)\)", source))
    unassigned_ids = sorted(referenced_ids - set(ids))
    ui_source = (SOURCE_ROOT / "ui.rs").read_text(encoding="utf-8")
    imported_widgets = set(re.findall(r"(?m)^\s*use\s+mod\.widgets\.([A-Z]\w*)\b", ui_source))
    custom_widgets = [
        w
        for w in (
            "KicksStage",
            "KicksSpotlight",
            "ProductStage",
            "ProductThumbRing",
            "EditorialStage",
            "VaultProgressBar",
            "LiveMascot",
            "FloatingDock",
            "ScrimQuad",
            "SheetSurface",
            "ShopGridPortal",
            "CategoryStripPortal",
            "BagPortal",
            "WishlistPortal",
            "ShoesGridPortal",
            "RealityTopicsPortal",
            "RealityConceptsPortal",
            "MotionSwitch",
            "SegmentedControl",
            "WaterDropGlass",
        )
        if re.search(rf"\b{w}\s*\{{", ui_source)
    ]
    missing_widget_imports = [w for w in custom_widgets if w not in imported_widgets]
    manifest = MOBILE_MANIFEST.read_text(encoding="utf-8")
    workspace_inheritance = re.findall(
        r"(?m)^\s*[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)?\s*=\s*(?:true|\{[^}\n]*\bworkspace\s*=\s*true)",
        manifest,
    )

    # Guard against regression of fixed-slot caps sizing user lists.
    # Documented design-preview constants (horizontal rails with full-list routes)
    # are allowlisted explicitly by name.
    allowlisted_preview_consts = {
        "HOME_CATEGORY_PREVIEW_COUNT",
        "HOME_RECENT_PREVIEW_COUNT",
        "SHOES_DROP_PREVIEW_COUNT",
    }
    forbidden_slot_patterns = [
        (r"\b[A-Z0-9_]*_SLOTS\b", "fixed *_SLOTS constant"),
        (r"\bCATALOGUE_CAPACITY\b", "CATALOGUE_CAPACITY constant"),
        (r"\bbag_remove_button_ids\b", "fixed bag_remove_button_ids array"),
        (r"\bwishlist_open_button_ids\b", "fixed wishlist_open_button_ids array"),
        (r"\breality_topic_page\b", "Reality topic pagination state"),
        (r"\btopics_(?:previous|next)_button\b", "Reality topic prev/next pagination"),
        (r"\bconcepts_(?:previous|next)_button\b", "Reality concept prev/next pagination"),
        (r"\[&'static\s*\[LiveId\];\s*[A-Z0-9_]+\]", "fixed-size LiveId path array"),
        (
            r"\b(?:bag_item_row|wishlist_item_row|catalogue_card|catalogue_row|shoes_card|shoes_row|reality_topic_button|concept_button|category_button)_\d+\b",
            "numbered fixed-slot user-list widget id",
        ),
    ]
    fixed_slot_hits = []
    for path in source_files:
        rel = path.relative_to(ROOT)
        for line_number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
            stripped = line.lstrip()
            if stripped.startswith("//"):
                continue
            if any(name in line for name in allowlisted_preview_consts):
                continue
            for pattern, label in forbidden_slot_patterns:
                for match in re.finditer(pattern, line):
                    fixed_slot_hits.append(f"{rel}:{line_number}: {label} ({match.group(0)})")

    # Guard against permanent ban regression: full-screen backdrop capture
    # symbols must never appear in non-comment code under apps/mobile/src.
    forbidden_backdrop_patterns = [
        (r"\bGaussRoundedView\b", "banned GaussRoundedView backdrop capture"),
        (r"\bGaussStack\b", "banned GaussStack backdrop capture"),
        (r"\bscene_texture\b", "banned scene_texture sampling"),
    ]
    backdrop_hits = []
    for path in source_files:
        rel = path.relative_to(ROOT)
        text = path.read_text(encoding="utf-8")
        # Strip block comments while preserving line numbers.
        stripped_text = re.sub(
            r"/\*.*?\*/",
            lambda m: "\n" * m.group(0).count("\n"),
            text,
            flags=re.DOTALL,
        )
        for line_number, line in enumerate(stripped_text.splitlines(), start=1):
            code = line.split("//", 1)[0]
            if not code.strip():
                continue
            for pattern, label in forbidden_backdrop_patterns:
                for match in re.finditer(pattern, code):
                    backdrop_hits.append(f"{rel}:{line_number}: {label} ({match.group(0)})")

    if stale:
        print("Use crate_resource(\"self:resources/…\") for bundled Makepad images:", file=sys.stderr)
        for name in stale:
            print(f"  {name}", file=sys.stderr)
    if raw_colors:
        print("Use fsociety-theme tokens instead of inline Makepad colors:", file=sys.stderr)
        for color in raw_colors:
            print(f"  {color}", file=sys.stderr)
    if missing:
        print("Referenced Makepad resources are missing:", file=sys.stderr)
        for name in missing:
            print(f"  apps/mobile/resources/{name}", file=sys.stderr)
    if duplicate_ids:
        print("Duplicate live UI ids found:", file=sys.stderr)
        for name in duplicate_ids:
            print(f"  {name}", file=sys.stderr)
    if unassigned_ids:
        print("Referenced live UI ids have no assignment:", file=sys.stderr)
        for name in unassigned_ids:
            print(f"  {name}", file=sys.stderr)
    if missing_widget_imports:
        print("Custom widgets used in ui.rs must be imported with `use mod.widgets.<Name>`:", file=sys.stderr)
        for name in missing_widget_imports:
            print(f"  use mod.widgets.{name}", file=sys.stderr)
    if workspace_inheritance:
        print(
            "Avoid workspace-inherited fields in apps/mobile/Cargo.toml: "
            "Makepad's generated Android wrapper has its own workspace manifest.",
            file=sys.stderr,
        )
        for field in workspace_inheritance:
            print(f"  {field.strip()}", file=sys.stderr)
    if fixed_slot_hits:
        print("Forbidden fixed-slot caps detected in apps/mobile/src:", file=sys.stderr)
        for hit in fixed_slot_hits:
            print(f"  {hit}", file=sys.stderr)
    if backdrop_hits:
        print("Forbidden backdrop-capture symbols detected in apps/mobile/src:", file=sys.stderr)
        for hit in backdrop_hits:
            print(f"  {hit}", file=sys.stderr)
    if (
        stale
        or raw_colors
        or missing
        or duplicate_ids
        or unassigned_ids
        or missing_widget_imports
        or workspace_inheritance
        or fixed_slot_hits
        or backdrop_hits
    ):
        return 1

    print(
        f"Validated {len(references)} Makepad resources, {len(ids)} unique live UI ids, "
        "no inline colors, no fixed-slot caps, no backdrop-capture symbols, "
        "and no workspace-inherited mobile manifest fields:"
    )
    for name in references:
        print(f"  apps/mobile/resources/{name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
