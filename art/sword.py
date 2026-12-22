"""Builds the sword (geometry + hand-made textures/materials) -> cache/sword.blend
Sword space: +X = blade tip, Y = cross-guard, Z = flat of the blade. Modelled in cm, stored in m."""

import sys, os

sys.path.insert(0, os.path.dirname(__file__))
from lib import *

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
bpy.ops.wm.read_factory_settings(use_empty=True)
C = new_coll("SWORD")
CM = 0.01


# =============================================================== TEXTURE: blade engraving
def seg_d(X, Y, a, b):
    ax, ay = a
    dx, dy = b[0] - ax, b[1] - ay
    t = np.clip(((X - ax) * dx + (Y - ay) * dy) / (dx * dx + dy * dy), 0, 1)
    return np.hypot(X - ax - t * dx, Y - ay - t * dy)


TX0, TX1, TY = 0.0, 72.0, 1.6  # cm covered by the texture
W, H = 12288, 544
gold = np.zeros((H, W), np.float32)
height = np.zeros((H, W), np.float32)
dark = np.zeros((H, W), np.float32)
xs = (np.arange(W) + 0.5) / W * (TX1 - TX0) + TX0
ys = ((np.arange(H) + 0.5) / H * 2 - 1) * TY
X, Y = np.meshgrid(xs.astype(np.float32), ys.astype(np.float32))
px = (TX1 - TX0) / W


def cov(d):
    return np.clip(0.5 - d / px / 1.5, 0, 1)


def stroke(d, w, sl=np.s_[:, :], groove=0.028):
    """gold inlay stroke of half width w with a blackened groove around it"""
    g = cov(d - w)
    k = np.clip(cov(d - w - groove) - g, 0, 1)
    gold[sl] = np.maximum(gold[sl], g)
    dark[sl] = np.maximum(dark[sl] * (1 - g), k)
    height[sl] = np.where(
        d < w, np.sqrt(np.clip(1 - (d / w) ** 2, 0, 1)) * 0.9, np.where(d < w + groove, -1, height[sl])
    )


FULL_END = 62.0


def fuller_hw(x):  # half width of the fuller
    return 0.82 * np.sqrt(np.clip((FULL_END - x) / 3.2, 0, 1) * (2 - np.clip((FULL_END - x) / 3.2, 0, 1)))


# border lines that follow the fuller and meet in a point behind it
fh = 0.82 * np.sqrt(np.clip((FULL_END + 2.4 - xs) / 6, 0, 1) * (2 - np.clip((FULL_END + 2.4 - xs) / 6, 0, 1)))
for off, w in ((0.17, 0.034), (0.30, 0.014)):
    d = np.abs(np.abs(Y) - (fh + off)[None])
    d = np.where(X > FULL_END + 2.35, 9, d)
    stroke(d.astype(np.float32), w)
# braid
a, b = np.searchsorted(xs, [7.2, 27.0])
sl = np.s_[:, a:b]
x = X[sl]
y = Y[sl]
P = 3.6
A = 0.43
env = sstep(7.2, 7.9, x) * sstep(27.0, 26.3, x)
wd = 0.105
D = []
Z = []
for k in range(3):
    th = 2 * np.pi * (x / P + k / 3)
    yk = A * env * np.sin(th)
    dy = A * env * 2 * np.pi / P * np.cos(th)
    D.append(np.abs(y - yk) / np.sqrt(1 + dy**2))
    Z.append(np.sin(2 * th + 0.0))
D = np.stack(D)
Z = np.stack(Z)
order = np.argsort(Z, 0)
g = np.zeros_like(x)
k_ = np.zeros_like(x)
h_ = np.zeros_like(x)
for r in range(3):
    d = np.take_along_axis(D, order[r : r + 1], 0)[0]
    ins = cov(d - wd)
    outl = cov(d - wd - 0.035)
    g = g * (1 - outl) + ins
    k_ = np.maximum(k_ * (1 - ins), outl - ins)
    prof = np.sqrt(np.clip(1 - (d / wd) ** 2, 0, 1))
    prof -= 0.45 * np.exp(-((d / 0.022) ** 2))  # centre groove in every strand
    h_ = np.where(d < wd, prof, np.where(d < wd + 0.035, -1, h_))
m = env > 0.02
gold[sl] = np.maximum(gold[sl], np.clip(g, 0, 1) * m)
dark[sl] = np.maximum(dark[sl], k_ * m)
height[sl] = np.where((h_ != 0) & m, h_, height[sl])
# dots in the eyes of the braid
for i in range(40):
    cx = 7.2 + P / 12 + i * P / 6
    if cx > 26.6:
        break
    for sg in (1, -1):
        cy = sg * 0.60
        i0, i1 = np.searchsorted(xs, [cx - 0.3, cx + 0.3])
        s2 = np.s_[:, i0:i1]
        if i % 2 == (sg > 0):
            stroke(np.hypot(X[s2] - cx, Y[s2] - cy), 0.045, s2)


# glyphs (own invented alphabet) --------------------------------------------------
def dia(cx, cy, r):
    return [
        ((cx, cy + r), (cx + r * 0.7, cy)),
        ((cx + r * 0.7, cy), (cx, cy - r)),
        ((cx, cy - r), (cx - r * 0.7, cy)),
        ((cx - r * 0.7, cy), (cx, cy + r)),
    ]


