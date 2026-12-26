import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path[:0] = [ROOT + "/art", HERE]
import figure
import wood
import walls
import skraw
import weapons

SHAPES = dict(
    rampart0=lambda: walls.rampart(11),
    rampart1=lambda: walls.rampart(23),
    breach=walls.breach,
    corner=walls.corner,
    gatehouse=walls.gatehouse,
    stairs=walls.stairs,
    jetty=wood.jetty,
    wing=wood.wing,
    roof=wood.roof,
    desk=wood.desk,
    sealstone=wood.sealstone,
    speer=weapons.speer,
    sword=weapons.sword,
    arc=weapons.arc,
    arrow=weapons.arrow,
    helm=weapons.helm,
    quiver=weapons.quiver,
)


def form(n):
    t = SHAPES[n]()
    skraw.write(f"{ROOT}/tests/lab/models/ai_{n}.skraw", t if isinstance(t, list) else [t])


if __name__ == "__main__":
    import multiprocessing as mp

    A = sys.argv[1:]
    L = [n for n in SHAPES if not A or n in A]
    if L:
        with mp.Pool(min(4, len(L))) as p:
            p.map(form, L, 1)
    if not A or "ground" in A:
        import landform

        landform.make()
    if not A or "body" in A:
        import body

        body.make()
    if not A or "lend" in A:
        import lend

        for n in lend.NAMES:
            lend.loan(n)
