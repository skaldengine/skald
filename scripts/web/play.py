import hashlib, html, json, re, shutil, sys
from pathlib import Path

OLD, OUT, BUILT = map(Path, sys.argv[1:4])
GAMES = {
    "meadow": ("Meadow", "Bring three crystals to the stone circle", [
        "<kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> or arrows: walk",
        "<kbd>Space</kbd> strike &nbsp; <kbd>Shift</kbd> roll &nbsp; <kbd>Esc</kbd> pause"]),
    "jumper": ("Jumper", "Run, swim and dash through a glowing forest and open the gate", [
        "<kbd>A</kbd> <kbd>D</kbd> or arrows: run &nbsp; <kbd>Space</kbd> jump, in the air once more",
        "<kbd>Shift</kbd> dash &nbsp; <kbd>Esc</kbd> pause"]),
    "lamps": ("Lamps", "Keep five lamps burning at once before the night is over", [
        "<kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> or arrows: walk &nbsp; "
        "<kbd>E</kbd> light a lamp",
        "<kbd>Space</kbd> strike &nbsp; <kbd>Shift</kbd> roll &nbsp; <kbd>Esc</kbd> pause"]),
}
STARTER = 'A starter game of <a href="{home}">Skald</a>, running in your browser.'
MAKERS = {
    "lamps": ("Built by an AI with Skald", 'Built by an AI with <a href="{home}">Skald</a>, from the starter game '
              '<a href="../meadow/">Meadow</a>. It wrote the rules, pictures and sounds come with Skald.'),
}
HOME = "https://skaldengine.dev/"
PLAY = "https://play.skaldengine.dev/"
MAP = 'xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"'
STYLE = """  kbd { padding: .1em .45em; border: 1px solid #55556a; border-radius: 4px; background: #1c1c26 }
  small, small a { color: #a4a4b4 }
  [hidden]"""
KEYS = """<div id="keys" hidden>
{keys}
    <p class="by-thumb">A stick and buttons appear on the screen. There is more to see with the phone held
      sideways.</p>
    <p><small>{made} <a href="../">More games</a></small></p>
  </div>"""
CARD = """  <a class="game" href="{name}/">
    <img src="{picture}" alt="" width="480" height="270">
    <h2>{title}</h2>
    <p>{about}</p>{note}
    <p class="size">{size:.0f} MB</p>
  </a>"""
NOTE = '\n    <p class="note">{}</p>'
README = """# Games made with Skald, in the browser

[**Choose a game**]({play}). They are made with \
[Skald](https://github.com/skaldengine/skald), small and in 2D. Meadow and Jumper are starter games of the \
engine, Lamps was built by an AI with it:

{list}

A game needs a browser with WebGPU, such as a current Chrome or Edge. Safari has it from version 26 on, so \
also iPhones and iPads with iOS 26, but nobody has tried the games there yet. On a phone or tablet a stick and \
buttons appear. This is an early trial. Gamepads are missing, and games in 3D do not run in the browser yet.

The files here are built from the source in the repository of Skald with `skald build --web` and \
`scripts/web/play.py`, nobody edits them by hand. \
[Apache License 2.0](https://github.com/skaldengine/skald/blob/main/LICENSE). The licences of what the program \
contains are behind the link *Licences* on the page of every game, and in [licences.txt]({licences}).
"""


def swap(text, old, new):
    if text.count(old) != 1:
        sys.exit(f"This stands there {text.count(old)} times instead of once: {old}")
    return text.replace(old, new)


def files(top):
    all = (p for p in sorted(top.rglob("*")) if p.is_file() and ".git" not in p.relative_to(top).parts)
    return {p.relative_to(top).as_posix(): p for p in all}


def changes():
    old, new = files(OLD), files(OUT)
    rows = ["| | File | Bytes | SHA-256 |", "|---|---|---|---|"]
    for name in sorted(old.keys() | new.keys()):
        now = new.get(name)
        if now and name in old and now.read_bytes() == old[name].read_bytes():
            what = "same"
        else:
            what = "removed" if not now else "changed" if name in old else "new"
        data = now.read_bytes() if now else b""
        size, short = (len(data), hashlib.sha256(data).hexdigest()[:16]) if now else ("", "")
        rows.append(f"| {what} | `{name}` | {size} | {short} |")
    return "\n".join(rows) + "\n"


def write(path, text):
    path.write_bytes(text.encode())


def online(top):
    page = (top / "index.html").read_text("utf8")
    named = [n for n in files(top) if "-" in n.split("/")[0] and n.split("/")[0] in page]
    listed = json.loads((top / re.search(r'data-game="([^"]+)"', page)[1]).read_text("utf8"))
    return {*named, *(p["from"] for p in listed["packs"])} - {"index.html"}


def keep(name):
    top = OLD / name
    for n in online(top) if top.is_dir() else []:
        to = OUT / name / n
        if not to.exists():
            to.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(top / n, to)


def game(name):
    title, about, keys = GAMES[name]
    to = OUT / name
    shutil.copytree(BUILT / name, to, ignore=shutil.ignore_patterns("skald.pack"))
    page = (to / "index.html").read_bytes().decode()
    if f"<h1>{title}</h1>" not in page or f'<p id="about">{about}</p>' not in page:
        sys.exit(f"The page of {name} should be called {title} and say: {about}")
    keys = "\n".join(f'    <p class="by-key">{k}</p>' for k in keys)
    made_by = MAKERS.get(name, ("", STARTER))[1].format(home=HOME)
    page = swap(page, '<div id="keys" hidden></div>', KEYS.format(keys=keys, made=made_by))
    write(to / "index.html", swap(page, "  [hidden]", STYLE))
    made = files(BUILT / name)
    loaded = [p for n, p in made.items() if not n.endswith(("licences.txt", "skald.pack"))]
    size = sum(p.stat().st_size for p in loaded) / 1e6
    licences = re.search(r'href="\./(player-[0-9a-f]+/licences\.txt)"', page)[1]
    picture = f"{name}/{next(n for n in made if n.startswith('cover-'))}"
    keep(name)
    return CARD.format(name=name, picture=picture, title=title, about=html.escape(about), size=size,
                       note=NOTE.format(MAKERS[name][0]) if name in MAKERS else ""), licences


def main():
    shutil.rmtree(OUT, ignore_errors=True)
    shutil.copytree(OLD, OUT, ignore=shutil.ignore_patterns(".git", *GAMES))
    made = {name: game(name) for name in GAMES}
    page = (Path(__file__).parent / "play.html").read_text("utf8")
    write(OUT / "index.html", swap(page, "{{games}}", "\n".join(card for card, _ in made.values())))
    rows = "\n".join(f"- [{t}]({PLAY}{n}/): {a}" for n, (t, a, _) in GAMES.items())
    write(OUT / "README.md", README.format(play=PLAY, list=rows, licences=f"meadow/{made['meadow'][1]}"))
    places = "".join(f"<url><loc>{PLAY}{n}</loc></url>\n" for n in ("", *(f"{n}/" for n in GAMES)))
    write(OUT / "sitemap.xml", f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset {MAP}>\n{places}</urlset>\n')
    write(OUT / "robots.txt", f"User-agent: *\nAllow: /\n\nSitemap: {PLAY}sitemap.xml\n")
    print(changes())


main()
