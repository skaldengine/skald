import hero_form

import sys

from hero_tex import TILED

if __name__ == "__main__":
    import time

    for f in TILED:
        if len(sys.argv) < 2 or f.__name__ in sys.argv[1:]:
            t = time.time()
            f()
            print(f.__name__, "%.1f s" % (time.time() - t), flush=True)
