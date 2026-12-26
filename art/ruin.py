import figure

import multiprocessing as mp
import sys

from figure import build
from ruin import NoRig, STONES, job

if __name__ == "__main__":
    A = sys.argv[1:]
    ok = lambda n: not A or any(n.startswith(a) for a in A)
    if ok("glacier"):
        build("k", "glacier", NoRig)
    J = [("s", n) for n in STONES if ok(n)] + [
        ("b", b)
        for b in (
            ("pine0", 3, 9.5, 1.0),
            ("pine1", 8, 7.2, 1.15),
            ("pine2", 14, 12.0, 0.85),
            ("pine3", 21, 4.2, 1.25),
        )
        if ok(b[0])
    ]
    if J:
        with mp.Pool(min(9, len(J))) as p:
            for n, t in p.imap_unordered(job, J):
                print("  %-10s %.0f s" % (n, t), flush=True)
