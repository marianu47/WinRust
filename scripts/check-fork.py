#!/usr/bin/env python3
"""Checks what FORK.md promises, so that a merge from upstream cannot quietly undo it: nothing uploads screenshots, the bar
starts without administrator rights, and upstream's updates stay off. It reads the source only; it cannot prove that no
other code sends data.

    python -X utf8 scripts/check-fork.py [folder]
"""
import re
import sys
from pathlib import Path

SKIP = {".git", "target", "payload"}
# The host and the module of upstream's uploader, and the ways to send a file with curl.exe.
UPLOAD = re.compile(r'catbox\.moe|\bshotup\b|"(?:-F|--form|--form-string|-T|--upload-file|--data-binary)"|multipart/form-data', re.I)


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8", errors="replace") if path.is_file() else ""


def code(text: str) -> str:
    """The text without // comments, which may name what they warn about; `://` in an address stays."""
    return re.sub(r"(?<!:)//[^\n]*", "", text)


def uploads(root: Path) -> list[str]:
    found = []
    for path in sorted(root.rglob("*.rs")):
        rel = path.relative_to(root)
        if SKIP.isdisjoint(rel.parts):
            lines = code(read(path)).split("\n")
            found += [f"{rel.as_posix()}:{n}: looks like an upload: {m[0]}" for n, line in enumerate(lines, 1) if (m := UPLOAD.search(line))]
    return found


def elevated_bar(root: Path) -> list[str]:
    bar = code(read(root / "src/install/topbar.rs"))
    task = re.search(r"fn logon_task\(.*?\n}", code(read(root / "src/install/session.rs")), re.S)
    found = []
    if 'logon_task("topbar"' not in bar or re.search(r'user_task\(\s*"topbar"', bar):
        found.append('src/install/topbar.rs: the bar must be started by logon_task("topbar", ...), which has normal rights')
    if not task or not re.search(r'user_task\(name, exe, "", false,', task[0]):
        found.append("src/install/session.rs: logon_task must register its task with highest = false")
    return found


def upstream_updates(root: Path) -> list[str]:
    path = "common/src/install/updates.rs"
    ok = re.search(r"const TAKES_UPSTREAM: bool = false;", code(read(root / path)))
    return [] if ok else [f"{path}: TAKES_UPSTREAM must be false"]


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
    found = uploads(root) + elevated_bar(root) + upstream_updates(root)
    for line in found:
        print(f"::error::{line}")
    print(f"check-fork: {len(found)} problem(s)" if found else "check-fork: ok")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
