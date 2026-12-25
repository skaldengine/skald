import json
import os
import re
import shutil
import struct
import sys
import tomllib
from pathlib import Path

HIER = Path(__file__).resolve().parent
sys.path.insert(0, str(HIER.parent))
from orte import ROOT  # noqa: E402

LAGER = Path(ROOT, "cache", "lager")
LABOR = Path(os.environ.get("LABOR") or Path(ROOT, "tests", "lab"))
VON = [Path(ROOT, "cache", "art")]
TEILE = "base|norm|orm|height|alpha|mask"


def kopf(p):
    with open(p, "rb") as f:
        assert f.read(4) == b"SKRW", p
        return json.loads(f.read(struct.unpack("<I", f.read(4))[0]))


def saetze_im_labor():
    ordner = Path(ROOT, "tests", "lab")
    texte = [ordner / "materials.toml", *(ordner / "materials").glob("*.toml")]
    return {n for p in texte for n in re.findall(r'\bset = "([^"]+)"', p.read_text(encoding="utf8"))}


def umbenannt(quelle, ziel, stoff):
    alt = kopf(quelle)
    neu = dict(alt, materials=[stoff(m) for m in alt["materials"]])
    b = json.dumps(neu).encode()
    b += b" " * (-len(b) % 4)
    neben = Path(f"{ziel}.tmp")
    neben.parent.mkdir(parents=True, exist_ok=True)
    with open(quelle, "rb") as f, open(neben, "wb") as z:
        f.seek(4)
        f.seek(struct.unpack("<I", f.read(4))[0], 1)
        z.write(b"SKRW" + struct.pack("<I", len(b)) + b)
        shutil.copyfileobj(f, z, 1 << 24)
    os.replace(neben, ziel)
    return alt["materials"]


def verknuepfen(quelle, ziel):
    if Path(ziel).exists():
        return
    Path(ziel).parent.mkdir(parents=True, exist_ok=True)
    try:
        os.link(os.path.realpath(quelle), ziel)
    except OSError:
        shutil.copy2(quelle, ziel)


def finden(ordner, muster):
    for o in (LAGER, *VON):
        if (o / ordner).is_dir():
            if da := [p for p in (o / ordner).iterdir() if re.fullmatch(muster, p.name)]:
                return da
    return []


def aufnehmen(ordner, muster):
    da = finden(ordner, muster)
    for p in da:
        verknuepfen(p, LAGER / ordner / p.name)
    return da


def modell(name):
    if da := aufnehmen("models", rf"{name}\.skraw"):
        for m in kopf(da[0])["materials"]:
            aufnehmen("textures", rf"{m}_({TEILE})\.png")
    return da


def leihen(modelle, vorsatz, saetze=()):
    fehlt = []
    for alt, neu in modelle.items():
        quelle = LAGER / "models" / f"{alt}.skraw"
        if not quelle.exists():
            fehlt.append(alt)
            continue
        stoffe = umbenannt(quelle, LABOR / "models" / f"{vorsatz}{neu}.skraw", lambda m: vorsatz + m)
        print(neu, *stoffe, flush=True)
    genannt = saetze_im_labor()
    for s in (s for s in saetze if vorsatz + s in genannt):
        for p in (LAGER / "textures").glob(f"{s}_*.png"):
            if re.fullmatch(rf"{s}_({TEILE})\.png", p.name):
                verknuepfen(p, LABOR / "textures" / (vorsatz + p.name))
    if fehlt:
        sys.exit(f"{', '.join(fehlt)} fehlt in {LAGER / 'models'}. Zuerst: python art/lab/lager.py --scans")


HOLEN = {
    "models": modell,
    "textures": lambda n: aufnehmen("textures", rf"{n}_({TEILE})\.png"),
    "sounds": lambda n: aufnehmen("sounds", rf"{n}(_\d+)?\.wav"),
    "skies": lambda n: aufnehmen("skies", rf"{n}\.hdr"),
    "files": lambda n: aufnehmen("", re.escape(n)),
}


def scans(liste):
    import scans as S

    LAGER.mkdir(parents=True, exist_ok=True)
    (LAGER / "game.toml").write_text('title = "Lager"\nstart = "keine"\n', encoding="utf8")
    teile = [p.name for p in (LAGER / "models").glob("*.skraw")] if (LAGER / "models").is_dir() else []
    modelle = [m for m in liste["scans"]["models"] if not any(t.startswith(m) for t in teile)]
    eigen = next(q for q in liste["made"] if q["by"] == "scans")
    saetze = [t for t in eigen["textures"] if not HOLEN["textures"](t)]
    anders = {t: q for t, q in liste["scans"]["renamed"].items() if not HOLEN["textures"](t)}
    himmel = [s for s in eigen["skies"] if not HOLEN["skies"](s)]
    S.laden(
        [("modelle", m, liste["scans"]["models"][m]) for m in modelle]
        + [("texturen", t, liste["scans"]["textures"]) for t in saetze]
        + [("texturen", q["from"], q["size"]) for q in anders.values()]
        + [("himmel", s + "_puresky", liste["scans"]["sky"]) for s in himmel]
    )
    for m in modelle:
        S.modell(m, LAGER)
    for t in saetze:
        S.textur(t, LAGER / "textures")
    for t, q in anders.items():
        S.textur(q["from"], LAGER / "textures")
        for p in (LAGER / "textures").glob(f"{q['from']}_*.png"):
            if m := re.fullmatch(rf"{q['from']}_({TEILE})\.png", p.name):
                os.replace(p, p.with_name(f"{t}_{m[1]}.png"))
    for s in himmel:
        verknuepfen(S.SCANS / "himmel" / f"{s}_puresky.hdr", LAGER / "skies" / f"{s}.hdr")


def main():
    liste = tomllib.loads((HIER / "lager.toml").read_text(encoding="utf8"))
    if "--scans" in sys.argv:
        scans(liste)
    offen = []
    for m in liste["scans"]["models"]:
        offen += [] if aufnehmen("models", rf"{m}(_[a-z]+\d*|_\d)*\.skraw") else [f"{m}: --scans"]
        aufnehmen("textures", rf"{m}(_[a-z]+)?_({TEILE})\.png")
    offen += [f"{t}: --scans" for t in liste["scans"]["renamed"] if not HOLEN["textures"](t)]
    for q in liste["made"]:
        for ordner, holen in HOLEN.items():
            offen += [f"{n}: {q['by']}" for n in q.get(ordner, []) if not holen(n)]
    da = [p for p in LAGER.rglob("*") if p.is_file()]
    print(f"{len(da)} Dateien, {sum(p.stat().st_size for p in da) >> 20} MB in {LAGER}")
    if offen:
        sys.exit("Es fehlt, und das macht es:\n  " + "\n  ".join(offen))


if __name__ == "__main__":
    main()
