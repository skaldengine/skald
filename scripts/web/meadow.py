import hashlib, re, shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import licences

BUILT, OLD, OUT = map(Path, sys.argv[1:4])
FONT = "Inter, the font"
HEAD = "Skald is under the Apache License 2.0: https://github.com/skaldengine/skald/blob/main/LICENSE\n\n"
STYLE = """  kbd { padding: .1em .45em; border: 1px solid #55556a; border-radius: 4px; background: #1c1c26 }
  small, small a { color: #a4a4b4 }
  [hidden]"""
KEYS = """<div id="keys" hidden>
    <p><kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> or arrows: walk</p>
    <p><kbd>Space</kbd> strike &nbsp; <kbd>Shift</kbd> roll &nbsp; <kbd>Esc</kbd> pause</p>
    <p><small>A starter game of Skald, running in your browser.<br>
      <a href="https://skaldengine.github.io/skald/">Skald</a> · <a href="licences.txt">Licences</a></small></p>
  </div>"""
README = {
    "This is an early trial. Saving, gamepads and touch are missing, and games in 3D do not run in the browser yet.":
        "This is an early trial. Gamepads and touch are missing, and games in 3D do not run in the browser yet.",
    "The files here are built from the source in the repository of Skald, nobody edits them by hand.":
        "The files here are built from the source in the repository of Skald with `skald build --web` and "
        "`scripts/web/meadow.py`, nobody edits them by hand.",
}


def swap(text, old, new):
    if text.count(old) != 1:
        sys.exit(f"This stands there {text.count(old)} times instead of once: {old}")
    return text.replace(old, new)


def texts():
    old = (OLD / "meadow/licences.txt").read_text("utf8")
    line = "\n" + "=" * 100 + "\n"
    font = old[old.rindex(line, 0, old.index(FONT)):]
    crates = licences.crates(ROOT / "tests/web/draw", "web-draw", "wasm32-unknown-unknown")
    return HEAD + crates.rstrip("\n") + "\n" + font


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


def main():
    shutil.rmtree(OUT, ignore_errors=True)
    shutil.copytree(OLD, OUT, ignore=shutil.ignore_patterns(".git", "meadow"))
    shutil.copytree(BUILT, OUT / "meadow", ignore=shutil.ignore_patterns("skald.pack"))
    page = OUT / "meadow/index.html"
    text = page.read_bytes().decode()
    text = swap(swap(text, "  [hidden]", STYLE), '<div id="keys" hidden></div>', KEYS)
    page.write_bytes(text.encode())
    (OUT / "meadow/licences.txt").write_bytes(texts().encode())
    readme = (OUT / "README.md").read_text("utf8")
    for old, new in README.items():
        readme = readme if new in readme else swap(readme, old, new)
    (OUT / "README.md").write_bytes(readme.encode())
    print(changes())


if __name__ == "__main__":
    main()
