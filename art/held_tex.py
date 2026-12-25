import held_form

import sys

from held_tex import GEKACHELT

if __name__ == "__main__":
    import time

    for f in GEKACHELT:
        if len(sys.argv) < 2 or f.__name__ in sys.argv[1:]:
            t = time.time()
            f()
            print(f.__name__, "%.1f s" % (time.time() - t), flush=True)
