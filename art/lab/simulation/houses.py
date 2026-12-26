import sys
import numpy as np
from components import woodstack
from timbering import house
from form import Form
from houses_land import wing, yard, woodcutter, mill, shepherd
from houses_town import baker, brauer, well, heiler, church, market, school, sentry, weber, inn
from masonry import bridge, pillar, townwall, towntower, gate

LIVE = [
    (8, 9, 2, False, "a", "brick", "a", 50, "plaster", 1, 0),
    (8, 9, 2, True, "b", "brick", "b", 54, "plaster", 0, 0),
    (8, 9, 2, True, "c", "brick", "c", 52, "rampart", 0, 0.35),
    (8, 9, 2, False, "d", "brick", "b", 48, "rampart", 2, 0),
    (8, 9, 2, True, "e", "brick", "a", 56, "plaster", 0, 0),
    (8, 9, 2, False, "b", "brick", "c", 52, "plaster", 0, 0.45),
    (8, 9, 2, False, "f", "brick", "a", 50, "plaster", 2, 0),
    (8, 9, 2, True, "a", "brick", "c", 55, "rampart", 0, 0),
]
BIG = [
    (10, 11, 3, True, "a", "brick", "b", 54, "rampart", 0, 0),
    (10, 11, 3, False, "c", "brick", "a", 50, "rampart", 3, 0),
    (10, 11, 3, True, "d", "brick", "c", 52, "plaster", 0, 0.3),
    (10, 11, 3, False, "e", "brick", "b", 52, "plaster", 2, 0.4),
]


def live(z, seed):
    f = Form(seed)
    b, t, stock, gable, plaster, brick, shutter, steep, bottom, dormers, hip = z
    house(
        f,
        b - 0.7,
        t - 1.0,
        stock,
        gable,
        "plaster_" + plaster,
        brick,
        "shutter_" + shutter,
        steep,
        0.3,
        bottom,
        seed,
        dormers,
        hip,
    )
    r = np.random.default_rng(seed)
    if r.random() < 0.6:
        x = r.uniform(-0.25, 0.25) * b
        f.casing("boards", (x, 0.45, -t / 2 + 0.25), (0.7, 0.04, 0.17))
        for s in (-1, 1):
            f.casing("boards", (x + s * 0.55, 0.2, -t / 2 + 0.25), (0.05, 0.22, 0.15))
    if r.random() < 0.7:
        woodstack(f, r.uniform(-0.2, 0.2) * b, t / 2 - 0.05, 1.8, 4)
    return f


EVERYTHING = {f"house_{i}": (lambda i=i: live(LIVE[i], 11 + i)) for i in range(len(LIVE))}
EVERYTHING |= {f"big_{i}": (lambda i=i: live(BIG[i], 31 + i)) for i in range(len(BIG))}
EVERYTHING |= {f"yard_{i}": (lambda i=i: yard(i + 1)) for i in range(4)}
EVERYTHING |= {f"shepherd_{i}": (lambda i=i: shepherd(i + 3)) for i in range(2)}
EVERYTHING |= {f"baker_{i}": (lambda i=i: baker(i + 4)) for i in range(2)}
EVERYTHING |= {f"weber_{i}": (lambda i=i: weber(i + 6)) for i in range(2)}
EVERYTHING |= {f"wood_{i}": (lambda i=i: woodcutter(i + 2)) for i in range(2)}
EVERYTHING |= {f"innkeeper_{i}": (lambda i=i: inn(i + 8)) for i in range(2)}
EVERYTHING |= dict(mill=lambda: mill(3), wing=wing, brauer=lambda: brauer(9), market=lambda: market(2),
              well=lambda: well(4), school=lambda: school(12), heiler=lambda: heiler(13), sentry=lambda: sentry(14),
              gate=lambda: gate(15), church=lambda: church(16), bridge=bridge, pillar=pillar,
              townwall=townwall, towntower=towntower)

if __name__ == "__main__":
    for n, g in EVERYTHING.items():
        if len(sys.argv) < 2 or n in sys.argv[1:]:
            g().emit(n)