GL = [
    [((-0.2, -1), (-0.2, 1)), ((-0.2, 1), (0.4, 0.5)), ((-0.2, 0.3), (0.4, -0.2))],
    [((-0.4, -1), (-0.4, 1)), ((0.4, -1), (0.4, 1)), ((-0.4, 1), (0.4, 0.1)), ((0.4, 1), (-0.4, 0.1))],
    [((0, -1), (0, -0.38)), ((0, 0.38), (0, 1))] + dia(0, 0, 0.38),
    [((-0.3, -1), (-0.3, 1)), ((-0.3, 0.55), (0.35, 0)), ((0.35, 0), (-0.3, -0.55))],
    [((0, -1), (0, 1)), ((-0.4, 0.1), (0.4, 0.6)), ((-0.4, -0.6), (0.4, -0.1))],
    [((-0.3, -1), (-0.3, 1)), ((-0.3, 1), (0.3, 0.55)), ((0.3, 0.55), (-0.3, 0.1)), ((-0.3, 0.1), (0.35, -1))],
    [((-0.35, 1), (0.35, 0)), ((0.35, 0), (-0.35, -1)), ((-0.35, 0.35), (-0.35, -0.35))],
    [((-0.4, -1), (0, 1)), ((0, 1), (0.4, -1)), ((-0.22, -0.2), (0.22, -0.2))],
    [((-0.35, -1), (-0.35, 1)), ((0.35, -1), (0.35, 1)), ((-0.35, 0.35), (0.35, -0.35))],
    [((0, -1), (0, 0.3)), ((-0.4, 1), (0, 0.3)), ((0.4, 1), (0, 0.3)), ((-0.3, -0.4), (0.3, -0.4))],
]
seq = [0, 5, 2, 7, 1, 3, 6, 8, 4, 9, 2, 0]
cx = 30.6


def sep(cx, r=0.2):
    i0, i1 = np.searchsorted(xs, [cx - 0.6, cx + 0.6])
    s2 = np.s_[:, i0:i1]
    stroke(np.maximum(np.abs(X[s2] - cx) * 1.25 + np.abs(Y[s2]) - r, 0), 0.02, s2)
    for q in (0.42, -0.42):
        stroke(np.hypot(X[s2] - cx, Y[s2] - q), 0.045, s2)


sep(28.3, 0.3)
sep(7.15, 0.24)
sep(26.95, 0.24)
for i, gi in enumerate(seq):
    i0, i1 = np.searchsorted(xs, [cx - 0.8, cx + 0.8])
    s2 = np.s_[:, i0:i1]
    d = np.min(
        [seg_d(X[s2], Y[s2], (cx + p[0] * 0.72, p[1] * 0.52), (cx + q[0] * 0.72, q[1] * 0.52)) for p, q in GL[gi]], 0
    )
    stroke(d, 0.062, s2)
    cx += 1.12
    sep(cx, 0.1)
    cx += 1.12
# flourish at the end
i0, i1 = np.searchsorted(xs, [57.0, 71.5])
s2 = np.s_[:, i0:i1]
xx = X[s2]
yy = np.abs(Y[s2])
stroke(
    np.abs(yy - 0.24 * np.sin(np.clip((xx - 57.4) / 1.7, 0, 2) * np.pi) * (1 - (xx - 57.4) / 6))
    + np.where((xx < 57.4) | (xx > 60.8), 9, 0),
    0.04,
    s2,
)
stroke(np.maximum(yy - 0.07 * np.clip((70.5 - xx) / 6, 0, 1), 0) + np.where((xx < 64.9) | (xx > 70.5), 9, 0), 0.012, s2)
sep(63.6, 0.2)
# flame tongues outside of the border near the guard
for i in range(16):
    c = 6.6 + i * 0.82
    r = 0.30 * (1 - i / 18)
    i0, i1 = np.searchsorted(xs, [c - 0.5, c + 1.0])
    s2 = np.s_[:, i0:i1]
    t = np.clip((np.abs(Y[s2]) - 1.14) / r, 0, 1)
    d = np.abs(X[s2] - c - 0.45 * t**1.6 * r / 0.3) - (1 - t) * 0.13
    stroke(np.maximum(np.maximum(d, 0), np.maximum(1.14 - np.abs(Y[s2]), np.abs(Y[s2]) - 1.14 - r)), 0.012, s2)
img = bpy.data.images.new("blade_engraving", W, H, alpha=False, float_buffer=True)
img.colorspace_settings.name = "Non-Color"
buf = np.ones((H, W, 4), np.float32)
buf[..., 0] = gold
buf[..., 1] = height * 0.5 + 0.5
buf[..., 2] = dark
img.pixels.foreach_set(buf.ravel())
img.filepath_raw = ROOT + "/textures/blade_engraving.exr"
img.file_format = "OPEN_EXR"
img.save()


# =============================================================== MATERIALS
def gold_mat():
    s = Sh("OldGold")
    o = s.obj()
    cav = s.attr("cav")
    en = s.attr("enam")
    big = s.noise(o, 60, 5, 0.6)
    fine = s.noise(o, 900, 4, 0.65)
    mid = s.noise(o, 260, 4, 0.6)
    dirt = s.m("ADD", s.ramp(cav, 0.0, -0.028, 0, 1), s.m("MULTIPLY", s.ramp(big, 0.52, 0.72), 0.30), clamp=True)
    dirt = s.m("MULTIPLY", dirt, s.ramp(mid, 0.25, 0.5, 0.45, 1), clamp=True)
    wear = s.ramp(cav, 0.008, 0.035)
    col = s.mix(s.ramp(big, 0.35, 0.65), (0.86, 0.53, 0.17), (0.72, 0.47, 0.16))
    col = s.mix(wear, col, (1.0, 0.73, 0.34))
    col = s.mix(dirt, col, (0.045, 0.028, 0.014))
    scr = s.m(
        "ADD",
        s.ramp(s.noise(s.map(o, (1, 9, 3), rot=(0, 0, 0.5)), 420, 2, 0.5), 0.66, 0.74),
        s.ramp(s.noise(s.map(o, (8, 1, 2), rot=(0, 0, -0.35)), 380, 2, 0.5), 0.67, 0.75),
    )
    rough = s.m("ADD", s.ramp(s.noise(o, 140, 5, 0.65), 0.3, 0.7, 0.17, 0.36), s.m("MULTIPLY", dirt, 0.35))
    rough = s.m("SUBTRACT", rough, s.m("MULTIPLY", wear, 0.07))
    # enamel: deep blue vitreous glass with darker rims and tiny flecks
    ecol = s.mix(s.ramp(s.noise(o, 220, 4, 0.6), 0.35, 0.7), (0.007, 0.032, 0.15), (0.02, 0.10, 0.34))
    ecol = s.mix(s.ramp(s.voro(o, 2600), 0.10, 0.05), ecol, (0.10, 0.26, 0.5))
    e = s.ramp(en, 0.35, 0.65)
    col = s.mix(e, col, ecol)
    h = s.m("ADD", s.m("MULTIPLY", fine, 0.45), s.m("MULTIPLY", mid, 1.0))
    h = s.m("SUBTRACT", h, s.m("MULTIPLY", scr, 0.55))
    b = s.bump(h, 0.00011, s.m("SUBTRACT", 1, s.m("MULTIPLY", e, 0.8)))
    s.p(
        Base_Color=col,
        Metallic=s.m("SUBTRACT", 1, s.m("MAXIMUM", e, s.m("MULTIPLY", dirt, 0.55))),
        Roughness=s.mixf(e, rough, 0.2),
        Normal=b,
        Coat_Weight=e,
        Coat_Roughness=0.05,
    )
    return s.mat


