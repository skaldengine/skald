"""Stoffe des Helden aus der Stoffsimulation von Blender: Umhang, Ärmel, Hose, Rock, Schurz.
python art/held_tuch.py [name …] baut Schnitt und Körper, ruft Blender ohne Fenster auf und legt
cache/art/held/tuch_<name>.npz ab."""

import os, sys

try:
    import bpy

    IN = True
except ImportError:
    IN = False
if IN:
    import numpy as np

    def lauf(ein, aus):
        D = np.load(ein)
        bpy.ops.wm.read_factory_settings(use_empty=True)
        sc = bpy.context.scene
        sc.render.threads_mode = "FIXED"
        sc.render.threads = 6
        hoch = lambda p: np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1)
        zur = lambda p: np.stack([p[:, 0], p[:, 2], -p[:, 1]], 1)

        def ding(n, P, T):
            m = bpy.data.meshes.new(n)
            m.from_pydata(hoch(P).tolist(), [], T.tolist())
            m.update()
            o = bpy.data.objects.new(n, m)
            sc.collection.objects.link(o)
            return o

        if len(D["KT"]):
            k = ding("koerper", D["KP"], D["KT"])
            k.modifiers.new("c", "COLLISION")
            k.collision.thickness_outer = 0.004
            k.collision.cloth_friction = float(D["reibung"])
            k.collision.use_culling = False

        def fall(P, n, selbst):
            """n Bilder ohne Eingriff rechnen: jede Änderung unterwegs setzt Blenders Stoff auf Anfang zurück"""
            o = ding("stoff", P, D["Q"])
            o.shape_key_add(name="Basis")
            r = o.shape_key_add(name="schnitt")
            r.data.foreach_set("co", hoch(D["S"]).astype(np.float32).ravel())
            r.value = 0
            g = o.vertex_groups.new(name="fest")
            for i, w in zip(np.nonzero(D["fest"])[0], D["fest"][D["fest"] > 0]):
                g.add([int(i)], float(w), "REPLACE")
            c = o.modifiers.new("t", "CLOTH")
            s = c.settings
            e = c.collision_settings
            s.quality = int(D["guete"])
            s.mass = float(D["masse"])
            s.tension_stiffness = s.compression_stiffness = float(D["steif"])
            s.shear_stiffness = float(D["steif"]) * 0.35
            s.bending_stiffness = float(D["biegung"])
            s.bending_model = "ANGULAR"
            s.tension_damping = s.compression_damping = s.shear_damping = 8
            s.bending_damping = 0.8
            s.air_damping = 2.0
            s.vertex_group_mass = "fest"
            s.pin_stiffness = 1.0
            s.rest_shape_key = o.data.shape_keys.key_blocks["schnitt"]
            e.distance_min = 0.004
            e.collision_quality = 2
            e.use_self_collision = selbst
            e.self_distance_min = 0.0022
            c.point_cache.frame_start = 1
            c.point_cache.frame_end = n
            sc.frame_end = n
            sc.frame_set(1)
            for f in range(1, n + 1):
                sc.frame_set(f)
                (f % 10 == 0) and print("  Bild", f, flush=True)
            q = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
            a = np.empty(len(q.vertices) * 3, np.float32)
            q.vertices.foreach_get("co", a)
            bpy.data.objects.remove(o)
            return zur(a.reshape(-1, 3))

        P = fall(D["P"], int(D["bilder"]), False)
        if D["selbst"]:
            P = fall(P, int(D["nach"]), True)
        np.savez(aus, P=P)

    a = sys.argv[sys.argv.index("--") + 1 :]
    lauf(a[0], a[1])
    sys.exit()

from held_ruestung import *

DIR = os.path.join(ROOT, "cache", "art", "held")
BL = r"C:\Program Files\Blender Foundation\Blender 5.3\blender.exe"


