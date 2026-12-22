"""Leib und Kopf mit Augen und Zähnen"""

import numpy as np

import sdf as S
from skraw import Part
from .netze import bogen, dorn, fest, gewichte, gitter, normalen, rohr
from .relief import narben, schuppen
from .rumpf import koerper, radius
from .schaedel import AUGE, lippe, oberkopf, unterkiefer
from .skelett import FEIN, IDX, PI, V, einheit, gl, ss


def richte(p, n, d, t):
    q = p + n * d[:, None]
    N = normalen(q, t)
    return q, np.where(((N * n).sum(1) < 0)[:, None], -N, N)


def leib(teile):
    p, n, t = S.mesh(koerper, (-7.1, -2.95, -0.6), (7.1, 1.25, 15.9), 0.0175 * FEIN)
    print("Leib", len(p), flush=True)
    z = p[:, 2]
    phi = np.arctan2(p[:, 0], p[:, 1])
    ap = np.abs(phi)
    innen = ss(0.22, 0.05, np.hypot(p[:, 0], p[:, 1]) - radius(np.clip(z, -0.5, 15.8), phi))
    hals = 0.35 * ss(4, 2, z)
    bauch = innen * ss(2.30 - hals, 2.55 - hals, ap) * ss(13.5, 11, z)

    def groesse(q):
        a = np.abs(np.arctan2(q[:, 0], q[:, 1]))
        z = q[:, 2]
        g = 0.055 + 0.075 * ss(-0.5, 4.5, z) * ss(15, 7, z) + 0.03 * gl(a, 0.3, 0.5)
        return np.where(np.abs(q[:, 0]) > 1.3, 0.062, g) * np.where(q[:, 1] < -1.5, 0.75, 1)

    h, fuge, zuf = schuppen(p, groesse, 3)
    g = groesse(p)
    tief, na = narben(p, n)
    # Bauchschilde: quer liegende Platten, hinten überlappend
    b = z / 0.26 + 0.10 * S.noise(p, 1.2, 2)
    fb = b - np.floor(b)
    platte = (0.35 + 0.65 * fb) * ss(0, 0.10, fb) * ss(1, 0.955, fb)
    fugeb = ss(0.12, 0.02, np.minimum(fb, 1 - fb))
    d = (
        (h * g * 0.24 * (0.7 + 0.6 * zuf) * (1 - 0.75 * na)) * (1 - bauch)
        + bauch * platte * 0.040
        + tief
        + 0.006 * S.noise(p, 14, 3, 0.6, 5)
    )
    f = fuge * (1 - bauch) + fugeb * bauch
    q, N = richte(p, n, d, t)
    ao = S.occlusion(koerper, p, n, (0.05, 0.15, 0.45, 1.1)) * (1 - 0.45 * f)
    hell = np.clip(
        bauch * (0.75 + 0.25 * zuf)
        + 0.9 * na
        + 0.55 * innen * ss(1.75, 2.5, ap) * (1 - bauch) * ss(0.25, 0.75, zuf + 0.4 * S.noise(p, 0.9, 3, 0.5, 7))
        + 0.25 * ss(0.25, 0.6, S.noise(p, 0.55, 4, 0.55, 21)),
        0,
        1,
    ) * (1 - 0.5 * f)
    j, w = gewichte(p)
    teile.append(Part("l_haut", q, N, t, col=np.stack([ao, 0 * ao, zuf, hell], 1), joints=j, weights=w))


def kopf(teile):
    for fn, name, lo, hi in (
        (oberkopf, "head", (-0.75, -0.40, -2.2), (0.75, 0.65, 0.42)),
        (unterkiefer, "jaw", (-0.6, -0.56, -2.05), (0.6, 0.02, 0.06)),
    ):
        p, n, t = S.mesh(fn, lo, hi, 0.0095 * FEIN)
        gk = lambda q: (
            0.020
            + 0.026 * ss(-1.5, -0.2, q[:, 2])
            + 0.034 * ss(0.06, 0.20, q[:, 1] + 0.10 * (q[:, 2] + 1.2)) * ss(0.24, 0.08, np.abs(q[:, 0]))
            + 0.03 * ss(0.30, 0.42, q[:, 1])
        )
        h, fuge, zuf = schuppen(p, gk, 8, 0.4)
        g = gk(p)
        q = p.copy()
        q[:, 0] = np.abs(q[:, 0])
        maul = ss(0.03, -0.01, S.ell(q, (0, -0.13, -1.12), (0.225, 0.13, 0.80)))
        lid = ss(0.075, 0.03, np.abs(S.ell(q, AUGE, (0.145, 0.125, 0.15))))
        tief, na = narben(p, n)
        d = (
            h * g * 0.30 * (0.6 + 0.7 * zuf) * (1 - maul) * (1 - 0.7 * na) * (1 - 0.6 * lid)
            + tief * 0.7
            + 0.0035 * S.noise(p, 26, 3, 0.6, 5)
            + maul * 0.006 * np.sin(p[:, 2] * 70) * ss(-0.02, -0.1, p[:, 1])
        )
        q2, N = richte(p, n, d, t)
        ao = S.occlusion(fn, p, n, (0.02, 0.06, 0.15, 0.35)) * (1 - 0.45 * fuge * (1 - maul))
        hell = np.clip(
            0.8 * na
            + 0.6 * ss(-0.12, -0.32, p[:, 1]) * (0.4 + 0.6 * zuf)
            + 0.35 * ss(0.3, 0.7, S.noise(p, 1.6, 4, 0.55, 2)),
            0,
            1,
        ) * (1 - 0.5 * fuge)
        mt = maul[t].mean(1) > 0.5
        j, w = fest(len(p), name)
        if name == "head":
            k = ss(-0.05, 0.38, p[:, 2])
            j[:, 1] = IDX["spine_00"]
            w[:, 0] = 1 - k
            w[:, 1] = k
        for mat, sel in (("l_haut", ~mt), ("l_maul", mt)):
            i, inv = np.unique(t[sel], return_inverse=True)
            if len(i):
                teile.append(
                    Part(
                        mat,
                        q2[i],
                        N[i],
                        inv.reshape(-1, 3),
                        col=np.stack([ao, 0 * ao, zuf, hell], 1)[i],
                        joints=j[i],
                        weights=w[i],
                    )
                )
        print(name, len(p), flush=True)


