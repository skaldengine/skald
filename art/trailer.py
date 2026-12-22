"""Trailer aus dem Flug von Weltenflug: Musik und Geräusche rechnen, Bilder überblenden, Schrift setzen.
    python art/trailer.py ton            Tonspur -> cache/trailer/ton.wav
    python art/trailer.py bild           alles zusammen -> cache/trailer/trailer.mp4
Vorher die Bilder rendern, siehe BILDER unten (skald film)."""

import sys

from trailer import bild, ton

if __name__ == "__main__":
    for a in sys.argv[1:] or ["ton", "bild"]:
        {"ton": ton, "bild": bild}[a]()