def steel_mat():
    s = Sh("Steel")
    o = s.obj()
    uv = s.n("TexCoord", out="UV")
    im = s.N.new("ShaderNodeTexImage")
    im.image = img
    im.interpolation = "Cubic"
    im.extension = "EXTEND"
    s.L.new(uv, im.inputs[0])
    sp = s.N.new("ShaderNodeSeparateColor")
    s.L.new(im.outputs[0], sp.inputs[0])
    g, hh, dk = sp.outputs
    brush = s.noise(s.map(o, (6, 900, 900)), 1.0, 4, 0.6)
    brush2 = s.noise(s.map(o, (30, 3500, 900)), 1.0, 2, 0.6)
    # pattern-welded folds, faint
    warp = s.noise(s.map(o, (14, 40, 40)), 1, 4, 0.55)
    dam = s.n(
        "TexWave",
        dict(wave_type="BANDS", bands_direction="Y"),
        out="Fac",
        Vector=s.map(o, (3, 60, 60)),
        Scale=1.6,
        Distortion=9,
        Detail=4,
        Detail_Scale=1.3,
        Detail_Roughness=0.6,
    )
    fold = s.ramp(dam, 0.3, 0.7)
    inF = s.attr("fuller")
    scr = 0
    for r, sc in ((0.12, 330), (-0.2, 300), (0.7, 260), (-1.0, 240)):
        q = s.ramp(s.noise(s.map(o, (0.022, 1, 0.4), rot=(0, 0, r)), sc * 5, 1, 0.4), 0.71, 0.755)
        scr = s.m("ADD", q, scr) if scr else q
    scr = s.m("MULTIPLY", scr, s.ramp(s.noise(o, 22, 3), 0.42, 0.62), clamp=True)
    smudge = s.noise(o, 26, 6, 0.68, 0.6)
    col = s.mix(s.m("MULTIPLY", fold, 0.55), (0.74, 0.76, 0.79), (0.50, 0.53, 0.57))
    col = s.mix(s.m("MULTIPLY", inF, 0.5), col, (0.36, 0.39, 0.44))
    tar = s.m("MULTIPLY", s.ramp(s.noise(o, 75, 7, 0.7), 0.60, 0.74), 0.5)
    col = s.mix(tar, col, (0.20, 0.18, 0.17))
    col = s.mix(dk, col, (0.012, 0.010, 0.010))
    gcol = s.mix(s.ramp(s.noise(o, 300, 4), 0.35, 0.65), (1.0, 0.66, 0.24), (0.80, 0.46, 0.13))
    col = s.mix(g, col, gcol)
    ro = s.m("ADD", s.ramp(smudge, 0.3, 0.72, 0.13, 0.23), s.m("MULTIPLY", brush, 0.10))
    ro = s.m("ADD", ro, s.m("MULTIPLY", tar, 0.3))
    ro = s.m("ADD", ro, s.m("MULTIPLY", dk, 0.4))
    ro = s.m("ADD", ro, s.m("MULTIPLY", fold, 0.05))
    ro = s.mixf(g, ro, 0.22)
    h1 = s.m("ADD", s.m("MULTIPLY", brush, 0.5), s.m("MULTIPLY", brush2, 0.35))
    h1 = s.m("SUBTRACT", h1, s.m("MULTIPLY", scr, 1.3))
    h1 = s.m("ADD", h1, s.m("MULTIPLY", fold, 0.25))
    b = s.bump(h1, 0.000028)
    b = s.bump(hh, 0.00042, 1, b)
    # magic: the engraved grooves light up from the guard towards the tip (animated value nodes)
    fr = s.N.new("ShaderNodeValue")
    fr.name = "RuneFront"
    fr.outputs[0].default_value = 0
    st = s.N.new("ShaderNodeValue")
    st.name = "RuneGlow"
    st.outputs[0].default_value = 0
    sx = s.N.new("ShaderNodeSeparateXYZ")
    s.L.new(o, sx.inputs[0])
    lit = s.ramp(s.m("SUBTRACT", fr.outputs[0], sx.outputs[0]), 0, 0.07)
    edge = s.m(
        "ADD",
        1,
        s.m(
            "MULTIPLY",
            s.ramp(s.m("ABSOLUTE", s.m("SUBTRACT", s.m("SUBTRACT", fr.outputs[0], sx.outputs[0]), 0.05)), 0.06, 0),
            2.0,
        ),
    )
    s.p(
        Emission_Color=(0.015, 0.40, 1.0),
        Emission_Strength=s.m(
            "MULTIPLY",
            s.m(
                "MULTIPLY",
                s.m("MULTIPLY", dk, inF),
                s.m("MULTIPLY", s.m("MULTIPLY", lit, edge), s.ramp(sx.outputs[0], 0.272, 0.29, 0.4, 1)),
            ),
            st.outputs[0],
        ),
    )
    s.p(
        Base_Color=col,
        Metallic=s.m("SUBTRACT", 1, s.m("MULTIPLY", dk, 0.9)),
        Roughness=ro,
        Normal=b,
        Anisotropic=0.45,
        Tangent=s.n("Tangent", dict(direction_type="UV_MAP", uv_map="UVMap")),
    )
    return s.mat