def sim(
    name,
    P,
    S,
    fest,
    form,
    koerper=None,
    bilder=110,
    guete=7,
    masse=0.35,
    steif=18,
    biegung=0.35,
    selbst=True,
    reibung=8,
    zu=False,
    nach=24,
):
    """P Anfangslage, S flacher Schnitt (beide (u·v, 3)), form = (u, v) Punkte, zu = Ring über u"""
    import subprocess

    n, m = form
    i = np.arange(n if zu else n - 1)[:, None]
    j = np.arange(m - 1)[None]
    a = (i * m + j).ravel()
    b = (((i + 1) % n) * m + j).ravel()
    Q = np.stack([a, b, b + 1, a + 1], 1)
    if koerper is None:
        KP, KT = np.zeros((0, 3)), np.zeros((0, 3), int)
    else:
        KP, _, KT = netz(koerper[0], koerper[1], koerper[2], koerper[3])
        K = koerper[0]
        P = P.astype(F)  # nichts darf im Körper anfangen, sonst zerreißt es den Stoff
        for _ in range(12):
            d = K(P)
            g = np.stack([K(P + e_) - K(P - e_) for e_ in np.eye(3, dtype=F) * 0.002], 1)
            g /= np.linalg.norm(g, axis=1)[:, None].clip(1e-6)
            P = P + g * np.clip(0.0075 - d, 0, 0.02)[:, None] * (fest < 0.5)[:, None]
    e, o = os.path.join(DIR, name + "_ein.npz"), os.path.join(DIR, "tuch_" + name + ".npz")
    np.savez(
        e,
        P=P,
        S=S,
        Q=Q,
        fest=fest.astype(F),
        KP=KP,
        KT=KT.astype(int),
        bilder=bilder,
        guete=guete,
        masse=masse,
        steif=steif,
        biegung=biegung,
        selbst=selbst,
        reibung=reibung,
        nach=nach,
    )
    t = subprocess.run(
        [BL, "--background", "--threads", "6", "--factory-startup", "--python", os.path.abspath(__file__), "--", e, o],
        capture_output=True,
        text=True,
        timeout=1500,
    )
    print(t.stdout[-400:], t.stderr[-1500:])
    r = np.load(o)["P"]
    np.savez(o, P=r.reshape(n, m, 3), S=S.reshape(n, m, 3), zu=zu)
    os.remove(e)
    return r


def huelle(schulter=True, schoss=0.0, beine=True, kragen=True):
    """Vereinfachter Körper mit Rüstung, an dem der Stoff anliegt"""
    S = Form()
    S.rumpf([q for q in PROF if q[0] < 1.47], 0.040)
    if schoss:
        S.kurve(
            [(0, 0.99, 0.0), (0, 0.80, 0.0), (0, 0.60, 0.0)],
            [0.175, 0.205, 0.235],
            0.04,
            flach=0.86,
            sp=False,
            up=(0, 0, 1),
        )
    if schulter:
        S.ell(R.A + V(0.02, 0.0, 0), (0.088, 0.085, 0.092), 0.05)
        S.kurve([R.A, R.E], [0.085, 0.070], 0.04)
    if kragen:
        S.ring((0, 1.468, 0.036), (0, 1, 0.16), 0.125, 0.046, 0.05, sp=False, sq=(1.12, 1.0))
    if beine:
        S.kurve([R.H + V(0.005, -0.02, 0), R.N], [0.108, 0.080], 0.05)
        S.kurve([R.N, R.F], [0.082, 0.068], 0.03)
    return S


