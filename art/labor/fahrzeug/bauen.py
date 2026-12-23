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
    skraw.write(
        os.path.join(to, f"fahrzeug_{name}.skraw"),
        [skraw.Part("fahrzeug_" + m, q.pos, q.nrm, q.tri, q.uv) for m, q in parts],
    )


if "raeder" in want:
    import raeder

    for name, r, w, deep in (("rad_v", 0.343, 0.265, 0.050), ("rad_h", 0.361, 0.325, 0.085)):
        parts, x = raeder.wheel(r, w, deep)
        write(name, parts)
        body, pins, line = raeder.caliper(x, name == "rad_v")
        write(name.replace("rad", "sattel"), [("caliper", body), ("nut", pins), ("trim", line)])
if "auto" in want:
    import anbau, bleche, innen

    out = anbau.build()
    for name, parts in innen.build().items():
        out[name] = out.get(name, []) + parts
    for (sheet, m), q in bleche.build().items():
        # Der Bug kann abgehen, die Rückleuchten hellen beim Bremsen auf, von innen sieht man keine Scheiben
        name = "bug" if sheet == "nose" else {"tail": "rueck", "glass": "scheiben"}.get(m, "auto")
        whole = q.both()
        if m == "number":
            # Auf der anderen Seite liest man in die andere Richtung
            whole.uv[len(q.uv) :, 0] = 1 - q.uv[:, 0]
        out[name] = [(m, whole)] + out.get(name, [])
    front = [p for p in out["auto"] if p[0] == "lamp"]
    out["auto"] = [p for p in out["auto"] if p[0] != "lamp"]
    out["licht"] = front
    for name, parts in out.items():
        write(name, parts)