def leather_mat():
    s = Sh("Leather")
    o = s.obj()
    cav = s.attr("cav")
    cells = s.voro(s.map(o, (1, 1, 1)), 950, "DISTANCE_TO_EDGE")
    cells2 = s.voro(o, 420, "DISTANCE_TO_EDGE")
    grain = s.m("ADD", s.ramp(cells, 0, 0.22), s.m("MULTIPLY", s.ramp(cells2, 0, 0.12), 0.7))
    wr = s.noise(s.map(o, (3, 1, 1)), 170, 5, 0.62, 0.8)
    wear = s.m("MULTIPLY", s.ramp(cav, 0.012, 0.05), s.ramp(s.noise(o, 160, 5, 0.7), 0.35, 0.62))
    big = s.noise(o, 45, 5)
    col = s.mix(s.ramp(big, 0.3, 0.7), (0.011, 0.010, 0.011), (0.030, 0.024, 0.021))
    col = s.mix(s.m("MULTIPLY", wear, 0.75), col, (0.16, 0.095, 0.055))
    col = s.mix(s.ramp(cav, 0, -0.05), col, (0.003, 0.003, 0.003))
    ro = s.m("ADD", s.ramp(s.noise(o, 80, 4), 0.3, 0.7, 0.36, 0.58), s.m("MULTIPLY", wear, 0.12))
    b = s.bump(s.m("ADD", s.m("MULTIPLY", grain, 0.5), s.m("MULTIPLY", wr, 1.6)), 0.00022)
    s.p(Base_Color=col, Roughness=ro, Normal=b, Specular_IOR_Level=0.55)
    return s.mat


def gem_mat():
    s = Sh("Gem")
    o = s.obj()
    v = s.noise(o, 190, 5, 0.6, 1.5)
    col = s.mix(s.ramp(v, 0.35, 0.68), (0.02, 0.50, 0.78), (0.25, 0.95, 0.95))
    s.p(
        Base_Color=col,
        Roughness=0.03,
        IOR=1.72,
        Transmission_Weight=0.86,
        Coat_Weight=0.6,
        Coat_Roughness=0.02,
        Emission_Color=s.mix(s.ramp(v, 0.4, 0.7), (0.0, 0.22, 0.62), (0.1, 0.85, 1.0)),
        Emission_Strength=0.38,
    )
    return s.mat


def foil_mat():
    s = Sh("GemFoil")
    s.p(Base_Color=(0.10, 0.60, 0.85), Metallic=1.0, Roughness=0.28)
    return s.mat


GOLD, STEEL, LEATHER, GEM = gold_mat(), steel_mat(), leather_mat(), gem_mat()


def add(name, vf, mat, **attrs):
    v, f = vf
    n = len(v)
    at = dict(cav=np.zeros(n), enam=np.zeros(n))
    at.update(attrs)
    return mesh_obj(name, np.asarray(v) * CM, f, mat, at, coll=C)


def blur(a, n0, n1):
    """box blur (twice); axis0 clamped, axis1 periodic"""
    for _ in range(2):
        k = 2 * n0 + 1
        p = np.pad(a, ((n0 + 1, n0), (0, 0)), mode="edge")
        c = np.cumsum(p, 0, dtype=np.float64)
        a = (c[k:] - c[:-k]) / k
        if n1:
            k = 2 * n1 + 1
            p = np.pad(a, ((0, 0), (n1 + 1, n1)), mode="wrap")
            c = np.cumsum(p, 1, dtype=np.float64)
            a = (c[:, k:] - c[:, :-k]) / k
    return a


# =============================================================== BLADE
L = 92.0
nx = 1700
x = np.concatenate([np.linspace(0, 78, 1250, endpoint=False), np.linspace(78, L, nx - 1250)])
w = 2.75 - 0.55 * (x / 80)
tip = np.clip((L - x) / 15.0, 0, 1)
w = w * np.where(tip < 1, (1 - (1 - tip) ** 2.1) ** 0.62, 1)
rn = np.random.RandomState(3)
nick = np.zeros((2, nx))
for k in range(26):
    c = rn.uniform(9, 84)
    nick[rn.randint(2)] += rn.uniform(0.008, 0.05) * np.exp(-(((x - c) / rn.uniform(0.04, 0.16)) ** 2))
T = (0.30 - 0.10 * x / 80) * np.clip(w / 2.0, 0, 1) ** 0.7
fhw = np.maximum(fuller_hw(x), 1e-3)
fhw = np.minimum(fhw, w * 0.6)
qa = np.linspace(0, 1, 32)
qb = np.linspace(0, 1, 18)[1:]
qc = np.linspace(0, 1, 22)[1:]
halfY = np.concatenate(
    [fhw[:, None] * qa, fhw[:, None] + (0.64 * w - fhw)[:, None] * qb, (0.64 * w)[:, None] + (0.36 * w)[:, None] * qc],
    1,
)


def zprof(yy):
    v = yy / w[:, None].clip(1e-4)
    Tn = T[:, None]
    z = np.where(
        v < 0.64,
        Tn * (1 - 0.30 * (v / 0.64) ** 1.6),
        Tn * 0.70 * (1 - (v - 0.64) / 0.36) + 0.010 * np.clip((v - 0.64) / 0.36, 0, 1),
    )
    dep = 0.15 * np.clip(fhw / 0.82, 0, 1)[:, None] * np.minimum(1, T[:, None] / 0.2)
    q = np.clip(yy / fhw[:, None], 0, 1)
    return np.minimum(z, z) - dep * (1 - q**2) ** 0.8


