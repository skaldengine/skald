"""Länge, Ordner und Zeitplan des Films"""

import os

from orte import ROOT

T = os.path.join(ROOT, "cache", "trailer")
os.makedirs(T, exist_ok=True)
LEN = 104.0  # Länge des ganzen Films
# Aufteilung: Kontrollansichten wischen über dasselbe Bild, das der Flug an dieser Stelle zeigt
WISCH = [(27.0, "cluster"), (29.6, "normalen"), (32.2, "licht"), (34.8, None)]
BILDER = """
skald --game weltenflug film --from 0 --to 101 --size 2560x1440 --scale 0.75 --passes 3 --out cache/trailer/flug.mp4
skald --game weltenflug film --from 27 --to 30.4 --size 2560x1440 --debug 7 --passes 2 --out cache/trailer/cluster.mp4
skald --game weltenflug film --from 29 --to 33 --size 2560x1440 --debug 2 --passes 2 --out cache/trailer/normalen.mp4
skald --game weltenflug film --from 32 --to 35.6 --size 2560x1440 --debug 4 --passes 3 --out cache/trailer/licht.mp4
"""
