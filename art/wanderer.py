"""Der Wanderer: Kapuze, Umhang, Lederwams, Fellkragen. Aufruf: python art/wanderer.py [Teile, die neu gebaut werden
sollen]"""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import sys
import time

from figure import build
from wanderer import R

if __name__ == "__main__":
    t = time.time()
    build("w", "wanderer", R, sys.argv[1:])
    print("%.0f s" % (time.time() - t))
