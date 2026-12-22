"""Arena von Winterwacht: Steinkreis, gepflasterter Platz mit Bannkreis, Tor, Mauern, Feuerschalen, Relikte.  python
art/arena.py [Name …]"""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import sys

from arena import J, job

if __name__ == "__main__":
    import multiprocessing as mp

    A = sys.argv[1:]
    L = [n for n in ["platz", "tor"] + [k for k in J if k != "tor"] if not A or any(n.startswith(a) for a in A)]
    with mp.Pool(min(9, len(L))) as p:
        for n, t in p.imap_unordered(job, L):
            print("  %-10s %.0f s" % (n, t), flush=True)
