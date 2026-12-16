#!/usr/bin/env python3
"""Check local Markdown links and the docs index without network access.

Checks inline links and HTML href/src targets in repository-owned guides. It
intentionally does not validate anchors, external URLs, reference-style links,
or Markdown embedded in fenced code blocks.
"""
import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
FENCES = re.compile(r"(?ms)^\s*```[^\n]*\n.*?^\s*```[^\n]*(?:\n|$)")
LINKS = re.compile(r"\]\(([^)\s]+)(?:\s+[^)]*)?\)|(?:href|src)=[\"']([^\"']+)[\"']")


def targets(text):
    """Return inline destinations, excluding fenced examples."""
    return [markdown or html for markdown, html in LINKS.findall(FENCES.sub("", text))]


def check():
    guides = sorted((ROOT / "docs").glob("*.md"))
    documents = [ROOT / name for name in ("README.md", "CONTRIBUTING.md", "SECURITY.md", "SUPPORT.md")]
    errors = []
    for document in documents + guides:
        for target in targets(document.read_text(encoding="utf-8")):
            url = urlsplit(target)
            if url.scheme or url.netloc or not url.path:
                continue
            destination = (document.parent / unquote(url.path)).resolve()
            if not destination.exists():
                errors.append(f"{document.relative_to(ROOT)}: missing {target}")
    index = ROOT / "docs" / "README.md"
    indexed = {(index.parent / unquote(urlsplit(t).path)).resolve() for t in targets(index.read_text(encoding="utf-8")) if not urlsplit(t).scheme}
    for guide in guides:
        if guide != index and guide.resolve() not in indexed:
            errors.append(f"docs/README.md: missing index entry for {guide.name}")
    return errors


if __name__ == "__main__":
    problems = check()
    if problems:
        print("\n".join(problems), file=sys.stderr)
        sys.exit(1)
    print("Local Markdown links and documentation index: OK")
