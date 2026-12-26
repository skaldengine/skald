import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "..")]
import skraw

to = os.path.join(HERE, "..", "..", "..", "tests", "lab", "models")
args = sys.argv[1:]
if "--after" in args:
    k = args.index("--after")
    to = args[k + 1]
    del args[k : k + 2]
want = args or ["wheels", "auto"]


def write(name, parts):
    skraw.write(
        os.path.join(to, f"vehicle_{name}.skraw"),
        [skraw.Part("vehicle_" + m, q.pos, q.nrm, q.tri, q.uv) for m, q in parts],
    )


if "wheels" in want:
    import wheels

    for name, r, w, deep in (("wheel_v", 0.343, 0.265, 0.050), ("wheel_h", 0.361, 0.325, 0.085)):
        parts, x = wheels.wheel(r, w, deep)
        write(name, parts)
        body, pins, line = wheels.caliper(x, name == "wheel_v")
        write(name.replace("wheel", "saddle"), [("caliper", body), ("nut", pins), ("trim", line)])
if "auto" in want:
    import annex, metals, inside

    out = annex.build()
    for name, parts in inside.build().items():
        out[name] = out.get(name, []) + parts
    for (sheet, m), q in metals.build().items():
        name = "nose" if sheet == "nose" else {"tail": "back", "glass": "discs"}.get(m, "auto")
        whole = q.both()
        if m == "number":
            whole.uv[len(q.uv) :, 0] = 1 - q.uv[:, 0]
        out[name] = [(m, whole)] + out.get(name, [])
    front = [p for p in out["auto"] if p[0] == "lamp"]
    out["auto"] = [p for p in out["auto"] if p[0] != "lamp"]
    out["light"] = front
    for name, parts in out.items():
        write(name, parts)
