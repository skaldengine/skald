"""Gelände von Weltenflug: Tal, Flusseis, Bergkranz und Laufhöhen. -> cache/art/models/{tal,flusseis,talberge}.skraw,
cache/art/tal.hgt.  python art/tal.py"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import tal

if __name__ == "__main__":
    A = sys.argv[1:] or ["hoehen", "eis", "berge", "boden"]
    for n in A:
        getattr(tal, n)()
