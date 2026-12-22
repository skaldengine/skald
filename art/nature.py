"""Procedurally modelled nature: bark logs, split wood, rocks, conifer sprigs, shrubs + their materials"""

from lib import *


# ---------------------------------------------------------------- materials
def snow_mat(ground=False):
    s = Sh("SnowGround" if ground else "Snow")
    P = s.pos()
    g1 = s.noise(P, 420, 5, 0.62)
    g2 = s.noise(P, 1700, 3, 0.6)
    g3 = s.noise(P, 120, 4, 0.55)
    cell = s.N.new("ShaderNodeTexVoronoi")
    s.L.new(P, cell.inputs["Vector"])
    cell.inputs["Scale"].default_value = 2100
    sep = s.N.new("ShaderNodeSeparateColor")
    s.L.new(cell.outputs["Color"], sep.inputs[0])
    v = s.n("VectorMath", dict(operation="SUBTRACT"), _0=cell.outputs["Color"], _1=(0.5, 0.5, 0.5))
    v = s.n("VectorMath", dict(operation="SCALE"), _0=v, Scale=1.7)
    sn = s.n(
        "VectorMath",
        dict(operation="NORMALIZE"),
        _0=s.n("VectorMath", dict(operation="ADD"), _0=s.n("NewGeometry", out="Normal"), _1=v),
    )
    spark = s.ramp(sep.outputs[0], 0.945, 0.96)
    col = s.mix(s.ramp(g3, 0.3, 0.7), (0.78, 0.845, 0.93), (0.90, 0.93, 0.97))
    gr = s.voro(P, 1500)
    col = s.mix(s.m("MULTIPLY", s.ramp(gr, 0.25, 0.75), 0.34), col, (0.66, 0.74, 0.86))
    col = s.mix(s.ramp(g1, 0.30, 0.50, 0.22, 0), col, (0.62, 0.71, 0.84))
    ro = 0.62
    sss = 0.22
    bh = s.m("ADD", s.m("MULTIPLY", g1, 1.0), s.m("MULTIPLY", g2, 0.55))
    bh = s.m("SUBTRACT", bh, s.m("MULTIPLY", gr, 0.40))
    b = s.bump(bh, 0.0024, 1.0)
    if ground:
        melt = s.attr("melt")
        n = s.noise(P, 38, 6, 0.65)
        mk = s.ramp(s.m("ADD", melt, s.m("MULTIPLY", s.m("SUBTRACT", n, 0.5), 0.55)), 0.42, 0.58)
        soil = s.mix(s.ramp(s.noise(P, 130, 6, 0.7), 0.35, 0.65), (0.012, 0.008, 0.006), (0.065, 0.042, 0.028))
        ash = s.ramp(s.noise(P, 55, 6, 0.7), 0.5, 0.68)
        soil = s.mix(s.m("MULTIPLY", ash, s.ramp(melt, 0.8, 1.0)), soil, (0.26, 0.25, 0.24))
        wet = s.ramp(s.attr("melt"), 0.15, 0.5)
        col = s.mix(s.m("MULTIPLY", wet, 0.45), col, (0.42, 0.47, 0.55))
        col = s.mix(mk, col, soil)
        em = s.m(
            "MULTIPLY",
            s.m(
                "MULTIPLY",
                s.ramp(s.voro(P, 46, "DISTANCE_TO_EDGE"), 0.16, 0.0),
                s.ramp(s.noise(P, 30, 4, 0.6), 0.5, 0.66),
            ),
            s.ramp(melt, 0.93, 1.0),
        )
        s.p(Emission_Color=(1, 0.19, 0.015), Emission_Strength=s.m("MULTIPLY", em, 16))
        spark = s.m("MULTIPLY", spark, s.m("SUBTRACT", 1, mk))
        sss = s.m("MULTIPLY", s.m("SUBTRACT", 1, mk), 0.22)
        ro = s.mixf(mk, 0.62, 0.5)
    s.p(
        Base_Color=col,
        Roughness=ro,
        Subsurface_Weight=sss,
        Subsurface_Radius=(0.7, 0.95, 1.25),
        Subsurface_Scale=0.012,
        Normal=b,
        Coat_Weight=spark,
        Coat_Roughness=0.12,
        Coat_Normal=sn,
        Specular_IOR_Level=0.35,
    )
    return s.mat


