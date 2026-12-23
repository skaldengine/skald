"""Zeilen einer Szene: Tabellen, Überschriften, lose Dinge."""

o = []


def feld(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return '"' + v + '"'
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {feld(x)}" for k, x in v.items()) + " }"
    if isinstance(v, (list, tuple)):
        return "[" + ", ".join(feld(x) for x in v) + "]"
    return f"{round(float(v), 3):g}"


def ding(art="entity", **k):
    o.append(f"[[{art}]]")
    o.extend(f"{a} = {feld(v)}" for a, v in k.items())


def titel(t):
    o.append(f"\n# ---------------- {t}")


def lose(model, stoff, form, groesse, versatz, masse, pos, rot=(0, 0, 0), **k):
    c = dict(shape=form, size=groesse, offset=versatz, material=stoff)
    ding(model=model, pos=pos, rot=rot, mass=masse, collider=c, **k)
