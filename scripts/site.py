"""Builds the website into site/dist: python scripts/site.py [--media DIR] [--out DIR] [--serve [PORT]]

Standard library only. Pages come from docs/en/*.md, the landing page from site/index.html, pictures and
videos from docs/media. Missing media are replaced by a plain area, so the site can be built without them."""

import argparse, html, json, re, shutil, struct, sys, tomllib
from pathlib import Path

from site_markdown import esc, highlight, markdown

ROOT = Path(__file__).resolve().parent.parent
REPO = "https://github.com/vibec-studios/skald"
URL = "https://vibec-studios.github.io/skald/"
NAV = [
    ("Begin", [
        "getting-started", "kinds-of-games", "first-place", "first-3d-game", "first-character", "first-story-game",
        "first-online-game", "agents", "seeing", "cli", "from-unity", "from-unreal", "from-godot",
    ]),
    ("Make a game", [
        "building-blocks", "cookbook", "editor", "scene-format", "2d", "land", "lights", "picture", "effects",
        "scripting", "physics", "sound", "materials", "models", "first-shader", "shaders", "transparency", "importing",
        "weather", "cutscenes", "packages", "settings", "testing", "playtest", "shipping",
    ]),
    ("Bring it to life", [
        "ai", "squads", "simulation", "factories", "traversal", "own-characters", "animation", "motion", "moves",
        "beasts", "riding", "faces", "hair", "bosses", "companions", "villages", "residents", "making-sounds",
    ]),
    ("Competitive games", ["weapons", "abilities", "matches"]),
    ("Drive", ["cars", "racing", "racing-game", "traffic", "planes"]),
    ("Tell a story", ["dialogue", "quests", "texts", "ui", "saving"]),
    ("Play together", ["networking", "worlds", "your-own-server"]),
    ("Understand", [
        "troubleshooting", "architecture", "performance", "upscaling", "calm", "graphics-cards", "limitations",
        "glossary",
    ]),
    ("Examples", ["demos"]),
]

# The starters that come first on the landing page
FIRST = ["racing", "metroidvania", "story", "rhythm", "platformer2d", "football", "arena", "topdown2d", "cards", "town"]


# ---- Media
def jpeg_size(p):
    d, i = p.read_bytes(), 2
    while i < len(d):
        kind, n = d[i + 1], struct.unpack(">H", d[i + 2 : i + 4])[0]
        if 0xC0 <= kind <= 0xCF and kind not in (0xC4, 0xC8, 0xCC):
            h, w = struct.unpack(">HH", d[i + 5 : i + 9])
            return w, h
        i += 2 + n
    raise ValueError(p)


def picture(media, name, alt, eager=False):
    p = media / name
    if not p.exists():
        return '<div class="nothing"></div>'
    w, h = jpeg_size(p)
    return f'<img src="media/{name}" width="{w}" height="{h}" alt="{esc(alt)}" ' + (
        'fetchpriority="high">' if eager else 'loading="lazy" decoding="async">'
    )


def starters(media):
    """What `skald new --kind` offers, with pictures of the games: buttons, their number, the text of the first"""
    files = (ROOT / "crates/skald-start/games").glob("*/kind.toml")
    kinds = {p.parent.name: tomllib.loads(p.read_text("utf8")) for p in files}
    order = sorted(kinds, key=lambda k: (k == "empty", k not in FIRST, FIRST.index(k) if k in FIRST else 0, k))
    row, first = [], ""
    for n, k in enumerate(order):
        about = esc(kinds[k]["about"][0].upper() + kinds[k]["about"][1:] + ".")
        first = first or about
        inside = f'{picture(media, f"kinds/{k}.jpg", "")}<b>{esc(kinds[k]["title"])}</b>'
        row.append(
            f'    <label><input type="radio" name="start" value="{k}" data-about="{about}"'
            f'{" checked" if not n else ""}>{inside}</label>'
        )
    return dict(starters="\n".join(row), count=str(len(order)), about=first)


def between(text, name):
    m = re.search(rf"<!-- {name} -->(.*?)(?:<!-- /{name} -->|\Z)", text, re.S)
    return m[1].strip() if m else ""


def fill(t, **v):
    return re.sub(r"\{\{(\w+)\}\}", lambda m: v[m[1]], t)


