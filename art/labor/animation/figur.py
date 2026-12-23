"""Der Held aus Klamm und sein Schwert als eigene Kopie für die Laborszene, mit eigenen Material- und Texturnamen.
python art/labor/animation/figur.py
Schreibt games/labor/models/animation_{held,schwert}.skraw, Verweise auf die Texturen und materials/animation_held.toml."""
import json, os, struct, tomllib

KLAMM, LABOR = "games/klamm", "games/labor"
MODELLE = {"animation_held": f"{KLAMM}/models/held.skraw", "animation_schwert": "cache/art/models/sword.skraw"}


def neu(n):
    return "animation_" + n.removeprefix("h_")


def modell(name, quelle):
    ziel = f"{LABOR}/models/{name}.skraw"
    with open(quelle, "rb") as f:
        assert f.read(4) == b"SKRW"
        n = struct.unpack("<I", f.read(4))[0]
        kopf = json.loads(f.read(n))
        namen = kopf["materials"]
        kopf["materials"] = [neu(m) for m in namen]
        b = json.dumps(kopf).encode()
        b += b" " * (-len(b) % 4)
        with open(ziel + ".neu", "wb") as z:
            z.write(b"SKRW" + struct.pack("<I", len(b)) + b)
            while d := f.read(1 << 24):
                z.write(d)
    os.replace(ziel + ".neu", ziel)
    print(ziel, len(namen), "materials")
    return namen


def textur(s):
    """Satz unter neuem Namen neben die anderen legen, ohne die Bilder zu verdoppeln"""
    for d in (f"{KLAMM}/textures", "cache/art/textures"):
        teile = [t for t in ("base", "height", "norm", "orm", "alpha") if os.path.exists(f"{d}/{s}_{t}.png")]
        if teile:
            break
    else:
        raise SystemExit(f"texture {s} is missing")
    for t in teile:
        ziel = f"{LABOR}/textures/{neu(s)}_{t}.png"
        if not os.path.exists(ziel):
            os.link(os.path.realpath(f"{d}/{s}_{t}.png"), ziel)
    return neu(s)


def wert(v):
    if isinstance(v, bool):
        return str(v).lower()
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {wert(x)}" for k, x in v.items()) + " }"
    if isinstance(v, list):
        return "[" + ", ".join(map(wert, v)) + "]"
    return json.dumps(v)


def main():
    with open(f"{KLAMM}/materials.toml", "rb") as f:
        alle = tomllib.load(f)
    alle = alle.get("material", alle)
    zeilen = ["# Aus games/klamm/materials.toml, geschrieben von art/labor/animation/figur.py"]
    for m in sorted({m for n, q in MODELLE.items() for m in modell(n, q)}):
        d = json.loads(json.dumps(alle[m]))
        for lage in ("a", "b"):
            if "set" in d.get(lage, {}):
                d[lage]["set"] = textur(d[lage]["set"])
        zeilen.append(f"[{neu(m)}]")
        zeilen += [f"{k} = {wert(v)}" for k, v in d.items()]
    os.makedirs(f"{LABOR}/materials", exist_ok=True)
    with open(f"{LABOR}/materials/animation_held.toml", "w", newline="\n") as f:
        f.write("\n".join(zeilen) + "\n")


main()
