"""Kürzt eine Schrift auf das, was der Editor schreibt: ohne den Bereich für eigene Zeichen, dort liegen die Symbole.
python crates/skald-editor/assets/fonts.py <original.ttf> <ziel.ttf>"""
import sys
from fontTools import subset
from fontTools.ttLib import TTFont

font = TTFont(sys.argv[1])
keep = [c for c in font.getBestCmap() if c < 0x2C00 or 0x2E00 <= c < 0xE000 or 0xFB00 <= c < 0x10000]
o = subset.Options(layout_features=["kern", "mark", "mkmk", "ccmp", "calt", "liga", "tnum"], name_IDs=["*"],
                   notdef_outline=True)
s = subset.Subsetter(o)
s.populate(unicodes=keep)
s.subset(font)
font.save(sys.argv[2])