def bark_mat():
    """object space: X along the log. attrs: fis (0 fissure..1 plate top), bare (no bark), char, endr (end face)"""
    s = Sh("Bark")
    o = s.obj()
    fis = s.attr("fis")
    bare = s.attr("bare")
    char = s.attr("char")
    end = s.attr("endr")
    cr = s.attr("cellr")
    n1 = s.noise(o, 45, 6, 0.65)
    n2 = s.noise(s.map(o, (0.18, 1, 1)), 330, 5, 0.65)
    n3 = s.noise(o, 700, 4, 0.65)
    bark = s.mix(n1, (0.060, 0.034, 0.020), (0.20, 0.125, 0.078))
    bark = s.mix(s.m("MULTIPLY", cr, 0.6), bark, (0.23, 0.165, 0.115))
    bark = s.mix(s.ramp(fis, 0.45, 0.05), bark, (0.016, 0.009, 0.006))
    lich = s.m("MULTIPLY", s.ramp(s.noise(o, 28, 7, 0.72), 0.60, 0.67), s.ramp(fis, 0.4, 0.8))
    bark = s.mix(s.m("MULTIPLY", lich, 0.75), bark, (0.25, 0.28, 0.20))
    grain = s.noise(s.map(o, (0.035, 1, 1)), 520, 5, 0.6, 0.4)
    gbig = s.noise(s.map(o, (0.05, 1, 1)), 90, 4, 0.6, 0.8)
    wood = s.mix(s.ramp(grain, 0.3, 0.7), (0.20, 0.115, 0.058), (0.46, 0.31, 0.18))
    wood = s.mix(s.ramp(gbig, 0.5, 0.75), wood, (0.16, 0.10, 0.06))
    # end grain: rings, rays, cracks
    yz = s.n("SeparateXYZ", _0=o)
    x = s.N.new("ShaderNodeSeparateXYZ")
    s.L.new(o, x.inputs[0])
    wob = s.m("MULTIPLY", s.m("SUBTRACT", s.noise(o, 30, 3), 0.5), 0.010)
    rad = s.m(
        "ADD",
        s.m(
            "SQRT", s.m("ADD", s.m("MULTIPLY", x.outputs[1], x.outputs[1]), s.m("MULTIPLY", x.outputs[2], x.outputs[2]))
        ),
        wob,
    )
    ring = s.m("FRACT", s.m("MULTIPLY", rad, 300))
    rings = s.ramp(ring, 0.25, 1.0)
    ew = s.mix(rings, (0.56, 0.38, 0.22), (0.27, 0.155, 0.078))
    ew = s.mix(s.ramp(rad, 0.012, 0.035), s.mix(0.5, ew, (0.20, 0.09, 0.045)), ew)
    ew = s.mix(s.ramp(s.noise(o, 70, 6, 0.7), 0.5, 0.75, 0, 0.6), ew, (0.10, 0.07, 0.05))
    col = s.mix(bare, bark, wood)
    col = s.mix(end, col, ew)
    # charcoal: crackled alligator pattern with ember glow in the cracks
    cw = s.m("ADD", char, s.m("MULTIPLY", s.m("SUBTRACT", s.noise(o, 40, 5, 0.65), 0.5), 0.6))
    ck = s.ramp(cw, 0.35, 0.6)
    crack = s.voro(s.map(o, (0.6, 1, 1)), 85, "DISTANCE_TO_EDGE")
    crl = s.ramp(crack, 0.09, 0.0)
    coal = s.mix(s.ramp(s.noise(o, 260, 5, 0.6), 0.35, 0.7), (0.006, 0.005, 0.005), (0.030, 0.028, 0.028))
    coal = s.mix(
        s.m("MULTIPLY", s.ramp(s.noise(o, 60, 6, 0.7), 0.55, 0.7), s.ramp(char, 0.7, 1.0)), coal, (0.30, 0.29, 0.28)
    )
    col = s.mix(ck, col, coal)
    pulse = s.N.new("ShaderNodeTexNoise")
    pulse.noise_dimensions = "4D"
    s.L.new(o, pulse.inputs["Vector"])
    pulse.inputs["Scale"].default_value = 24
    pulse.inputs["Detail"].default_value = 4
    pulse.name = "EmberPulse"
    glow = s.m("MULTIPLY", s.ramp(pulse.outputs[0], 0.44, 0.66), s.ramp(cw, 0.62, 0.95))
    g2 = s.m("ADD", s.m("MULTIPLY", crl, 1.0), s.m("MULTIPLY", s.ramp(cw, 0.95, 1.25), 0.5))
    em = s.m("MULTIPLY", glow, g2)
    h = s.m("ADD", s.m("MULTIPLY", n2, 1.0), s.m("MULTIPLY", n3, 0.5))
    hw = s.m("MULTIPLY", grain, 0.9)
    h = s.mixf(bare, h, hw)
    h = s.mixf(end, h, s.m("ADD", s.m("MULTIPLY", rings, -0.12), s.m("MULTIPLY", n3, 0.5)))
    h = s.m("SUBTRACT", h, s.m("MULTIPLY", s.m("MULTIPLY", crl, ck), 2.2))
    s.p(
        Base_Color=col,
        Roughness=s.mixf(ck, s.ramp(n1, 0.3, 0.7, 0.68, 0.88), 0.55),
        Normal=s.bump(h, 0.0014, 0.9),
        Emission_Color=s.mix(s.ramp(em, 0.1, 0.8), (1, 0.25, 0.010), (1, 0.42, 0.040)),
        Emission_Strength=s.m("MULTIPLY", em, 3.6),
        Specular_IOR_Level=0.4,
    )
    return s.mat


