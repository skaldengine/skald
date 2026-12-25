import figure

import sys
import time

from figure import build
from waechter import R

if __name__ == "__main__":
    t = time.time()
    build("f", "waechter", R, sys.argv[1:])
    print("%.0f s" % (time.time() - t))