VV = (halfY / w[:, None].clip(1e-4)) ** 22
Zh = zprof(halfY)
nh = halfY.shape[1]
V = []
F = []
UV = []
FU = []
for sgz in (1, -1):
    y = np.concatenate(
        [
            -halfY[:, :0:-1] * (1 - (nick[0] / w.clip(0.2))[:, None] * VV[:, :0:-1]),
            halfY * (1 - (nick[1] / w.clip(0.2))[:, None] * VV),
        ],
        1,
    )
    z = np.concatenate([Zh[:, :0:-1], Zh], 1)
    X_ = np.broadcast_to(x[:, None], y.shape)
    F.append(grid_faces(nx, y.shape[1], off=sum(len(q) for q in V), flip=sgz < 0))
    V.append(np.stack([X_, y, z * sgz], -1).reshape(-1, 3))
    UV.append(np.stack([X_ / TX1, y / (2 * TY) + 0.5], -1).reshape(-1, 2))
    FU.append((np.abs(y) < fhw[:, None] * 0.99).astype(np.float32).ravel())
mesh_obj("Blade", np.vstack(V) * CM, [np.vstack(F)], STEEL, dict(fuller=np.concatenate(FU)), uv=np.vstack(UV), coll=C)

# =============================================================== GUARD BLOCK (SDF)
poly = np.array([(6.2, 0), (1.3, 3.35), (-1.7, 3.35), (-3.7, 1.95), (-3.7, -1.95), (-1.7, -3.35), (1.3, -3.35)], float)
e = np.roll(poly, -1, 0) - poly
nr = np.stack([e[:, 1], -e[:, 0]], 1)
nr /= np.linalg.norm(nr, axis=1)[:, None]
if np.dot(nr[0], poly[0]) < 0:
    nr = -nr
cs = (nr * poly).sum(1)


def inset(d):
    pts = []
    for i in range(len(poly)):
        j = (i - 1) % len(poly)
        pts.append(np.linalg.solve(np.array([nr[j], nr[i]]), [cs[j] - d, cs[i] - d]))
    return np.array(pts)


h = 0.022
ax = [np.arange(a, b, h, dtype=np.float32) for a, b in ((-3.95, 6.45), (-3.6, 3.6), (-0.02, 2.0))]
GX, GY = np.meshgrid(ax[0], ax[1], indexing="ij")
Lp = np.max([nr[i, 0] * GX + nr[i, 1] * GY - cs[i] for i in range(len(poly))], 0)
s = -Lp
GC = np.array([0.35, 0.0])  # gem centre


def ztop(s):
    st = lambda a: sstep(a - 0.045, a + 0.045, s)
    z = 1.05 * np.ones_like(s)
    z = z - 0.13 * st(0.26) + 0.36 * st(0.70)  # rim | channel 1 | ridge
    z = z - 0.13 * st(0.92) + 0.36 * st(1.32)  # channel 2 | ridge
    z = z - 0.10 * st(1.52) + 0.0 * s
    return z


def enam_of(s):
    return ((s > 0.28) & (s < 0.67) | (s > 0.94) & (s < 1.29)).astype(np.float32)


gr = np.hypot((GX - GC[0]) / 1.42, GY / 1.06)  # gem bezel (oval)
Z2 = ztop(s)
bez = 1.72 - 0.12 * sstep(1.0, 0.9, gr)
Z2 = np.where(gr < 1.22, np.maximum(Z2, bez * sstep(1.24, 1.16, gr) + Z2 * (1 - sstep(1.24, 1.16, gr))), Z2)
Z2 = np.where(gr < 1.02, Z2 - 1.0 * sstep(1.01, 0.97, gr), Z2)
Z2 += 0.035 * np.cos(np.arctan2(GY, GX - GC[0]) * 36) * sstep(1.05, 1.1, gr) * sstep(1.2, 1.15, gr)
F3 = np.empty((len(ax[0]), len(ax[1]), len(ax[2])), np.float32)
for k, zz in enumerate(ax[2]):
    side = (
        Lp
        + 0.10 * (np.exp(-(((zz - 0.62) / 0.05) ** 2)) + np.exp(-(((zz - 0.40) / 0.05) ** 2)))
        - 0.05 * np.exp(-(((zz - 0.0) / 0.22) ** 2))
    )
    cham = (Lp + zz - 1.05 + 0.05) * 0.7071
    F3[:, :, k] = np.maximum(np.maximum(side, cham), (zz - Z2) * 0.7)
full = np.concatenate([F3[:, :, :0:-1], F3], 2)[:, :, :]
v, f = sdf_mesh(full, h, (ax[0][0], ax[1][0], -(ax[2][-1])))
i = np.clip(((v[:, 0] - ax[0][0]) / h).round().astype(int), 0, len(ax[0]) - 1)
j = np.clip(((v[:, 1] - ax[1][0]) / h).round().astype(int), 0, len(ax[1]) - 1)
sv = s[i, j]
onTop = np.abs(np.abs(v[:, 2]) - Z2[i, j]) < 0.06
zb = blur(blur(Z2, 7, 0).T, 7, 0).T
cav = np.where(onTop, (Z2 - zb)[i, j] * 0.8, -0.02 * np.exp(-(((np.abs(v[:, 2]) - 0.51) / 0.1) ** 2)) * 2)
en = enam_of(sv) * onTop * (gr[i, j] > 1.23)
band = (np.abs(np.abs(v[:, 2]) - 0.51) < 0.075) * (~onTop)
add("GuardBlock", (v, f), GOLD, cav=np.where(en > 0, 0, cav), enam=np.maximum(en, band))
# rope + bead trims on the block
parts = []
for sg in (1, -1):
    q = inset(0.80)
    parts.append(
        rope(
            np.c_[
                resample(np.c_[q, 0 * q[:, :1]], 0.05, True)[:, :2],
                np.full(len(resample(np.c_[q, 0 * q[:, :1]], 0.05, True)), sg * 1.30),
            ],
            0.075,
            2,
            0.34,
            True,
        )
    )
    q = resample(np.c_[inset(0.13), np.zeros(7)], 0.155, True)
    q[:, 2] = sg * 1.055
    parts.append(beads(q, 0.062))
    t = np.linspace(0, 2 * np.pi, 60, endpoint=False)
    parts.append(
        beads(np.stack([GC[0] + 1.33 * 1.42 * np.cos(t), 1.33 * 1.06 * np.sin(t), np.full(60, sg * 1.56)], 1), 0.075)
    )
    for a in np.radians([35, 90, 145, 215, 270, 325]):  # claws
        d = np.array([np.cos(a) * 1.42, np.sin(a) * 1.06])
        pth = spline(
            [
                (GC[0] + d[0] * 1.12, d[1] * 1.12, sg * 1.5),
                (GC[0] + d[0] * 1.10, d[1] * 1.10, sg * 1.80),
                (GC[0] + d[0] * 0.98, d[1] * 0.98, sg * 1.93),
                (GC[0] + d[0] * 0.86, d[1] * 0.86, sg * 1.90),
            ],
            24,
        )
        parts.append(tube(pth, np.linspace(0.15, 0.085, 24), 14))