def rock_mat():
    s = Sh("Rock")
    o = s.obj()
    cav = s.attr("cav")
    a = s.noise(o, 9, 8, 0.68, 0.5)
    b = s.noise(o, 90, 6, 0.7)
    c = s.voro(o, 330, out="Color")
    cs = s.N.new("ShaderNodeSeparateColor")
    s.L.new(c, cs.inputs[0])
    col = s.mix(s.ramp(a, 0.32, 0.68), (0.040, 0.042, 0.048), (0.155, 0.150, 0.145))
    col = s.mix(s.ramp(cs.outputs[0], 0.75, 0.95, 0, 0.45), col, (0.30, 0.29, 0.28))
    col = s.mix(s.ramp(cs.outputs[1], 0.82, 0.95, 0, 0.7), col, (0.018, 0.018, 0.02))
    vein = s.ramp(s.m("ABSOLUTE", s.m("SUBTRACT", s.noise(o, 6, 5, 0.6, 1.2), 0.5)), 0.012, 0.0)
    col = s.mix(s.m("MULTIPLY", vein, 0.5), col, (0.36, 0.35, 0.33))
    li = s.m("MULTIPLY", s.ramp(s.noise(o, 22, 8, 0.75), 0.57, 0.63), s.ramp(s.noise(o, 5, 2), 0.4, 0.6))
    col = s.mix(s.m("MULTIPLY", li, 0.8), col, (0.22, 0.23, 0.13))
    col = s.mix(s.ramp(cav, -0.004, -0.03, 0, 0.75), col, (0.012, 0.012, 0.014))
    h = s.m("ADD", s.m("MULTIPLY", b, 1.0), s.m("MULTIPLY", s.noise(o, 600, 4, 0.65), 0.4))
    s.p(Base_Color=col, Roughness=s.ramp(b, 0.3, 0.7, 0.55, 0.85), Normal=s.bump(h, 0.0035, 0.8))
    return s.mat


def needle_mat():
    s = Sh("Needles")
    r = s.attr("rnd")
    o = s.obj()
    col = s.mix(r, (0.010, 0.026, 0.014), (0.050, 0.082, 0.030))
    col = s.mix(s.ramp(s.noise(o, 14, 3), 0.58, 0.75), col, (0.105, 0.060, 0.024))
    fr = s.ramp(s.noise(o, 60, 4), 0.45, 0.7, 0, 0.45)
    s.p(Base_Color=s.mix(fr, col, (0.55, 0.62, 0.70)), Roughness=0.5, Specular_IOR_Level=0.5)
    return s.mat


