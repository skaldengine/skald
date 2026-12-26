import json, sys
text = open(sys.argv[1]).read()
d = json.loads(text[text.index("{"):])
d = d.get("result", d)
def spot(name, cam, target):
    print(name, ",".join(f"{v:.1f}" for v in cam), ",".join(f"{v:.1f}" for v in target))
for k in d["lakes"][:1]:
    x, z = k["at"]
    r = (k["area"] * 10000 / 3.14) ** 0.5
    spot("lake", (x, k["level"] + 4, z + r * 0.8), (x, k["level"], z - r * 0.3))
for r in d["rivers"][:1]:
    a, b = r["from"], r["to"]
    f = r["falls"][0] if r["falls"] else r["to"]
    x, z = f["at"]
    spot("river", (x + 6, f["height"] + 6, z + 22), (x, f["height"], z))