def umhang():
    """Schwerer Wollumhang: oben in Falten gelegt, hängt frei hinter Schultern und Rücken"""
    n, m = 190, 170
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(0, 1, m), indexing="ij")
    u = u.ravel()
    v = v.ravel()
    L = 1.20
    b = 0.37 + 0.50 * v
    S = np.stack([u * b, 0 * u, v * L + 0.10 * u * u * v], 1)  # Schnitt: unten doppelt so weit
    th = u * 1.36 - 0.10
    w = np.pi * (9 * u + 1.1 * np.sin(u * 2.3 + 0.7) + 0.45 * np.sin(u * 7.1 + 2))
    hub = 0.55 + 0.45 * np.sin(u * 5.3 + 1) * np.sin(u * 11.7)
    oben = np.sin(w) * 0.020 * hub
    r = np.stack(
        [np.sin(th) * 0.208, 1.452 - 0.012 * u * u - 0.010 * np.sin(w * 0.5) ** 2 - 0 * v, 0.036 + np.cos(th) * 0.150],
        1,
    )
    d = np.stack([np.sin(th), 0 * u, np.cos(th)], 1)
    P = r + d * (oben + 0.03 * st(0, 0.15, v) + v * (0.16 + 0.05 * np.abs(u) + 0.05 * np.sin(u * 3 + 1)))[:, None]
    P[:, 1] -= v * L * 0.95
    P += (
        d
        * (
            np.sin(w * 0.72 + 1.3 * np.sin(u * 9) + v * 1.5) * 0.036 * st(0.0, 0.4, v) * hub
            + 0.016 * nz(np.stack([u * 3, v * 3, 0 * u], 1), 1, 2, s=3)
        )[:, None]
    )
    fest = (v < 1e-6) * 1.0
    K = huelle(schoss=1)
    return sim(
        "umhang",
        P,
        S,
        fest,
        (n, m),
        (K, (-0.36, 0.05, -0.28), (0.36, 1.54, 0.30), 0.012),
        150,
        10,
        0.30,
        120,
        3.0,
        nach=14,
    )


def aermel():
    """Rechter Ärmel, zu lang und zu weit geschnitten, an beiden Enden gehalten: staucht sich am Ellbogen"""
    n, m = 110, 130
    w, v = np.meshgrid(np.arange(n) / n * 2 * np.pi, np.linspace(0, 1, m), indexing="ij")
    w = w.ravel()
    v = v.ravel()
    o = -R.inw
    A, E, H = R.A - R.d * 0.01, R.E, R.E + (R.W - R.E) * 0.42
    l1 = np.linalg.norm(E - A)
    l2 = np.linalg.norm(H - E)
    s = v * (l1 + l2)
    c_ = np.where(s[:, None] < l1, A + R.d * s[:, None], E + R.d * (s - l1)[:, None])
    r = np.interp(v, [0, 0.12, 0.45, 0.7, 0.9, 1], [0.066, 0.072, 0.070, 0.067, 0.056, 0.045])
    D = np.cos(w)[:, None] * o + np.sin(w)[:, None] * V(0, 0, -1)
    q = np.stack([np.cos(w) * 1.3, np.sin(w) * 1.3, v * 5], 1)
    f = np.sin(v * 2 * np.pi * 8 + 1.3 * np.sin(w + 0.6) + 1.6 * nz(q, 1, 2, s=1))
    hub = (
        0.0115
        * st(0, 0.06, v)
        * st(1, 0.95, v)
        * (0.45 + 0.75 * np.exp(-(((v - 0.70) / 0.17) ** 2)) + 0.35 * nz(q, 1.3, 2, s=5))
    )
    P = c_ + D * (r + f * hub + 0.002)[:, None]
    S = np.stack([np.cos(w) * r * 1.18, v * (l1 + l2) * 1.36, np.sin(w) * r * 1.18], 1)
    K = Form(False)
    K.kurve([R.A - R.d * 0.05, R.A + R.d * 0.12, R.E, R.W], [0.058, 0.050, 0.047, 0.036], glatt=False)
    return sim(
        "aermel",
        P,
        S,
        ((v < 0.001) | (v > 0.999)) * 1.0,
        (n, m),
        (K, (0.10, 0.95, -0.08), (0.56, 1.55, 0.10), 0.008),
        110,
        10,
        0.20,
        70,
        1.1,
        zu=True,
    )