def twig_mat():
    s = Sh("Twig")
    o = s.obj()
    n = s.noise(o, 300, 5, 0.65)
    s.p(Base_Color=s.mix(n, (0.022, 0.014, 0.010), (0.105, 0.068, 0.046)), Roughness=0.75, Normal=s.bump(n, 0.0009))
    return s.mat


def grass_mat():
    s = Sh("DryGrass")
    s.p(Base_Color=s.mix(s.noise(s.obj(), 60, 3), (0.20, 0.13, 0.055), (0.42, 0.30, 0.15)), Roughness=0.6)
    return s.mat


# ---------------------------------------------------------------- logs
def log_mesh(L, R, seed, char0=None, bare_amt=0.12, dens=1.0, taper=0.12, wall=0.0):
    """bark log along +X, x in [0,L]. char0 = (x centre, falloff) of the burnt zone. returns verts, faces, attrs"""
    rn = np.random.RandomState(seed)
    nu = int(L / 0.0011 * dens)
    nv = int(2 * np.pi * R / 0.0011 * dens)
    u = np.linspace(0, L, nu)
    th = np.linspace(0, 2 * np.pi, nv, endpoint=False)
    U, T = np.meshgrid(u, th, indexing="ij")
    c, s = np.cos(T), np.sin(T)
    q = np.stack([U, c * R, s * R], -1) + seed * 3.7
    base = R * (1 - taper * U / L) * (1 + 0.05 * fbm(np.stack([U * 5, c * 0.8, s * 0.8], -1) + seed, 3))
    for _ in range(rn.randint(1, 4)):  # knots
        ku, kt = rn.uniform(0.15, 0.85) * L, rn.uniform(0, 6.28)
        d = np.hypot((U - ku), R * np.angle(np.exp(1j * (T - kt))))
        kr = R * rn.uniform(0.22, 0.4)
        base += 0.28 * R * np.exp(-((d / kr) ** 2)) - 0.22 * R * np.exp(-((d / (kr * 0.42)) ** 2))
    warp = np.stack([fbm(q * 22, 3), fbm(q * 22 + 9, 3), fbm(q * 22 + 19, 3)], -1)
    pl = np.stack([q[..., 0] * 11, q[..., 1] * 74, q[..., 2] * 74], -1) + warp * np.array([0.55, 0.95, 0.95])
    F1, F2, cr = worley(pl)
    ed = F2 - F1
    plate = sstep(0.015, 0.20, ed)
    F1b, F2b, crb = worley(pl * np.array([3.4, 2.1, 2.1]) + warp * 0.6 + 4)
    flake = sstep(0.0, 0.12, F2b - F1b)
    stri = fbm(np.stack([q[..., 0] * 16, q[..., 1] * 420, q[..., 2] * 420], -1) + warp * 1.5, 3, mode="ridge")
    bark = (
        0.0058 * plate * (0.72 + 0.40 * cr)
        + plate * (0.0013 * flake + 0.0016 * crb)
        + 0.0011 * stri
        + 0.0010 * fbm(q * np.array([150, 330, 330]), 4)
    )
    bark *= np.clip(R / 0.06, 0.4, 1.1)
    bm = fbm(np.stack([U * 6, c * 1.1, s * 1.1], -1) + seed * 7, 5)
    bare = sstep(0.30 - bare_amt, 0.33 - bare_amt, bm)
    woodh = 0.0009 * fbm(
        np.stack([q[..., 0] * 5, q[..., 1] * 260, q[..., 2] * 260], -1), 4, mode="ridge"
    ) - 0.0045 * np.exp(-((fbm(np.stack([U * 2.5, c * 2.2, s * 2.2], -1) + seed, 3) / 0.018) ** 2))
    r = base + bark * (1 - bare) + woodh * bare - 0.0010 * bare
    fis = np.where(bare > 0.5, 1, plate)
    ch = np.zeros_like(U)
    if char0:
        ch = np.clip(1.25 - np.abs(U - char0[0]) / char0[1], 0, 1.15)
        ck = worley(q * np.array([50, 85, 85]))
    if char0:
        r = r - ch * (0.0055 * (1 - sstep(0, 0.16, ck[1] - ck[0])) + 0.10 * R) + ch * 0.002
    jag = lambda e: (
        0.012 * fbm(np.stack([c * 3, s * 3, 0 * c + e + seed], -1)[0], 4) + 0.10 * R * np.cos(th - rn.uniform(0, 6))
    )
    x = U.copy()
    w0 = np.clip(1 - u / 0.03, 0, 1)[:, None]
    w1 = np.clip(1 - (L - u) / 0.03, 0, 1)[:, None]
    j0, j1 = jag(1), jag(7)
    x += w0 * j0[None] + w1 * j1[None]
    V = [np.stack([x, r * c, r * s], -1).reshape(-1, 3)]
    F = [grid_faces(nu, nv, wrap_v=True, flip=True)]
    A = {k: [a.ravel()] for k, a in dict(fis=fis, bare=bare, char=ch, endr=0 * U, cellr=cr).items()}
    off = nu * nv
    nr = max(12, int(R / 0.0013 * dens))
    k = np.linspace(1, 0.002, nr)[:, None]
    for e in (0, -1):  # end faces: polar grid with radial splits
        rr = k * (r[e][None] * k**5 + r[e].mean() * (1 - k**5))
        TT = np.broadcast_to(th, rr.shape)
        y, z = rr * np.cos(TT), rr * np.sin(TT)
        jj = (j0 if e == 0 else j1)[None] * k
        sg = 1 if e == 0 else -1
        dep = 0 * rr
        for _ in range(5):
            a0 = rn.uniform(0, 6.28)
            ln = rn.uniform(0.5, 1.0)
            dd = np.abs(np.angle(np.exp(1j * (TT - a0 - 0.25 * np.sin(k * 7))))) * rr
            dep += 0.010 * np.exp(-((dd / (0.0011 + 0.0012 * k)) ** 2)) * sstep(1 - ln, 1 - ln + 0.25, k)
        dep += 0.0009 * fbm(np.stack([0 * rr, y * 260, z * 260], -1) + seed, 4)
        V.append(np.stack([(u[e] + jj + sg * dep * (k < 0.999)), y, z], -1).reshape(-1, 3))
        F.append(grid_faces(nr, nv, wrap_v=True, off=off, flip=e != 0))
        off += nr * nv
        edge = (k > 0.93) * np.ones_like(rr)
        for nm, val in dict(
            fis=0 * rr + 0.6 * edge, bare=1 - edge, char=np.broadcast_to(ch[e], rr.shape), endr=1 - edge, cellr=0 * rr
        ).items():
            A[nm].append(np.asarray(val).ravel())
    return np.vstack(V).astype(np.float32), [np.vstack(F)], {k: np.concatenate(v) for k, v in A.items()}


