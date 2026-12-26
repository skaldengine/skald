o = []


def field(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return '"' + v + '"'
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {field(x)}" for k, x in v.items()) + " }"
    if isinstance(v, (list, tuple)):
        return "[" + ", ".join(field(x) for x in v) + "]"
    return f"{round(float(v), 3):g}"


def ding(art="object", **k):
    o.append(f"[[{art}]]")
    o.extend(f"{a} = {field(v)}" for a, v in k.items())


def title(t):
    o.append(f"\n# ---------------- {t}")


def lose(model, textile, form, size, offset, mass, pos, rot=(0, 0, 0), **k):
    c = dict(shape=form, size=size, offset=offset, material=textile)
    ding(model=model, pos=pos, rot=rot, body=dict(mass=mass), collider=c, **k)
