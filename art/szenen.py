"""Szenen lesen und schreiben: scenes/<name>.toml und alles im Ordner scenes/<name>/.
Generatoren schreiben ihre Einträge an einem Stück, das Teilen auf Dateien und das Zusammenfassen gleicher Dinge zu
[[place]] übernimmt `skald scene split`. Das Programm muss dafür gebaut sein oder im PATH liegen"""

import glob
import os
import shutil
import subprocess
import tomllib

from orte import ROOT

SPALTEN = "x y z yaw pitch roll scale variation"
SCHLUESSEL = dict(
    x=("pos", 0), y=("pos", 1), z=("pos", 2), yaw=("rot", 0), pitch=("rot", 1), roll=("rot", 2),
    scale_x=("scale", 0), scale_y=("scale", 1), scale_z=("scale", 2),
)  # fmt: skip


def programm():
    """Wo skald liegt: SKALD in der Umgebung, sonst selbst gebaut, sonst irgendwo im PATH"""
    gebaut = os.path.join(ROOT, "target", "release", "skald" + (".exe" if os.name == "nt" else ""))
    return os.environ.get("SKALD") or (gebaut if os.path.exists(gebaut) else shutil.which("skald") or "skald")


def dateien(spiel, name):
    """In der Reihenfolge der Engine: Hauptdatei, dann der Ordner nach Pfad"""
    ordner = os.path.join(spiel, "scenes", name)
    teile = [p.replace("\\", "/") for p in glob.glob(ordner + "/**/*.toml", recursive=True)]
    return [os.path.join(spiel, "scenes", name + ".toml"), *sorted(teile)]


def tabellen(spiel, name, art):
    """Alle [[art]] der Szene, wie sie im Text stehen"""
    for d in dateien(spiel, name):
        with open(d, "rb") as f:
            yield from tomllib.load(f).get(art, [])


def zeilen(ort):
    """Ein [[place]] als einzelne [[entity]]"""
    kopf = {k: v for k, v in ort.items() if k not in ("columns", "rows")}
    spalten = ort.get("columns", SPALTEN).split()
    for z in ort.get("rows", "").splitlines():
        werte = z.split("#")[0].split()
        if not werte:
            continue
        e = dict(kopf, pos=[0.0] * 3, rot=list(kopf.get("rot", [0.0] * 3)))
        if any(s.startswith("scale_") for s in spalten):
            e["scale"] = [1.0] * 3
        for s, w in zip(spalten, werte):
            if s in SCHLUESSEL:
                k, i = SCHLUESSEL[s]
                e[k][i] = float(w)
            else:
                e[s] = w if s == "model" else float(w)
        yield e


def dinge(spiel, name):
    """Alle einzelnen Dinge einer Szene, auch die aus [[place]]. Prefabs nicht."""
    yield from tabellen(spiel, name, "entity")
    for ort in tabellen(spiel, name, "place"):
        yield from zeilen(ort)


def modelle(spiel, name):
    """Namen aller Modelle, die in der Szene stehen oder verstreut werden"""
    streu = {m for s in tabellen(spiel, name, "scatter") for m in s.get("models", [])}
    return streu | {e["model"] for e in dinge(spiel, name) if e.get("model")}


def schreibe(spiel, name, text, teil=None, andere=()):
    """Die ganze Szene neu schreiben, ohne die Teile `andere`, die einem anderen Generator gehören. Mit `teil` nur
    diesen: scenes/<name>/<teil>.toml, wird er zu lang, der Ordner scenes/<name>/<teil>/."""
    ordner = os.path.join(spiel, "scenes", name)
    haupt = ordner + ".toml"
    if teil:
        ziel = os.path.join(ordner, teil + ".toml")
        weg = [ziel, os.path.join(ordner, teil)]
    else:
        ziel = haupt
        eigen = lambda p: os.path.splitext(os.path.basename(p))[0] not in andere
        weg = [p for p in glob.glob(ordner + "/*") if eigen(p)]
    for p in weg:
        if os.path.isdir(p):
            shutil.rmtree(p)
        elif os.path.exists(p):
            os.remove(p)
    os.makedirs(os.path.dirname(ziel), exist_ok=True)
    with open(ziel, "w", encoding="utf8", newline="\n") as f:
        f.write(text)
    ruf = [programm(), "--game", os.path.abspath(spiel), "scene", "--scene", name, "split"]
    subprocess.run(ruf, cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
