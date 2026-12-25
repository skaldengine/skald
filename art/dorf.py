"""Blockhäuser und Kleinkram des Dorfs von Weltenflug.  python art/dorf.py [Name …]"""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from dorf import J, job, lauf

if __name__ == "__main__":
    lauf(J, job)