def halstuch(innen=True):
    """Halstuch in zwei Lagen: weiter Schlauch, etwas zu groß geschnitten, der auf Kragen und Brust in Falten sackt"""
    for k, (nm, r0, r1, y0, y1, L) in enumerate(
        (("halstuch", 0.084, 0.150, 1.545, 1.425, 0.185), ("halstuch2", 0.080, 0.122, 1.578, 1.485, 0.135))
    ):
        n, m = 150, 56
        u, v = np.meshgrid(np.arange(n) / n, np.linspace(0, 1, m), indexing="ij")
        u = u.ravel()
        v = v.ravel()
        th = u * 2 * np.pi
        s, c_ = np.sin(th), -np.cos(th)
        q = np.stack([s * 1.5, c_ * 1.5, v * 2.5 + k * 7], 1)
        r = (
            r0
            + (r1 - r0) * v**0.8
            + 0.012 * np.sin(v * np.pi)
            + 0.007
            * st(0, 0.2, v)
            * np.sin(2 * np.pi * 2.2 * v + 1.6 * np.sin(th + 1 + k * 2) + 2.2 * nz(q, 1, 2, s=7 + k))
        )
        y = (
            y0
            + (y1 - y0) * v**1.5
            + 0.010 * np.sin(v * np.pi)
            - 0.016 * v * (c_ < 0) * c_ * c_
            + 0.008 * np.sin(th * 2 + k) * v
        )
        P = np.stack([s * r * 1.04, y, c_ * r * 1.02 + 0.016], 1)
        w = (r0 + (r1 - r0) * v**0.8 + 0.006) * 1.06
        S = np.stack([s * w, -v * L, c_ * w], 1)
        K = Form()
        K.rumpf([q for q in PROF if q[0] < 1.52], 0.022 + 0.012 * k)
        K.kurve([(0, 1.42, 0.02), (0, 1.62, 0.012)], [0.075, 0.066], 0.03, sp=False)
        K.quader((0, 1.36, 0.02), (0.22, 0.075, 0.06), 0.05, 0.05, sp=False)
        r = sim(
            nm,
            P,
            S,
            (v < 0.013) * 1.0,
            (n, m),
            (K, (-0.30, 1.15, -0.24), (0.30, 1.66, 0.26), 0.007),
            60,
            10,
            0.15,
            70,
            9,
            zu=True,
            reibung=14,
            nach=16,
        )
    return r


def hose():
    n, m = 120, 130
    w, v = np.meshgrid(np.arange(n) / n * 2 * np.pi, np.linspace(0, 1, m), indexing="ij")
    w = w.ravel()
    v = v.ravel()
    a, b = R.H + V(-0.004, 0.0, 0), V(R.N[0], 0.455, 0)
    c_ = a + (b - a) * v[:, None]
    r = np.interp(v, [0, 0.2, 0.6, 0.85, 1], [0.100, 0.108, 0.100, 0.090, 0.064])
    P = c_ + np.stack([np.cos(w) * r, 0 * w, np.sin(w) * r], 1)
    q = np.stack([np.cos(w) * 1.2, np.sin(w) * 1.2, v * 4], 1)
    f = np.sin(v * 2 * np.pi * 7 + 1.5 * np.sin(w * 1 + 1.1) + 1.8 * nz(q, 1, 2, s=2))
    hub = 0.013 * st(0, 0.08, v) * st(1, 0.95, v) * (0.35 + 0.95 * st(0.45, 0.9, v) + 0.35 * nz(q, 1.3, 2, s=6))
    P += np.stack([np.cos(w), 0 * w, np.sin(w)], 1) * (f * hub)[:, None]
    S = np.stack([np.cos(w) * r * 1.18, -v * 0.475 * 1.34, np.sin(w) * r * 1.18], 1)
    K = Form(False)
    K.kurve([R.H + V(0, 0.02, 0), R.N, R.F], [0.090, 0.064, 0.050], glatt=False)
    K.ebene((0.006, 0, 0), (-1, 0, 0))
    return sim(
        "hose",
        P,
        S,
        ((v < 0.001) | (v > 0.999)) * 1.0,
        (n, m),
        (K, (0.0, 0.3, -0.12), (0.22, 1.0, 0.12), 0.008),
        110,
        10,
        0.20,
        70,
        0.8,
        zu=True,
    )


