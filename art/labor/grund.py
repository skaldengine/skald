"""Grundstock des Labors: Textursätze, Klänge und Bewegungen, die nicht zu einem einzelnen Thema gehören. Das Labor
braucht damit nichts aus cache/art.
python art/labor/grund.py          was fehlt: aus cache/art verknüpfen, wenn es dort fertig liegt, sonst rechnen
python art/labor/grund.py --neu    alles rechnen, ohne nach cache/art zu sehen
python art/labor/grund.py --liste  nur sagen, was fehlt
-> games/labor/{textures,sounds,motions}. Welche Sätze es sind, steht in den Materialien (`set = "…"`)"""

import os
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import leise  # noqa: E402, F401  zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist
from orte import ROOT  # noqa: E402

LABOR, FERTIG = Path(ROOT, "games", "labor"), Path(ROOT, "cache", "art")
# Klänge, die Skripte des Labors oder Bausteine der Engine spielen: rechnen kann sie art/klang
KLANG = ["ausweichen", "boss_laut", "feuer", "heilen", "held_laut", "hieb", "klirren", "quest", "stampfer"]
KLANG += ["treffer_held", "wind"]


def saetze():
    """Textursätze, die in den Materialien stehen und nicht im Ordner des Labors liegen"""
    texte = [LABOR / "materials.toml", *(LABOR / "materials").glob("*.toml")]
    namen = {n for p in texte for n in re.findall(r'\bset = "([^"]+)"', p.read_text(encoding="utf8"))}
    return sorted(n for n in namen if not (LABOR / "textures" / f"{n}_base.png").exists())


def klaenge():
    da = lambda n: (LABOR / "sounds" / f"{n}.wav").exists() or (LABOR / "sounds" / f"{n}_1.wav").exists()
    return [n for n in KLANG if not da(n)]


def bewegungen():
    """Sammlungen von Aufnahmen, auf die Clips und Zustände zeigen: "held/walk" liegt in held.skmo"""
    texte = "\n".join(p.read_text(encoding="utf8") for o in ("anims", "moves") for p in (LABOR / o).glob("*.toml"))
    listen = re.findall(r'\bmotions? = (\[[^\]]*\]|"[^"]*")', texte)
    namen = {n for liste in listen for n in re.findall(r'"(\w+)/', liste)}
    return sorted(n for n in namen if not (LABOR / "motions" / f"{n}.skmo").exists())


def holen(art, name):
    """Fertige Dateien als zweite Verknüpfung, das kostet keinen Platz. Auf einem anderen Laufwerk als Kopie"""
    form = {
        "textures": rf"{name}_(base|norm|orm|height|mask|alpha)\.png",
        "sounds": rf"{name}(_\d+)?\.wav",
        "motions": rf"{name}\.skmo",
    }[art]
    ordner = FERTIG / art
    gibt = [p for p in ordner.iterdir() if re.fullmatch(form, p.name)] if ordner.is_dir() else []
    for p in gibt:
        ziel = LABOR / art / p.name
        try:
            os.link(p, ziel)
        except OSError:
            shutil.copy2(p, ziel)
    return len(gibt)


def rechnen_satz(name):
    from pflanzen import TEX
    from textures import ALL, speichern

    speichern.OUT = str(LABOR / "textures")
    f = {**{f.__name__: f for f in ALL}, **TEX}.get(name)
    if f:
        f()
    return bool(f)


def rechnen_klang(name):
    import synth
    from klang import JOBS, job

    synth.OUT = LABOR / "sounds"
    return [job(k) for k in JOBS if re.fullmatch(rf"{name}(_\d+)?", k)]


if __name__ == "__main__":
    fehlt = [("textures", n, rechnen_satz) for n in saetze()] + [("sounds", n, rechnen_klang) for n in klaenge()]
    fehlt += [("motions", n, lambda _: False) for n in bewegungen()]
    for art in ("textures", "sounds", "motions"):
        (LABOR / art).mkdir(exist_ok=True)
    offen = []
    for art, name, rechnen in fehlt:
        if "--liste" in sys.argv:
            print(art, name)
        elif "--neu" not in sys.argv and holen(art, name):
            print("verknüpft", art, name, flush=True)
        elif rechnen(name):
            print("gerechnet", art, name, flush=True)
        else:
            rezept = f"art/labor/animation/{name}.toml"
            da = art == "motions" and Path(ROOT, rezept).exists()
            offen.append(f"skald --game labor import {rezept}" if da else f"kein Programm für {name}")
    if offen:
        sys.exit("Offen: " + "; ".join(offen))