def auge(teile):
    for x in (-1, 1):
        c = AUGE * V(x, 1, 1)
        g = einheit(V(0.90 * x, 0.06, -0.42))
        a = einheit(np.cross(g, V(0, 1, 0)))
        b = np.cross(a, g)
        T, A = np.meshgrid(np.linspace(0, PI, 28), np.linspace(0, 2 * PI, 49), indexing="ij")
        d = (
            g * np.cos(T)[..., None] + (a * np.cos(A)[..., None] * x + b * np.sin(A)[..., None]) * np.sin(T)[..., None]
        ).reshape(-1, 3)
        t = gitter(28, 49)
        p = c + d * 0.118
        fn = np.cross(p[t[400, 1]] - p[t[400, 0]], p[t[400, 2]] - p[t[400, 0]])
        t = t if fn @ d[t[400, 0]] > 0 else t[:, ::-1]
        j, w = fest(len(p), "head")
        teile.append(
            Part(
                "l_auge",
                p,
                d,
                t,
                uv=np.stack([A.ravel() / (2 * PI), 1 - T.ravel() / PI], 1),
                col=np.tile(V(1, 0, 0.5, 0), (len(p), 1)),
                joints=j,
                weights=w,
            )
        )
        # Lider: zwei Wülste, das obere finster herabgezogen
        for hoch, r, w0 in ((1, 0.030, 1.25), (-1, 0.024, 1.15)):
            f = np.linspace(-w0, w0, 40)
            r0 = (
                einheit(
                    g * np.cos(f)[:, None]
                    - a * x * np.sin(f)[:, None]
                    + b
                    * (hoch * (0.36 if hoch > 0 else 0.46) * np.cos(f * 1.2) + (0.10 * np.sin(f) if hoch > 0 else 0))[
                        :, None
                    ]
                )
                * 0.126
            )
            q, N, T2, tv, uv = rohr(c + r0, r * (0.5 + 0.5 * np.cos(f * 1.1)), 12)
            j, w = fest(len(q), "head")
            teile.append(Part("l_haut", q, N, T2, col=np.tile(V(0.55, 0, 0.5, 0.15), (len(q), 1)), joints=j, weights=w))


def zaehne(teile):
    r = np.random.default_rng(2)
    for x in (-1, 1):
        for oben in (1, 0):
            for i, z in enumerate(np.arange(-1.93, -0.62, 0.098 + 0.012 * (1 - oben)) + (0 if oben else 0.05)):
                if r.random() < 0.13 and abs(z + 1.7) > 0.15:
                    continue
                lang = (0.07 + 0.10 * r.random() ** 1.5) * (
                    1 + 1.5 * gl(z, -1.66 if oben else -1.78, 0.07) + 0.45 * gl(z, -1.15, 0.16)
                )
                br = np.interp(
                    -z, [0.6, 1.0, 1.5, 1.95], [0.335, 0.275, 0.20, 0.10] if oben else [0.34, 0.27, 0.185, 0.09]
                )
                s = -1 if oben else 1
                a = V(x * br, -0.115 + lippe(z) - s * 0.05, z)
                e = a + V(x * (0.012 + 0.03 * r.random()), s * (lang + 0.05), 0.03 + 0.05 * r.random())
                dorn(
                    teile,
                    "l_zahn",
                    bogen(a, (a + e) / 2 + V(x * 0.012, 0, -0.02), e, 10),
                    0.026 * (0.8 + lang * 2.2),
                    "head" if oben else "jaw",
                    nu=9,
                    seed=i,
                    dunkel=False,
                )
    q, N, T, tv, uv = rohr(
        bogen((0, -0.27, -0.35), (0, -0.18, -1.0), (0, -0.235, -1.62), 40),
        0.10 * np.sin(np.linspace(0.35, 3.05, 40)) ** 0.5 + 0.005,
        20,
        0,
        1.25,
    )
    q[:, 1] = -0.24 + (q[:, 1] + 0.24) * 0.55
    j, w = fest(len(q), "jaw")
    teile.append(
        Part(
            "l_maul",
            q,
            einheit(N * V(0.55, 1, 0.55)),
            T,
            col=np.tile(V(0.8, 0, 0.5, 0), (len(q), 1)),
            joints=j,
            weights=w,
        )
    )