add("GuardTrim", merge(parts), GOLD)
# faceted gem (both sides)
for sg in (1, -1):
    n = 12
    pts = []
    for rr, zz, off in (
        (0.99, 1.55, 0),
        (0.99, 1.60, 0),
        (0.84, 1.86, 0.5),
        (0.60, 1.99, 0),
        (0.70, 1.22, 0.5),
        (0.0, 0.98, 0),
    ):
        a = (np.arange(n) + off) * 2 * np.pi / n if rr else np.zeros(1)
        pts.append(np.stack([GC[0] + 1.40 * rr * np.cos(a), 1.04 * rr * np.sin(a), np.full(len(a), sg * zz)], 1))
    import bmesh

    bm = bmesh.new()
    [bm.verts.new(p * CM) for p in np.vstack(pts)]
    bmesh.ops.convex_hull(bm, input=bm.verts)
    bmesh.ops.dissolve_limit(bm, angle_limit=0.02, verts=bm.verts, edges=bm.edges)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.00012, segments=1, affect="EDGES")
    me = bpy.data.meshes.new("Gem")
    bm.to_mesh(me)
    me.materials.append(GEM)
    C.objects.link(bpy.data.objects.new("Gem", me))
    a = np.linspace(0, 2 * np.pi, 48, endpoint=False)
    cv = np.vstack(
        [np.stack([GC[0] + 1.42 * np.cos(a), 1.06 * np.sin(a), np.full(48, sg * 0.94)], 1), [[GC[0], 0, sg * 0.94]]]
    )
    mesh_obj(
        "GemFoil", cv * CM, np.stack([np.arange(48), (np.arange(48) + 1) % 48, np.full(48, 48)], 1), foil_mat(), coll=C
    )


