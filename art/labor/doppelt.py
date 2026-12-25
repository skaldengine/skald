import hashlib
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from lager import LABOR, TEILE  # noqa: E402


def saetze():
    alle = defaultdict(dict)
    for p in sorted((LABOR / "textures").iterdir()):
        if m := re.fullmatch(rf"(.+)_({TEILE})\.png", p.name):
            alle[m[1]][m[2]] = p
    return alle


def gleiche(alle):
    nach_groesse = defaultdict(list)
    for name, teile in alle.items():
        nach_groesse[tuple((t, p.stat().st_size) for t, p in sorted(teile.items()))].append(name)
    summe = {}

    def inhalt(p):
        nr = p.stat().st_ino
        if nr not in summe:
            with open(p, "rb") as f:
                summe[nr] = hashlib.file_digest(f, "md5").hexdigest()
        return summe[nr]

    gruppen = defaultdict(list)
    for namen in nach_groesse.values():
        for n in namen if len(namen) > 1 else []:
            gruppen[tuple((t, inhalt(p)) for t, p in sorted(alle[n].items()))].append(n)
    return [g for g in gruppen.values() if len(g) > 1]


def main():
    alle = saetze()
    dateien = [LABOR / "materials.toml", *(LABOR / "materials").glob("*.toml")]
    texte = {p: p.read_bytes().decode("utf8") for p in dateien}
    genannt = Counter(n for t in texte.values() for n in re.findall(r'\bset = "([^"]+)"', t))
    themen = {p.stem.split("_")[0] for p in (LABOR / "scenes").glob("*.toml")}
    platz, um = 0, {}
    for g in gleiche(alle):
        eins = min(g, key=lambda n: (n.split("_")[0] in themen, -genannt[n], n))
        um |= {n: eins for n in g if n != eins}
        gross = sum(p.stat().st_size for p in alle[eins].values())
        platz += gross * (len(g) - 1)
        print(f"{gross >> 20:5} MB  {eins} = {', '.join(n for n in g if n != eins)}")
    print(f"{len(um)} Sätze zu viel, {platz >> 20} MB")
    if "--eins" not in sys.argv:
        return
    for p, t in texte.items():
        neu = re.sub(r'\bset = "([^"]+)"', lambda m: f'set = "{um.get(m[1], m[1])}"', t)
        if neu != t:
            p.write_bytes(neu.encode("utf8"))
    rest = "\n".join(p.read_text(encoding="utf8") for a in ("*.toml", "*.luau") for p in LABOR.rglob(a))
    for n in um:
        if f'"{n}"' in rest and not (LABOR / "models" / f"{n}.skraw").exists():
            print(f"{n} bleibt: Ein Text nennt ihn noch")
            continue
        for p in alle[n].values():
            p.unlink()


if __name__ == "__main__":
    main()
