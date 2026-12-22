"""Steinbrücke, Wachturm und Burg von Weltenflug.  python art/burg.py [Name …]"""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from burg import J, job
from dorf import lauf

if __name__ == "__main__":
    lauf(J, job)
