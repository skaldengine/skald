from raven import *
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
import os

H = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "")
f = TTFont(H + "crates/skald-editor/assets/Inter.ttf")
if "fvar" in f:
    print([(a.axisTag, a.minValue, a.maxValue) for a in f["fvar"].axes])
    f = instantiateVariableFont(
        f,
        {
            a.axisTag: min(a.maxValue, {"wght": 750, "opsz": 32}.get(a.axisTag, a.defaultValue))
            for a in f["fvar"].axes
        },
    )


def word(t, x, y, h, run=-0.018):
    g = f.getGlyphSet()
    c = f.getBestCmap()
    u = f["head"].unitsPerEm
    k = h / f["OS/2"].sxHeight
    o = ""
    for z in t:
        n = c[ord(z)]
        p = SVGPathPen(g, lambda v: f"{v:.2f}".rstrip("0").rstrip("."))
        g[n].draw(TransformPen(p, (k, 0, 0, -k, x, y)))
        o += p.getCommands()
        x += (g[n].width + run * u) * k
    return o, x


d = route(raven(mouth=False))
G = "#F2A541"
K = "#0F1217"
W = "#F4EFE6"
S = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="{}">{}</svg>\n'
m = lambda c, t="": f'<path{t} fill-rule="evenodd" fill="{c}" d="{d}"/>'
small = ' transform="translate(128 128) scale(.86) translate(-128 -128)"'
w, x = word("skald", 262, 176, 96)
A = {
    "logo.svg": S.format("0 0 256 256", m(G)),
    "icon.svg": S.format("0 0 256 256", f'<rect width="256" height="256" rx="58" fill="{K}"/>' + m(G, small)),
    "logo-wide-dark.svg": S.format(f"0 0 {x+14:.0f} 256", m(G) + f'<path fill="{W}" d="{w}"/>'),
    "logo-wide-light.svg": S.format(f"0 0 {x+14:.0f} 256", m(K) + f'<path fill="{K}" d="{w}"/>'),
}
os.makedirs("finished", exist_ok=True)
for n, t in A.items():
    open("finished/" + n, "w", encoding="utf-8", newline="\n").write(t)
    print(n, len(t))
i = lambda n, s: f'<img src="{H}cache/logo/finished/{n}" style="height:{s}px">'
h = (
    f'<!doctype html><meta charset=utf-8><body style="margin:0;font:14px sans-serif">'
    f'<div style="background:{K};padding:48px;display:flex;align-items:center;gap:56px">'
    f'{i("logo.svg",360)}{i("logo-wide-dark.svg",170)}</div>'
    f'<div style="background:{W};padding:36px 48px;display:flex;align-items:center;gap:40px">'
    f'{i("logo-wide-light.svg",120)}'
    + "".join(i("icon.svg", s) for s in (128, 64, 32, 16))
    + "</div>"
)
open("leaf.html", "w", encoding="utf-8").write(h)
