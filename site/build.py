#!/usr/bin/env python3
"""Build the website into site/out.

The home page is site/index.html. A comment such as `<!-- include: FILE:ANCHOR -->` is replaced
with the code between the `ANCHOR` comments of that file, and `<!-- include: NAME.svg -->` with a
diagram from recursa/assets. The other pages are the mdBook in site/docs, built into out/docs.

Usage: site/build.py    (needs mdbook on the PATH)
"""

import html
import re
import shutil
import subprocess
from pathlib import Path

SITE = Path(__file__).resolve().parent
ROOT = SITE.parent
ASSETS = ROOT / "recursa" / "assets"
OUT = SITE / "out"


def include(match):
    """Returns the page text for one include comment."""
    name, _, anchor = match[1].partition(":")
    if name.endswith(".svg"):
        # The page styles the diagram, so its own style sheet and grid background go.
        svg = re.sub(r"<style.*?</style>", "", (ASSETS / name).read_text(), flags=re.S)
        return re.sub(r' style="[^"]*"', "", svg, count=1).strip()
    text = (ROOT / name).read_text()
    found = re.search(rf"// ANCHOR: {anchor}\n(.*?)// ANCHOR_END: {anchor}\n", text, re.S)
    if not found:
        raise SystemExit(f"error: {name} has no anchor {anchor}")
    return html.escape(found[1].strip(), quote=False)


def main():
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir()
    page = (SITE / "index.html").read_text()
    (OUT / "index.html").write_text(re.sub(r"<!-- include: (\S+) -->", include, page))
    shutil.copytree(ASSETS, OUT / "assets")

    # mdBook takes the page icon from the theme directory; Git ignores this copy.
    shutil.copy(ASSETS / "logo.svg", SITE / "docs" / "theme" / "favicon.svg")
    subprocess.run(["mdbook", "build", SITE / "docs", "--dest-dir", OUT / "docs"], check=True)
    shutil.copytree(ASSETS, OUT / "docs" / "assets")
    shutil.copy(SITE / "docs" / "pipeline.svg", OUT / "docs" / "assets")
    (OUT / ".nojekyll").touch()


if __name__ == "__main__":
    main()