def build(out, media):
    site, docs = ROOT / "site", ROOT / "docs/en"
    if out.exists():
        shutil.rmtree(out)
    (out / "docs").mkdir(parents=True)
    pages = ["style.css", "home.css", "site.js", "reel.js", "live.js", "llms.txt"]
    for d in ["fonts", "icon.svg", "logo.svg", "raven.svg", *pages]:
        (shutil.copytree if (site / d).is_dir() else shutil.copy)(site / d, out / d)
    if media.exists():
        shutil.copytree(media, out / "media")
    order = [p for _, g in NAV for p in g]
    have = {p.stem for p in docs.glob("*.md")}
    assert have == set(order), f"NAV and docs/en differ: {have ^ set(order)}"

    def link(u):
        if re.match(r"\w+:|#", u):
            return u
        f, _, a = u.partition("#")
        p = (docs / f).resolve()
        if p.parent == docs and p.suffix == ".md":
            return p.stem + ".html" + (f"#{a}" if a else "")
        assert p.exists(), f"link to a missing file: {u}"
        return f"{REPO}/blob/main/{p.relative_to(ROOT).as_posix()}" + (f"#{a}" if a else "")

    pages = {n: markdown((docs / f"{n}.md").read_text("utf8"), link) for n in order}
    title = {n: h[0][2] for n, (_, h) in pages.items()}
    readme = (ROOT / "README.md").read_text("utf8")
    license = markdown(between(readme, "LICENSE"), lambda u: u if ":" in u else f"{REPO}/blob/main/{u}")[0]

    # Search: one entry per section
    index = [
        [f"{n}.html" + (f"#{a}" if lv > 1 else ""), title[n], "" if lv == 1 else t, re.sub(r"\s+", " ", x).strip()]
        for n in order
        for lv, a, t, x in pages[n][1]
    ]
    (out / "docs/search.json").write_text(json.dumps(index, ensure_ascii=False, separators=(",", ":")), "utf8")

    doc = (site / "docs.html").read_text("utf8")
    for k, n in enumerate(order):
        body, heads = pages[n]
        nav = "".join(
            f"<h2>{g}</h2><ul>"
            + "".join(
                f'<li><a href="{p}.html"' + (' aria-current="page"' if p == n else "") + f">{esc(title[p])}</a></li>"
                for p in ps
            )
            + "</ul>"
            for g, ps in NAV
        )
        toc = "".join(f'<li class="l{lv}"><a href="#{a}">{esc(t)}</a></li>' for lv, a, t, _ in heads if lv in (2, 3))
        turn = ""
        if k:
            turn += f'<a rel="prev" href="{order[k - 1]}.html"><span>Previous</span> {esc(title[order[k - 1]])}</a>'
        if k + 1 < len(order):
            turn += f'<a rel="next" href="{order[k + 1]}.html"><span>Next</span> {esc(title[order[k + 1]])}</a>'
        about = re.search(r"<p>(.*?)</p>", body, re.S)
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

    # Landing page
    t = (site / "index.html").read_text("utf8")
    t = re.sub(r'\{\{picture (\S+) "([^"]*)"( eager)?\}\}', lambda m: picture(media, m[1], m[2], bool(m[3])), t)
    t = re.sub(
        r"\{\{code (\w+)\n(.*?)\n\}\}",
        lambda m: f'<pre tabindex="0"><code>{highlight(m[2], m[1])}</code></pre>',
        t,
        flags=re.S,
    )
    # Innermost conditions first
    rx = re.compile(
        r"\{\{if ([\w./-]+)\}\}((?:(?!\{\{(?:if|else|end)).)*)(?:\{\{else\}\}((?:(?!\{\{(?:if|end)).)*))?\{\{end\}\}",
        re.S,
    )
    while rx.search(t):
        t = rx.sub(lambda m: m[2] if (media / m[1]).exists() else m[3] or "", t)
    perf = markdown(between(readme, "PERF"))[0]
    (out / "index.html").write_text(fill(t, perf=perf, license=license, repo=REPO, url=URL, **starters(media)), "utf8")
    (out / "404.html").write_text(fill((site / "404.html").read_text("utf8"), url=URL), "utf8")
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
        refs += [(p, html.unescape(u)) for u in re.findall(r'\s(?:href|src|poster|data-src)="([^"]*)"', t)]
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