def align_x(a, b, roll=0.0):
    d = Vector(b) - Vector(a)
    return (
        Matrix.Translation(Vector(a)) @ d.to_track_quat("X", "Z").to_matrix().to_4x4() @ Matrix.Rotation(roll, 4, "X")
    )


# ---------------------------------------------------------------- split firewood
def split_mesh(L, R, seed):
    """quarter log: two cleaved faces, one bark face"""
    v, fs, A = log_mesh(L, R, seed, bare_amt=-0.6, dens=0.55, taper=0.03)
    v = v.copy()
    y0, z0 = v[:, 1].copy(), v[:, 2].copy()
    cut = lambda a: (
        a
        - 0.10 * R * fbm(np.stack([v[:, 0] * 6, y0 * 20, z0 * 20], -1) + seed, 3)
        - 0.0016 * fbm(np.stack([v[:, 0] * 9, y0 * 300, z0 * 300], -1), 3, mode="ridge")
    )
    ly, lz = cut(np.full(len(v), -0.10 * R)), cut(np.full(len(v), -0.05 * R) + 0) + 0
    m1 = v[:, 1] < ly
    m2 = v[:, 2] < lz
    v[:, 1] = np.maximum(v[:, 1], ly)
    v[:, 2] = np.maximum(v[:, 2], lz)
    w = (m1 | m2) & (A["endr"] < 0.5)
    A["bare"] = np.where(w, 1, A["bare"])
    A["fis"] = np.where(w, 1, A["fis"])
    return v, fs, A


