"""Baut alle Modelle des Autos nach games/labor/models. `python bauen.py [raeder|auto …] [--nach ordner]`"""

import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "..")]
import skraw

to = os.path.join(HERE, "..", "..", "..", "games", "labor", "models")
args = sys.argv[1:]
if "--nach" in args:
    k = args.index("--nach")
    to = args[k + 1]
    del args[k : k + 2]
want = args or ["raeder", "auto"]


def write(name, parts):
    skraw.write(os.path.join(to, f"fahrzeug_{name}.skraw"), [skraw.Part("fahrzeug_" + m, q.pos, q.nrm, q.tri, q.uv) for m, q in parts])


if "raeder" in want:
    import raeder

    for name, r, w, deep in (("rad_v", 0.343, 0.265, 0.050), ("rad_h", 0.361, 0.325, 0.085)):
        parts, x = raeder.wheel(r, w, deep)
        write(name, parts)
        body, pins, line = raeder.caliper(x, name == "rad_v")
        write(name.replace("rad", "sattel"), [("caliper", body), ("nut", pins), ("trim", line)])
if "auto" in want:
    import anbau, bleche, innen

    write("auto", [(m, q.both()) for (_, m), q in bleche.build().items()] + anbau.build() + innen.build())
if "test" in want:
    import anbau, innen

    write("rest", anbau.build() + innen.build())
