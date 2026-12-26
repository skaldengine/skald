import sys
from multiprocessing import Pool

from sound import JOBS, job

if __name__ == "__main__":
    want = sys.argv[1:]
    ks = [k for k in JOBS if not want or any(k.startswith(w) for w in want)]
    ks.sort(key=lambda k: not k.startswith("music"))
    with Pool(8) as p:
        for k in p.imap_unordered(job, ks):
            print(k, flush=True)
