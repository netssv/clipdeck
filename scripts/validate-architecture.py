#!/usr/bin/env python3
"""Validate ClipDeck module line limits and architecture graph paths."""
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAX_LINES = 200
MAX_MEMORY_LINES = 50


def main() -> int:
    arch = json.loads((ROOT / "docs/agent-architecture.json").read_text())
    errors = []

    for mod in arch["modules"]:
        p = ROOT / mod["path"]
        if not p.exists():
            errors.append(f"Missing module: {mod['path']}")

    for p in ROOT.rglob("*"):
        if any(part in {"target", ".git"} for part in p.parts):
            continue
        if p.suffix in {".rs", ".py", ".md"} and p.is_file():
            count = len(p.read_text(encoding="utf-8").splitlines())
            limit = MAX_MEMORY_LINES if p.name == "SESSION_MEMORY.md" else MAX_LINES
            if count > limit:
                errors.append(f"{p.relative_to(ROOT)}: {count} lines > {limit}")

    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("architecture OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
