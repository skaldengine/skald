"""Was die Welt von Weltenflug füllt: Klippen, Eisfall, Windmühle, Dorftor, Drachenmasten, Lichterketten, Boot,
Schlitten, Fischgestell, Tiere.
python art/deko.py [Name …]"""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from deko import J, job
from dorf import lauf

if __name__ == "__main__":
    lauf(J, job)
