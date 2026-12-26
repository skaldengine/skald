"""Builds the website into site/dist: python scripts/site.py [--media DIR] [--out DIR] [--serve [PORT]]

Standard library only. Pages come from docs/en/*.md, the landing page from site/index.html, all pictures from
docs/media/site and the films from docs/media/films. Without the films the page shows the pictures."""

import argparse, html, json, re, shutil, sys
from pathlib import Path

from site_home import landing
from site_markdown import esc, markdown, picture_size

ROOT = Path(__file__).resolve().parent.parent
REPO = "https://github.com/skaldengine/skald"
URL = "https://skaldengine.github.io/skald/"
DOWNLOAD = f"{REPO}/releases/download/v0.3.0/skald-0.3.0-windows-x86_64.zip"
DRAFTS = {"editor-commands"}
NAV = [
    ("Begin", [
        "getting-started", "first-game-editor", "kinds-of-games", "examples", "first-place", "first-3d-game",
        "first-character",
        "first-story-game", "first-online-game", "first-screen", "agents", "game-by-commands", "seeing", "cli",
        "from-unity", "from-unreal", "from-godot",
    ]),
    ("Make a game", [
        "building-blocks", "cookbook", "editor", "objects", "scene-format", "2d", "land", "lights", "picture",
        "effects", "scripting", "completion", "debugging", "physics", "sound", "materials", "models", "first-shader",
        "shaders", "transparency", "importing", "free-assets", "weather", "cutscenes", "packages", "settings",
        "testing", "playtest", "shipping", "browser",
    ]),
    ("Bring it to life", [
        "ai", "squads", "simulation", "factories", "traversal", "own-characters", "animation", "motion", "moves",
        "beasts", "riding", "faces", "hair", "bosses", "companions", "villages", "residents", "making-sounds",
    ]),
    ("Competitive games", ["weapons", "abilities", "matches"]),
    ("Drive", ["cars", "racing", "traffic", "planes"]),
    ("Tell a story", ["dialogue", "quests", "texts", "ui", "screens", "saving"]),
    ("Play together", ["networking", "worlds", "your-own-server"]),
    ("Understand", [
        "troubleshooting", "architecture", "performance", "upscaling", "calm", "graphics-cards", "limitations",
        "glossary", "upgrade-to-0-3", "changed-names",
    ]),
    ("Examples", ["demos"]),
]

def between(text, name):
    m = re.search(rf"<!-- {name} -->(.*?)(?:<!-- /{name} -->|\Z)", text, re.S)
    return m[1].strip() if m else ""


def fill(t, **v):
    return re.sub(r"\{\{(\w+)\}\}", lambda m: v[m[1]], t)