def rock():
    """Wollrock unter den Beintaschen: rundum in tiefe Falten gelegt"""
    n, m = 300, 90
    u, v = np.meshgrid(np.arange(n) / n, np.linspace(0, 1, m), indexing="ij")
    u = u.ravel()
    v = v.ravel()
    th = u * 2 * np.pi
    L = 0.56
    k = 23
    f = np.cos(th * k + 1.2 * np.sin(th * 3))
    r = 0.150 + 0.055 * v
    am = 0.016 + 0.018 * v
    P = np.stack([np.sin(th) * (r + am * f) * 1.04, 0.985 - L * 0.97 * v, -np.cos(th) * (r + am * f) * 0.86 + 0.004], 1)
    weit = (1.75 + 1.25 * v) / (2 * np.pi)
    S = np.stack([np.sin(th) * weit, -L * v, np.cos(th) * weit], 1)
    K = Form()
    K.rumpf(PROF, 0.004)
    K.kurve([R.H + V(0.005, -0.02, 0), R.N], [0.112, 0.098], 0.05)
    K.kurve([R.N, R.F], [0.096, 0.072], 0.03)
    return sim(
        "rock",
        P,
        S,
        (v < 1e-6) * 1.0,
        (n, m),
        (K, (-0.26, 0.05, -0.20), (0.26, 1.2, 0.20), 0.010),
        110,
        10,
        0.25,
        80,
        1.2,
        zu=True,
    )


def schurz():
    """Brokatbahn vorn"""
    n, m = 60, 150
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(0, 1, m), indexing="ij")
    u = u.ravel()
    v = v.ravel()
    L = 0.60
    b = 0.076 + 0.034 * v
    S = np.stack([u * b * 0.96, -v * L, 0 * u], 1)
    P = np.stack(
        [
            u * b * 0.96,
            0.985 - v * L * 0.985,
            -0.185
            - 0.055 * v
            + 0.028 * u * u
            + (0.007 * np.sin(u * 6 + v * 3) + 0.004 * np.sin(u * 11 - v * 4 + 1)) * (0.25 + v),
        ],
        1,
    )
    K = Form()
    K.rumpf(PROF, 0.034)
    K.kurve(
        [(0, 0.99, 0), (0, 0.80, 0), (0, 0.55, 0), (0, 0.38, 0)],
        [0.165, 0.195, 0.215, 0.215],
        0.04,
        flach=0.86,
        sp=False,
        up=(0, 0, 1),
    )
    return sim(
        "schurz",
        P,
        S,
        (v < 1e-6) * 1.0,
        (n, m),
        (K, (-0.3, 0.3, -0.28), (0.3, 1.2, 0.2), 0.010),
        4,
        9,
        0.20,
        120,
        14,
        selbst=False,
    )


if __name__ == "__main__":
    import time

    os.makedirs(DIR, exist_ok=True)
    D = os.path.join(ROOT, "cache", "bilder")
    for w in sys.argv[1:] or ["umhang", "halstuch", "aermel", "hose", "rock", "schurz"]:
        t = time.time()
        globals()[w]()
        d = np.load(os.path.join(DIR, "tuch_%s.npz" % w))
        q = d["P"]
        n, m = q.shape[:2]
        i = np.arange(n if d["zu"] else n - 1)[:, None]
        j = np.arange(m - 1)[None]
        a = (i * m + j).ravel()
        b = (((i + 1) % n) * m + j).ravel()
        T = np.r_[np.stack([a, b, b + 1], 1), np.stack([a, b + 1, a + 1], 1)]
        P = q.reshape(-1, 3)
        N = normalen(P, T)
        c = (P.max(0) + P.min(0)) / 2
        e = np.ptp(P, 0).max() * 2.2
        print(w, "%.0f s" % (time.time() - t), P.min(0), P.max(0), flush=True)
        for k, x in enumerate(((0, 0.1, 1) if w == "umhang" else (0, 0.1, -1), (0.7, 0.2, 0.7), (-0.8, 0.1, 0.3))):
            zeig(P, N, T, D + "/t%d.png" % k, c + V(*x) * e, c, 28, farbe=np.full(P.shape, (0.35, 0.06, 0.05), F))
        blatt([D + "/t%d.png" % k for k in range(3)], D + "/tuch_%s.png" % w)
