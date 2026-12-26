import os
import time

import skraw
from figure import OUT
from .dragons import mast, gate
from .rock import icefall, cliff
from .yard import lights, sheep, stump
from .shore import boot, fishrack, sled
from .windmill import wing, mill

J = dict(
    cliff0=lambda: cliff(3, 4.6, 6.5, 2.6),
    cliff1=lambda: cliff(14, 3.4, 8.5, 2.7),
    cliff2=lambda: cliff(27, 5.4, 4.6, 3.0),
    icefall=icefall,
    mill=mill,
    wing=wing,
    mast=mast,
    woodgate=gate,
    lights0=lambda: lights(1),
    lights1=lambda: lights(5, 14.0, 11),
    boot=boot,
    sled=sled,
    fishrack=fishrack,
    stump=stump,
    sheep0=lambda: sheep(2),
    sheep1=lambda: sheep(5),
)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)