def build(out, media):
    site, docs = ROOT / "site", ROOT / "docs/en"
    logo = (site / "logo.svg").read_text("utf8").replace("#F4EFE6", "currentColor")
    logo = logo.replace("<svg ", '<svg width="726" height="256" aria-hidden="true" ')
    if out.exists():
        shutil.rmtree(out)
    (out / "docs").mkdir(parents=True)
    (out / "media/site").mkdir(parents=True)
    pages = ["style.css", "home.css", "site.js", "home.js", "llms.txt"]
    for d in ["fonts", "icon.svg", "logo.svg", "raven.svg", *pages]:
        (shutil.copytree if (site / d).is_dir() else shutil.copy)(site / d, out / d)
    order = [p for _, g in NAV for p in g]
    have = {p.stem for p in docs.glob("*.md")} - DRAFTS
    assert have == set(order), f"NAV and docs/en differ: {have ^ set(order)}"

    def link(u):
        if re.match(r"\w+:|#", u):
            return u
        f, _, a = u.partition("#")
        p = (docs / f).resolve()
        if p.parent == docs and p.suffix == ".md":
            return p.stem + ".html" + (f"#{a}" if a else "")
        assert p.exists(), f"link to a missing file: {u}"
        if p.parent == ROOT / "docs/media/site":
            shutil.copy(p, out / "media/site")
            return f"../media/site/{p.name}"
        return f"{REPO}/blob/main/{p.relative_to(ROOT).as_posix()}" + (f"#{a}" if a else "")

    def sized(m):
        w, h = picture_size(ROOT / "docs" / m[1])
        return f'<a href="../{m[1]}"><img src="../{m[1]}" width="{w}" height="{h}"{m[2]}></a>'

    pages = {n: markdown((docs / f"{n}.md").read_text("utf8"), link) for n in order}
    shown = r'<img src="\.\./(media/[\w./-]+)"([^>]*)>'
    pages = {n: (re.sub(shown, sized, b), h) for n, (b, h) in pages.items()}
    title = {n: h[0][2] for n, (_, h) in pages.items()}
    readme = (ROOT / "README.md").read_text("utf8")
    license = markdown(between(readme, "LICENSE"), lambda u: u if ":" in u else f"{REPO}/blob/main/{u}")[0]

    index = [
        [f"{n}.html" + (f"#{a}" if lv > 1 else ""), title[n], "" if lv == 1 else t, re.sub(r"\s+", " ", x).strip()]
        for n in order
        for lv, a, t, x in pages[n][1]
    ]
    found = json.dumps(index, ensure_ascii=False, separators=(",", ":"))
    (out / "docs/search.json").write_text(found, "utf8")
    (out / "docs/search.js").write_text(f"window.skaldSearch={found}", "utf8")

    doc = (site / "docs.html").read_text("utf8")
    for k, n in enumerate(order):
        body, heads = pages[n]
        nav = "".join(
            f"<details{' open' if n in ps else ''}><summary>{g}</summary><ul>"
            + "".join(
                f'<li><a href="{p}.html"' + (' aria-current="page"' if p == n else "") + f">{esc(title[p])}</a></li>"
                for p in ps
            )
            + "</ul></details>"
            for g, ps in NAV
        )
        toc = "".join(f'<li class="l{lv}"><a href="#{a}">{esc(t)}</a></li>' for lv, a, t, _ in heads if lv in (2, 3))
        turn = ""
        if k:
            turn += f'<a rel="prev" href="{order[k - 1]}.html"><span>Previous</span> {esc(title[order[k - 1]])}</a>'
        if k + 1 < len(order):
            turn += f'<a rel="next" href="{order[k + 1]}.html"><span>Next</span> {esc(title[order[k + 1]])}</a>'
        about = re.search(r"(?<!<blockquote>)<p>(.*?)</p>", body, re.S)
        about = html.unescape(re.sub(r"<[^>]+>", "", about[1]))[:200]
        (out / f"docs/{n}.html").write_text(
            fill(
                doc,
                title=esc(title[n]),
                about=esc(about),
                nav=nav,
                toc=toc,
                body=body,
                turn=turn,
                name=n,
                logo=logo,
                repo=REPO,
                url=URL,
            ),
            "utf8",
        )
    first = (
        '<!doctype html><html lang="en"><meta charset="utf-8"><title>Skald documentation</title>'
        f'<meta http-equiv="refresh" content="0; url={order[0]}.html">'
        f'<a href="{order[0]}.html">Documentation</a></html>'
    )
    (out / "docs/index.html").write_text(first, "utf8")

    page = landing((site / "index.html").read_text("utf8"), media)
    page = fill(page, logo=logo, download=DOWNLOAD, license=license, repo=REPO, url=URL)
    (out / "index.html").write_text(page, "utf8")
    for file in sorted(set(re.findall(r"media/[\w./-]+", page))):
        (out / file).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(media / file.removeprefix("media/"), out / file)
    (out / "404.html").write_text(fill((site / "404.html").read_text("utf8"), logo=logo, url=URL), "utf8")
    (out / ".nojekyll").touch()
    n = [p for p in out.rglob("*") if p.is_file()]
    print(
        f"{len(order)} pages, {len(index)} search entries, {len(n)} files, "
        f"{sum(p.stat().st_size for p in n) / 1e6:.1f} MB in {out}"
    )


def check(out):
    """Every local link, picture and anchor has to exist. No page may load anything from another server."""
    bad, ids, refs = [], {}, []
    for p in out.rglob("*.html"):
        t = p.read_text("utf8")
        found = re.findall(r'\sid="([^"]+)"', t)
        ids[p] = set(found)
        bad += [f"{p.name}: id used twice: {i}" for i in ids[p] if found.count(i) > 1]
        bad += [
            f"{p.name}: loads from another server: {u}"
            for u in re.findall(r'<(?:script|img|video|source|iframe)[^>]*\s(?:src|poster)="(https?:[^"]+)"', t)
        ]
        bad += [f"{p.name}: unfilled placeholder {u}" for u in re.findall(r"\{\{[^}]*\}\}", t)]
        refs += [(p, html.unescape(u)) for u in re.findall(r'\s(?:href|src|poster)="([^"]*)"', t)]
    for p in out.rglob("*.css"):
        refs += [(p, u) for u in re.findall(r'url\("?([^")]+)"?\)', p.read_text("utf8"))]
    for p, u in refs:
        if u.startswith(URL):
            f, _, a = u[len(URL) :].partition("#")
            to = out / f
        elif re.match(r"\w+:", u):
            continue
        else:
            f, _, a = u.partition("#")
            to = (p.parent / f).resolve() if f else p
        to = to / "index.html" if to.is_dir() else to
        if not to.exists():
            bad.append(f"{p.name}: missing {u}")
        elif a and a not in ids.get(to, set()):
            bad.append(f"{p.name}: no anchor {u}")
    print(f"{len(refs)} links checked, {len(bad)} broken")
    [print("  " + b) for b in bad]
    return not bad


if __name__ == "__main__":
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--media", type=Path, default=ROOT / "docs/media")
    a.add_argument("--out", type=Path, default=ROOT / "site/dist")
    a.add_argument("--serve", type=int, nargs="?", const=8000)
    o = a.parse_args()
    out = o.out.resolve()
    build(out, o.media.resolve())
    if not check(out):
        sys.exit(1)
    if o.serve:
        import functools, http.server

        print(f"http://127.0.0.1:{o.serve}/")
        http.server.ThreadingHTTPServer(
            ("127.0.0.1", o.serve), functools.partial(http.server.SimpleHTTPRequestHandler, directory=out)
        ).serve_forever()
