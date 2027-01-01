#!/usr/bin/env python3
"""Build the website into site/out.

The home page is site/index.html. A comment such as `<!-- include: FILE:ANCHOR -->` is replaced
with the text between the `ANCHOR` lines of that file, or the whole file if it names no anchor, and `<!-- include: NAME.svg -->` with a
diagram from recursa/assets. `<!-- version -->` is replaced with the version in recursa/Cargo.toml,
which is also added to the title of the documentation pages. site/404.html is the page for an address that does not exist. The other
pages are the mdBook in site/docs, built into out/docs. The build fails if an internal link or anchor
is broken.

Usage: site/build.py    (needs mdbook on the PATH)
"""

import html
import re
import shutil
import subprocess
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit

SITE = Path(__file__).resolve().parent
ROOT = SITE.parent
ASSETS = ROOT / "recursa" / "assets"
OUT = SITE / "out"
# The path of the site on https://recursa-rs.dev.
BASE = "/"


def include(match):
    """Returns the page text for one include comment."""
    name, _, anchor = match[1].partition(":")
    if name.endswith(".svg"):
        # The page styles the diagram, so its own style sheet and grid background go.
        svg = re.sub(r"<style.*?</style>", "", (ASSETS / name).read_text(), flags=re.S)
        return re.sub(r' style="[^"]*"', "", svg, count=1).strip()
    text = (ROOT / name).read_text()
    if not anchor:
        return html.escape(text.strip(), quote=False)
    found = re.search(rf"^(?:// )?ANCHOR: {anchor}\n(.*?)^(?:// )?ANCHOR_END: {anchor}\n", text, re.S | re.M)
    if not found:
        raise SystemExit(f"error: {name} has no anchor {anchor}")
    return html.escape(found[1].strip(), quote=False)


def crate_version():
    """Returns the version of the recursa crate."""
    found = re.search(r'^version = "([^"]+)"$', (ROOT / "recursa" / "Cargo.toml").read_text(), re.M)
    if not found:
        raise SystemExit("error: recursa/Cargo.toml has no version")
    return found[1]


def link_title(version):
    """Links the book's title on each page to the home page, and adds the version."""
    title = '<h1 class="menu-title">Recursa</h1>'
    link = f'<h1 class="menu-title"><a href="{BASE}">Recursa</a> '
    link += f'<a class="version" href="{BASE}docs/changelog.html" aria-label="Version {version}, changelog">v{version}</a></h1>'
    for path in (OUT / "docs").rglob("*.html"):
        text = path.read_text()
        if title in text:
            path.write_text(text.replace(title, link))
        elif 'class="menu-title"' in text:
            raise SystemExit(f"error: {path} has a title that the build can't link")


class Page(HTMLParser):
    """Collects the anchors and the links of one page."""

    def __init__(self, path):
        super().__init__()
        self.ids, self.links = set(), set()
        self.feed(path.read_text())

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name == "id":
                self.ids.add(value)
            elif name in ("href", "src") and value:
                self.links.add(value)


def check_links():
    """Stops the build if a page links to a page, file or anchor that isn't in the site."""
    pages = {path: Page(path) for path in OUT.rglob("*.html")}
    broken = []
    for path, page in pages.items():
        for link in page.links:
            url = urlsplit(link)
            if url.scheme or url.netloc:
                continue
            name = unquote(url.path)
            if name.startswith(BASE):
                target = OUT / name.removeprefix(BASE)
            else:
                target = path.parent / name if name else path
            target = target.resolve()
            if target.is_dir():
                target /= "index.html"
            anchor = unquote(url.fragment)
            if not target.is_file() or (anchor and target in pages and anchor not in pages[target].ids):
                broken.append(f"error: {path.relative_to(OUT)} has a broken link to {link}")
    if broken:
        raise SystemExit("\n".join(sorted(broken)))
    print(f"checked the links of {len(pages)} pages")


def main():
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir()
    version = crate_version()
    page = (SITE / "index.html").read_text().replace("<!-- version -->", version)
    (OUT / "index.html").write_text(re.sub(r"<!-- include: (\S+) -->", include, page))
    shutil.copy(SITE / "404.html", OUT)
    shutil.copytree(ASSETS, OUT / "assets")

    # mdBook takes the page icon from the theme directory; Git ignores this copy.
    shutil.copy(ASSETS / "logo.svg", SITE / "docs" / "theme" / "favicon.svg")
    subprocess.run(["mdbook", "build", SITE / "docs", "--dest-dir", OUT / "docs"], check=True)
    shutil.copytree(ASSETS, OUT / "docs" / "assets")
    for name in ("pipeline.svg", "conflict.svg"):
        shutil.copy(SITE / "docs" / name, OUT / "docs" / "assets")
    (OUT / ".nojekyll").touch()
    link_title(version)
    check_links()


if __name__ == "__main__":
    main()