# =============================================================== QUILLONS
def quillon(sg):
    ns, nt = 1150, 290
    t = np.linspace(0, 1, ns)
    Lq = 11.6
    y = 2.6 + Lq * 0.93 * t
    xx = -0.1 + 3.1 * t**2.0 - 0.9 * np.sin(np.pi * t) ** 2 * 0.6
    path = np.stack([xx, y, 0 * t], 1)
    p, tg, _, _ = frames(path)
    nrm = np.stack([tg[:, 1], -tg[:, 0], 0 * t], 1)
    bz = np.array([0, 0, 1.0])
    S = t * Lq
    th = np.linspace(0, 2 * np.pi, nt, endpoint=False)
    SS, TH = np.meshgrid(S, th, indexing="ij")
    base = np.interp(S, [0, 0.9, 1.0, 6.0, 6.1, 7.0, 7.6, 8.0], [0.85, 0.92, 0.95, 0.60, 0.60, 0.50, 0.46, 0.60])
    base = np.where(
        S > 8.35,
        0.80
        * np.clip(1 - ((S - 8.35) / 3.25), 0, 1) ** 0.72
        * (1 + 0.35 * np.sin(np.clip((S - 8.35) / 1.9, 0, 1) * np.pi)),
        base,
    )
    r = np.repeat(base[:, None], nt, 1)

    def ring(c, wd, hh):
        return hh * np.sqrt(np.clip(1 - ((S - c) / wd) ** 2, 0, 1))[:, None]

    # dragon scales
    rows = (SS - 1.15) / 0.50
    nsc = 9
    best = np.zeros_like(r)
    for kk in (0, 1):
        rr = np.floor(rows) - kk
        u = rows - rr
        ph = TH / (2 * np.pi) * nsc + 0.5 * (rr % 2)
        dx = (ph - np.round(ph)) * 2
        edge = 1.62 * np.sqrt(np.clip(1 - (np.abs(dx) * 0.93) ** 2.2, 0, 1))
        ins = np.clip((edge - u) / 0.10, 0, 1)
        hgt = (0.055 + 0.085 * u / 1.62) * ins - 0.035 * np.exp(-((dx / 0.10) ** 2)) * ins * (u < 1.35)
        best = np.maximum(best, hgt)
    msk = (sstep(1.2, 1.35, S) * sstep(6.0, 5.8, S))[:, None]
    r = r + best * msk * np.interp(S, [1, 6], [1.15, 0.75])[:, None]
    for c, wd, hh in (
        (1.0, 0.13, 0.12),
        (1.24, 0.09, 0.08),
        (6.12, 0.13, 0.22),
        (6.42, 0.18, 0.32),
        (6.72, 0.11, 0.18),
        (8.02, 0.15, 0.66),
        (8.30, 0.09, 0.32),
    ):
        r = np.maximum(
            r, base[:, None] * 0 + np.interp(c, S, base) * (np.abs(S - c) < wd)[:, None] * 1 + ring(c, wd, hh) * 1
        )
    # fluted neck and twisted bud
    r += 0.035 * np.cos(TH * 10) * (sstep(6.85, 7.0, S) * sstep(7.8, 7.6, S))[:, None]
    tw = sstep(8.45, 8.9, S) * sstep(11.6, 10.6, S)
    r *= 1 + (0.17 * (np.abs(np.cos(TH * 3 + SS * 1.15)) - 0.55) * tw[:, None])
    r = np.maximum(r, 0.004)
    notch = 0.05 * np.cos(TH * 24) * (np.abs(S - 8.02) < 0.13)[:, None] * (1)
    r += notch * 0.5
    cav = np.clip((r - blur(r, 18, 6)) * 1.0, -0.08, 0.08)
    en = ((SS > 6.88) & (SS < 7.72) & (np.cos(TH * 10) < -0.1)).astype(float)
    oval = np.array([1.0, 0.9])
    v = p[:, None] + r[..., None] * (
        np.cos(TH)[..., None] * nrm[:, None] * oval[0] + np.sin(TH)[..., None] * bz * oval[1]
    )
    v = v.reshape(-1, 3)
    f = grid_faces(ns, nt, wrap_v=True)
    if sg < 0:
        v = v * [1, -1, 1]
        f = f[:, ::-1]
    add("Quillon", (v, [f[:, ::-1]]), GOLD, cav=np.where(en > 0, 0, cav).ravel(), enam=en.ravel())
    # filigree struts
    at = lambda s0: np.array([np.interp(s0, S, xx), np.interp(s0, S, y), 0])
    parts = []
    tris = [
        ((3.55, 1.95, 0), (4.35, 5.3, 0), at(5.4) + [0.35, 0, 0]),
        ((-2.4, 2.95, 0), (-2.35, 5.7, 0), at(5.4) - [0.35, 0, 0]),
    ]
    for si, (a, b, c) in enumerate(tris):
        a, b, c = map(np.array, (a, b, c))
        m = 1 if si == 0 else -1
        for q0, q1, bow in ((a, b, 0.22 * m), (b, c, -0.12 * m)):
            u = np.linspace(0, 1, 40)[:, None]
            d = q1 - q0
            nn = np.array([d[1], -d[0], 0]) / np.linalg.norm(d)
            pth = q0 + d * u + nn * bow * np.sin(np.pi * u)
            parts.append(rope(pth, 0.15, 3, 0.75, seg=12))
            for q in (0.33, 0.67):
                k = int(q * 39)
                parts.append(tube(pth[k - 1 : k + 2], 0.20, 16))
        parts += [
            beads([b], 0.27, 3),
            beads([a, c], 0.21, 3),
            beads([b + [0.30 * m, 0.1, 0]], 0.15, 3),
            beads([b + [0.46 * m, 0.16, 0]], 0.08, 2),
        ]
        # scroll inside of the triangle
        cen, rend = (np.array([2.15, 4.35, 0]), 1.75) if si == 0 else (np.array([-1.72, 4.45, 0]), 0.80)
        u = np.linspace(0, 1, 260)
        ph = np.pi + (u - 1) * 2.4 * 2 * np.pi
        for flip, rr, cc in ((1, 1, cen), (-1, 0.55, cen + np.array([0.15 * m, -1.25, 0]) if si == 0 else None)):
            if cc is None:
                continue
            rad = 0.09 + (0.50 * u + (rend * rr - 0.59) * u**5)
            ang = ph * flip
            spi = np.stack([cc[0] + m * rad * np.cos(ang), cc[1] + rad * np.sin(ang), 0 * u], 1)
            parts.append(tube(spi, np.linspace(0.06, 0.115, 260), 14))
            parts.append(beads([cc], 0.16, 3))
    v, f = merge(parts)
    if sg < 0:
        v = v * [1, -1, 1]
        f = [q[:, ::-1] for q in f]
    add("Filigree", (v, f), GOLD, cav=np.full(len(v), 0.004))


quillon(1)
quillon(-1)

# =============================================================== FERRULE / GRIP / RING / POMMEL
SY, SZ = 1.0, 0.88


def profile(s, knots):
    k = np.array(knots, float)
    return np.interp(s, k[:, 0], k[:, 1])


def lathe(name, s0, s1, n, seg, knots, fn=None, enam=None):
    s = np.linspace(s0, s1, n)
    th = np.linspace(0, 2 * np.pi, seg, endpoint=False)
    S, TH = np.meshgrid(s, th, indexing="ij")
    r = np.repeat(profile(s, knots)[:, None], seg, 1)
    r = blur(r, 2, 0)
    if fn:
        r = fn(S, TH, r)
    e = enam(S, TH).astype(float) if enam else np.zeros_like(r)
    cav = np.clip(r - blur(r, 10, 4), -0.08, 0.08)
    add(name, lathe_x(s, r, seg, -1, 0, SY, SZ), GOLD, cav=np.where(e > 0, 0, cav).ravel(), enam=e.ravel())


def tor(S, r, c, w, h):
    return np.maximum(r, r * 0 + h + w * np.sqrt(np.clip(1 - ((S - c) / w) ** 2, 0, 1)) - 9 * (np.abs(S - c) > w))


def f_ferr(S, TH, r):
    for c, w, h in (
        (3.55, 0.17, 1.72),
        (3.92, 0.12, 1.72),
        (5.0, 0.10, 1.74),
        (5.62, 0.10, 1.66),
        (5.86, 0.10, 1.62),
        (6.1, 0.10, 1.57),
    ):
        r = tor(S, r, c, w, h)
    r += 0.045 * (np.abs(np.cos(TH * 8 + np.pi * 0)) ** 0.6 - 0.5) * (sstep(5.14, 5.2, S) * sstep(5.5, 5.44, S))
    return r


lathe(
    "Ferrule",
    3.3,
    6.2,
    480,
    320,
    [
        (3.3, 1.72),
        (4.05, 1.72),
        (4.07, 1.80),
        (4.32, 1.82),
        (4.34, 1.74),
        (4.72, 1.74),
        (4.74, 1.82),
        (4.88, 1.80),
        (5.1, 1.72),
        (5.6, 1.66),
        (6.2, 1.5),
    ],
    f_ferr,
    lambda S, TH: (S > 4.36) & (S < 4.70),
)