# ---------------------------------------------------------------- rocks
def rock_mesh(seed, sub=7, stretch=(1, 0.8, 0.6)):
    v, f = ico(sub)
    rn = np.random.RandomState(seed)
    d = v.copy()
    p = v * np.array(stretch)
    o = rn.uniform(0, 50, 3)
    for _ in range(13):  # chipped planes
        n = rn.normal(size=3)
        n /= np.linalg.norm(n)
        k = rn.uniform(0.55, 0.88) * np.linalg.norm(np.array(stretch) * n)
        e = p @ n - k
        p = p - np.where(e > 0, e * 0.9, 0)[:, None] * n
    F1, F2, cr = worley(p * 2.2 + o)
    big = 0.10 * fbm(p * 1.6 + o, 4) - 0.055 * np.exp(-(((F2 - F1) / 0.05) ** 2))
    h = big + 0.05 * fbm(p * 5 + o, 6, mode="ridge") + 0.012 * fbm(p * 26 + o, 4)
    q = p + d * h[:, None]
    sm = 0.10 * fbm(p * 1.6 + o, 3)
    return q.astype(np.float32), f, np.clip(h - sm - 0.0, -0.2, 0.2) * 0.25


# ---------------------------------------------------------------- vegetation
def orient(dirs, up=(0, 0, 1.0)):
    d = dirs / np.linalg.norm(dirs, axis=1)[:, None]
    a = np.cross(d, np.where(np.abs(d[:, 2:]) > 0.95, [[1.0, 0, 0]], [up]))
    a /= np.linalg.norm(a, axis=1)[:, None]
    return d, a, np.cross(d, a)


def needles(P, D, L, W, rn):
    """many thin 3 sided bent needles"""
    d, a, b = orient(D)
    n = len(P)
    st = np.array([0, 0.35, 0.75, 1.0])
    wd = np.array([0.7, 1, 0.75, 0.05])
    V = np.empty((n, 12, 3))
    sag = rn.uniform(-0.12, 0.12, n)
    for i in range(4):
        c = P + d * (L * st[i])[:, None] + b * (sag * L * st[i] ** 2)[:, None]
        for k in range(3):
            t = k * 2.0944
            V[:, i * 3 + k] = c + (a * np.cos(t) + b * np.sin(t) * 0.6) * (W * wd[i])[:, None]
    q = np.array(
        [[i * 3 + k, i * 3 + (k + 1) % 3, i * 3 + 3 + (k + 1) % 3, i * 3 + 3 + k] for i in range(3) for k in range(3)]
    )
    return V.reshape(-1, 3), [(q[None] + (np.arange(n) * 12)[:, None, None]).reshape(-1, 4)]


def blobs(centers, radii, voxel, name, mat, coll, seed=0):
    """merge snow blobs into one lumpy skin with a voxel remesh"""
    v, f = ico(2)
    n = len(centers)
    V = (v[None] * radii[:, None, None] * np.array([1, 1, 0.8]) + centers[:, None]).reshape(-1, 3)
    F = (f[None] + (np.arange(n) * len(v))[:, None, None]).reshape(-1, 3)
    ob = mesh_obj(name, V, F, mat, coll=coll)
    m = ob.modifiers.new("r", "REMESH")
    m.mode = "VOXEL"
    m.voxel_size = voxel
    m.use_smooth_shade = True
    sm = ob.modifiers.new("s", "SMOOTH")
    sm.iterations = 3
    sm.factor = 0.5
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
    ob.modifiers.clear()
    ob.data = me
    c = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("co", c)
    c = c.reshape(-1, 3)
    c = c + np.stack([fbm(c * 210 + k * 7 + seed, 4) for k in range(3)], 1) * voxel * 2.4
    me.vertices.foreach_set("co", c.ravel())
    me.update()
    if not me.materials:
        me.materials.append(mat)
    me.shade_smooth()
    return ob


