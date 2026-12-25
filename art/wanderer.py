import figure

import sys
import time

from figure import build
from wanderer import R

if __name__ == "__main__":
    t = time.time()
    build("w", "wanderer", R, sys.argv[1:])
    print("%.0f s" % (time.time() - t))
