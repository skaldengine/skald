"""Which files of cache/art a game uses, read from its texts.

Counts every word in quotes that is the name of a file there. That finds a few too many, plan.toml names them under
`without`, and never too few as long as no script puts a name together. `skald check` in the new folder has the last
word."""

import re

KINDS = ("models", "textures", "sounds", "motions")
QUOTES = re.compile(r'"""(.*?)"""|"([^"\n]*)"|\'([^\'\n]*)\'', re.S)


def words(name, text):
    text = re.sub(r"(?m)(^|\s)--.*$" if name.endswith(".luau") else r"(?m)^\s*#.*$", "", text)
    return " ".join(" ".join(q) for q in QUOTES.findall(text))


def stem(kind, path):
    """Unter welchem Namen ein Text die Datei nennt: Texturen ohne _base, _norm, …, Klänge ohne die Nummer dahinter"""
    if kind == "textures":
        return path.stem.rsplit("_", 1)[0]
    return re.sub(r"_\d+$", "", path.stem) if kind == "sounds" else path.stem


def modules(lua, texts):
    """Was die Module der Engine selbst abspielen, wenn das Spiel sie einbindet: skald/combat sucht einen Klang hieb.
    Module binden auch einander ein"""
    ask = lambda t: re.findall(r'require\("skald/([\w/]+)"\)', t)
    seen, todo = {}, [m for t in texts.values() if isinstance(t, str) for m in ask(t)]
    while todo:
        m = todo.pop()
        if m not in seen:
            seen[m] = " ".join(p.read_text("utf8") for p in (lua / f"{m}.luau", lua / m / "init.luau") if p.is_file())
            todo += ask(seen[m])
    return set(re.findall(r':play\([^\n]*?"(\w+)"', " ".join(seen.values())))


def shared(art, lua, game, texts, without):
    """Dateien aus cache/art, die das Spiel nennt und nicht selbst hat"""
    quoted = [words(f, t) for f, t in texts.items() if f.endswith((".toml", ".luau")) and not f.startswith("art/")]
    names = {w for q in quoted for w in re.findall(r"\w+", q)}
    # Bewegungen heißen bibliothek/bewegung
    libraries = {w for q in quoted for w in re.findall(r"\b(\w+)/", q)}
    heard = names | modules(lua, texts)
    out = []
    for kind in KINDS:
        own = {p.stem for p in (game / kind).glob("*")}
        own |= {stem(kind, p) for p in (game / kind).glob("*")} if kind == "sounds" else set()
        for p in sorted((art / kind).glob("*")):
            s = stem(kind, p)
            used = {s, p.stem} & {"motions": libraries, "sounds": heard}.get(kind, names)
            if p.is_file() and used and p.stem not in own and f"{kind}/{s}" not in without:
                out.append(p)
    return out


def cooked(folders, sources):
    """Aufbereitete Dateien zu diesen Quellen: neben ihnen liegt ein Schlüssel aus Größe und Zeit, er bleibt gültig"""
    names = {stem(p.parent.name, p) for p in sources} | {p.stem for p in sources}
    out = {}
    for d in folders:
        for p in sorted(d.glob("*")) if d.is_dir() else ():
            whole = re.match(r"\w+", p.name)
            if p.is_file() and whole and (whole[0] in names or p.name.startswith("nav_")):
                out.setdefault(p.name, p)
    return list(out.values())