def sprig(name, seed, coll, mats, L=0.34, snow=0.55, dens=1.0, side=1.0):
    """conifer branch lying along +X"""
    rn = np.random.RandomState(seed)
    stems = []
    t = np.linspace(0, 1, 40)
    wob = np.cumsum(rn.normal(size=(40, 2)), 0) * 0.0016
    main = np.stack(
        [L * t, 0.03 * L * np.sin(t * 5 + seed) + wob[:, 0], 0.10 * L * t * (1 - t) * 2 + wob[:, 1] - 0.05 * L * t**2],
        1,
    )
    stems.append((main, np.linspace(0.0032, 0.0010, 40)))
    k = 0
    for q in np.arange(0.10, 0.96, 0.052):
        k += 1
        sg = 1 if k % 2 else -1
        p0 = np.array([np.interp(q, t, main[:, i]) for i in range(3)])
        l = L * side * (0.50 * (1 - q) ** 0.8 + 0.07) * rn.uniform(0.8, 1.15)
        a = np.radians(rn.uniform(42, 60))
        s = np.linspace(0, 1, 22)
        curve = p0 + np.stack(
            [
                l * (s * np.cos(a) + 0.16 * s**2),
                sg * l * (s * np.sin(a) - 0.10 * s**2),
                l * (rn.uniform(-0.05, 0.16) * s - 0.22 * s**2),
            ],
            1,
        )
        stems.append((curve, np.linspace(0.0017, 0.0007, 22)))
        for q2 in (0.35, 0.55, 0.75):
            if l > 0.06 and rn.rand() < 0.85:
                p1 = curve[int(q2 * 21)]
                l2 = l * 0.38 * rn.uniform(0.7, 1.2)
                a2 = a * sg + rn.choice([-1, 1]) * 0.75
                s2 = np.linspace(0, 1, 12)
                stems.append(
                    (
                        p1
                        + np.stack(
                            [
                                l2 * s2 * np.cos(a2),
                                l2 * s2 * np.sin(a2),
                                l2 * (rn.uniform(-0.1, 0.15) * s2 - 0.15 * s2**2),
                            ],
                            1,
                        ),
                        np.linspace(0.0011, 0.0006, 12),
                    )
                )
    parts = []
    NP = []
    ND = []
    SP = []
    for path, r in stems:
        parts.append(tube(path, r * (1 + 0.25 * rn.normal(size=len(path)) * 0.4), 7))
        seg = np.linalg.norm(np.diff(path, axis=0), axis=1)
        l = seg.sum()
        n = int(l * 1500 * dens)
        u = np.linspace(0.03, 1, max(n, 4))
        idx = u * (len(path) - 1)
        p = np.stack([np.interp(idx, np.arange(len(path)), path[:, i]) for i in range(3)], 1)
        tg = np.gradient(path, axis=0)
        tg = np.stack([np.interp(idx, np.arange(len(path)), tg[:, i]) for i in range(3)], 1)
        d, a, b = orient(tg)
        ph = np.arange(len(u)) * 2.39996 + rn.uniform(0, 6)
        el = np.radians(rn.uniform(38, 62, len(u)))
        NP.append(p)
        ND.append(
            d * np.cos(el)[:, None] + (a * np.cos(ph)[:, None] + b * np.sin(ph)[:, None] * 0.75) * np.sin(el)[:, None]
        )
        m = int(l / 0.0016)
        u = rn.uniform(0, 1, m) * (len(path) - 1)
        SP.append(np.stack([np.interp(u, np.arange(len(path)), path[:, i]) for i in range(3)], 1))
    NP = np.vstack(NP)
    ND = np.vstack(ND)
    n = len(NP)
    v, f = needles(NP, ND, rn.uniform(0.009, 0.0155, n), rn.uniform(0.00050, 0.00072, n), rn)
    a = mesh_obj(name + "_a", *merge(parts), mats[0], coll=coll)
    b = mesh_obj(name + "_b", v, f, mats[1], dict(rnd=np.repeat(rn.rand(n), 12)), coll=coll)
    SP = np.vstack(SP)
    nn = fbm(SP * 26 + seed, 3)
    m = nn > 0.30 - 0.55 * snow
    SP = SP[m]
    r = rn.uniform(0.0016, 0.0034, len(SP)) + 0.0075 * np.clip(nn[m] - 0.30 + 0.55 * snow, 0, 0.55)
    SP[:, 2] += 0.0025 + r * 0.35
    SP += rn.normal(size=SP.shape) * np.array([0.0016, 0.0016, 0.0008])
    c = blobs(SP, r, 0.0013, name + "_c", mats[2], coll, seed)
    return [a, b, c]


