"""Materialien: altes Gold mit Email, Klingenstahl, Leder, Edelstein"""

from lib import Sh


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


def steel_mat(img):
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
