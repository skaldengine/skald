"""Materialien: Schnee, Rinde, Fels, Nadeln, Zweige, Gras"""

from lib import Sh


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