def shrub(name, seed, coll, mats, H=0.30, snow=0.5):
    """leafless spiky shrub"""
    rn = np.random.RandomState(seed)
    parts = []
    SP = []

    def grow(p, d, l, r, lev):
        n = 14
        pts = [p]
        for i in range(n):
            d = d + rn.normal(size=3) * 0.10 + np.array([0, 0, 0.018])
            d /= np.linalg.norm(d)
            pts.append(pts[-1] + d * l / n)
        pts = np.array(pts)
        parts.append(tube(pts, np.linspace(r, r * 0.45, n + 1), 7))
        flat = 1 - abs(d[2]) * 0.6
        k = rn.rand(int(l / 0.0016)) < flat
        u = rn.uniform(0, n, k.sum())
        q = np.stack([np.interp(u, np.arange(n + 1), pts[:, i]) for i in range(3)], 1)
        SP.append(q)
        if lev:
            for i in range(rn.randint(3, 6)):
                j = rn.randint(3, n)
                e = d + rn.normal(size=3) * 0.62
                e /= np.linalg.norm(e)
                grow(pts[j], e, l * rn.uniform(0.40, 0.68), r * 0.58, lev - 1)

    for i in range(6):
        a = rn.uniform(0, 6.28)
        e = np.array([np.cos(a) * rn.uniform(0.3, 1.2), np.sin(a) * rn.uniform(0.3, 1.2), 1.0])
        grow(
            np.array([rn.normal() * 0.012, rn.normal() * 0.012, -0.02]),
            e / np.linalg.norm(e),
            H * rn.uniform(0.6, 1),
            0.0027,
            3,
        )
    a = mesh_obj(name + "_a", *merge(parts), mats[0], coll=coll)
    SP = np.vstack(SP)
    nn = fbm(SP * 24 + seed, 3)
    m = nn > 0.36 - 0.5 * snow
    SP = SP[m]
    r = rn.uniform(0.0013, 0.0024, len(SP)) + 0.006 * np.clip(nn[m] - 0.36 + 0.5 * snow, 0, 0.5)
    SP[:, 2] += 0.0010 + r * 0.5
    SP += rn.normal(size=SP.shape) * 0.0009
    return [a, blobs(SP, r, 0.0012, name + "_c", mats[2], coll, seed)]


def join(objs, name):
    for o in bpy.context.view_layer.objects:
        o.select_set(False)
    with bpy.context.temp_override(
        active_object=objs[0], object=objs[0], selected_objects=objs, selected_editable_objects=objs
    ):
        bpy.ops.object.join()
    objs[0].name = name
    return objs[0]


def grass(name, seed, coll, mat, H=0.2):
    rn = np.random.RandomState(seed)
    P = []
    for i in range(16):
        a = rn.uniform(0, 6.28)
        h = H * rn.uniform(0.45, 1.1)
        b = h * rn.uniform(0.1, 0.7)
        t = np.linspace(0, 1, 18)
        q = np.stack(
            [
                np.cos(a) * (rn.uniform(0, 0.012) + b * t**2.2),
                np.sin(a) * (rn.uniform(0, 0.012) + b * t**2.2),
                h * t - 0.03 - 0.25 * b * t**3,
            ],
            1,
        )
        P.append(tube(q, np.linspace(0.0013, 0.0004, 18), 5))
        if rn.rand() < 0.6:
            c = q[-7:]
            P.append(beads(np.repeat(c, 3, 0) + rn.normal(size=(21, 3)) * 0.0022, rn.uniform(0.0010, 0.0021, 21), 1))
    return mesh_obj(name, *merge(P), mat, coll=coll)
