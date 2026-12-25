import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import leise

import time

import skraw
from pflanzen import J, OUT, TEX

if __name__ == "__main__":
    A = sys.argv[1:] or list(TEX) + list(J)
    for a in A:
        t = time.time()
        if a in TEX and not (a in J):
            TEX[a]()
        else:
            skraw.write(os.path.join(OUT, a + ".skraw"), J[a]())
        print("  ", a, "%.1f s" % (time.time() - t), flush=True)