def f_ring(S, TH, r):
    for c, w, h in ((21.45, 0.11, 1.60), (21.72, 0.11, 1.66), (23.0, 0.13, 1.72), (23.3, 0.10, 1.66)):
        r = tor(S, r, c, w, h)
    u = (S - 22.35) / 0.5
    q = TH / (2 * np.pi) * 14
    d = np.abs(np.abs(q - np.round(q)) * 2 + np.abs(u) * 0.8 - 0.72)
    m = np.abs(u) < 0.95
    return (
        r
        - 0.055 * np.exp(-((d / 0.10) ** 2)) * m
        - 0.05 * np.exp(-((np.hypot((q - np.round(q)) * 2, u * 0.8) / 0.16) ** 2)) * m
    )


lathe(
    "GripRing",
    21.3,
    23.5,
    420,
    392,
    [(21.3, 1.5), (21.55, 1.62), (21.85, 1.76), (22.35, 1.80), (22.85, 1.76), (23.1, 1.62), (23.5, 1.5)],
    f_ring,
)
NF = 14


def f_pom(S, TH, r):
    q = np.abs(np.sin(TH * NF / 2))
    m = sstep(23.6, 24.0, S) * sstep(27.62, 27.25, S)
    pan = sstep(0.16, 0.30, q)
    r = (
        r * (1 - 0.035 * pan * m) + 0.10 * np.sin(np.clip((q - 0.2) / 0.8, 0, 1) * np.pi / 2) * m * pan * 0.9
    )  # pillowed enamel petals between gold ribs
    lobes = sstep(25.6, 27.2, S) * sstep(28.2, 27.4, S) * 0.10 * (q - 0.5)
    return r + lobes


lathe(
    "Pommel",
    23.35,
    27.95,
    640,
    616,
    [
        (23.35, 1.45),
        (23.8, 1.42),
        (24.4, 1.50),
        (25.2, 1.70),
        (26.0, 1.98),
        (26.7, 2.22),
        (27.2, 2.30),
        (27.5, 2.26),
        (27.75, 2.08),
        (27.9, 1.8),
        (27.95, 1.55),
    ],
    f_pom,
    lambda S, TH: (np.abs(np.sin(TH * NF / 2)) > 0.27) & (S > 23.95) & (S < 27.3),
)
# pommel end cap as polar height field
rr = np.linspace(1.62, 0.001, 260)
th = np.linspace(0, 2 * np.pi, 420, endpoint=False)
R, TH = np.meshgrid(rr, th, indexing="ij")
z = (
    27.9
    + 0.10 * np.sqrt(np.clip(1 - ((R - 1.45) / 0.12) ** 2, 0, 1))
    + 0.16 * sstep(1.3, 1.2, R) * (np.abs(np.cos(TH * 4)) ** 0.5 * sstep(0.4, 1.0, R) + 0.2)
    - 0.10 * sstep(0.62, 0.56, R)
    + 0.42 * np.sqrt(np.clip(1 - (R / 0.5) ** 2, 0, 1))
)
add(
    "PommelCap",
    (np.stack([-z, R * np.cos(TH) * SY, R * np.sin(TH) * SZ], -1).reshape(-1, 3), [grid_faces(260, 420, wrap_v=True)]),
    GOLD,
    cav=np.clip(z - blur(z, 14, 6), -0.08, 0.08).ravel(),
    enam=(R < 0.5).astype(float).ravel(),
)


# leather grip -----------------------------------------------------
def grip_r(s):
    return 1.40 + 0.14 * np.sin(np.clip((s - 6) / 15.5, 0, 1) * np.pi) ** 1.3 - 0.04 * (s - 6) / 15.5


ns, nt = 1750, 280
s = np.linspace(5.9, 21.6, ns)
th = np.linspace(0, 2 * np.pi, nt, endpoint=False)
S, TH = np.meshgrid(s, th, indexing="ij")
wob = 0.05 * perlin(np.stack([S * 0.9, np.cos(TH) * 1.2, np.sin(TH) * 1.2], -1))
fr = (S / 1.02 + TH / (2 * np.pi) + wob) % 1.0
hh = (
    0.015
    + 0.075 * fr**0.8
    + 0.05 * np.sin(fr * np.pi)
    - 0.10 * np.exp(-((fr / 0.035) ** 2))
    - 0.10 * sstep(0.965, 1.0, fr)
)
hh += 0.018 * fbm(np.stack([S * 1.6, np.cos(TH) * 4, np.sin(TH) * 4], -1), 4)
r = grip_r(S) + hh
add("Grip", lathe_x(s, r, nt, -1, 0, SY, SZ), LEATHER, cav=np.clip(r - blur(r, 27, 8), -0.09, 0.09).ravel())
parts = []
for hand in (1, -1):
    for ph0 in (0.3,):
        q = np.linspace(6.05, 21.45, 900)
        a = hand * 2 * np.pi * (q - 6) / 5.2 + ph0 * hand + 1.2
        fr = (q / 1.02 + (a % (2 * np.pi)) / (2 * np.pi)) % 1.0
        rad = grip_r(q) + 0.135 + (0.03 if hand > 0 else 0.0) + 0.05 * np.cos((q - 6) / 5.2 * 4 * np.pi) * 0
        parts.append(rope(np.stack([-q, rad * np.cos(a) * SY, rad * np.sin(a) * SZ], 1), 0.078, 2, 0.42, seg=9))
add("GripWire", merge(parts), GOLD, cav=np.full(len(merge(parts)[0]), 0.003))

gb = bpy.data.objects["GuardBlock"]
dm = gb.modifiers.new("d", "DECIMATE")
dm.ratio = 0.38
me = bpy.data.meshes.new_from_object(gb.evaluated_get(bpy.context.evaluated_depsgraph_get()))
gb.modifiers.clear()
gb.data = me
for o in C.objects:
    print(o.name, len(o.data.polygons))
bpy.ops.wm.save_as_mainfile(filepath=ROOT + "/cache/sword.blend", compress=False)
