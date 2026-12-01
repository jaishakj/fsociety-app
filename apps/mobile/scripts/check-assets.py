#!/usr/bin/env python3
"""Check that every Makepad crate resource referenced by the mobile UI is bundled."""

from pathlib import Path
from collections import Counter
import re
import sys


ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "apps" / "mobile" / "src" / "main.rs"
RESOURCE_ROOT = ROOT / "apps" / "mobile" / "resources"


def main() -> int:
    source = SOURCE.read_text(encoding="utf-8")
    references = sorted(set(re.findall(r'dep\("crate://self/resources/([^\"]+)"\)', source)))
    stale = re.findall(r'dep\("crate://self/assets/([^\"]+)"\)', source)
    missing = [name for name in references if not (RESOURCE_ROOT / name).is_file()]
    ids = re.findall(r"^\s*(\w+)\s*:=\s*(?:View|Window|Button|Label|Image)", source, re.MULTILINE)
    duplicate_ids = sorted(name for name, count in Counter(ids).items() if count > 1)
    referenced_ids = set(re.findall(r"ids!\((\w+)\)", source))
    unassigned_ids = sorted(referenced_ids - set(ids))

    if stale:
        print("Makepad dependencies must use the bundled resources directory:", file=sys.stderr)
        for name in stale:
            print(f"  crate://self/assets/{name}", file=sys.stderr)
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
    if stale or missing or duplicate_ids or unassigned_ids:
        return 1

    print(f"Validated {len(references)} Makepad resources and {len(ids)} unique live UI ids:")
    for name in references:
        print(f"  apps/mobile/resources/{name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
