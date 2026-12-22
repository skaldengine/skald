"""Der Held: gepanzerter Wächter mit Affenmaske. Aufruf: python art/held.py [Teile neu …]   (alles neu: python
art/held.py alle)
Reihenfolge von null: python art/held_tuch.py, python art/held_tex.py, python art/held.py"""

from held_ruestung import *
import held_tuch, skraw, pickle, time

DIR = held_tuch.DIR
ZIEL = os.path.join(ROOT, "cache", "art", "models", "held.skraw")


# ---------------- Skelett: Umhang nach der Simulation, Rock nach den Beintaschen
def tuch(n):
    d = np.load(os.path.join(DIR, "tuch_%s.npz" % n))
    return d["P"].astype(F)


def schoss_r(y):
    v = (0.985 - y) / 0.42
    return 0.196 + 0.066 * v, 0.172 + 0.050 * v  # Halbachsen der Beintaschen auf Höhe y


def schoss(th, y, off=0.0):
    a, b = schoss_r(y)
    return np.stack(
        [np.sin(th) * (a + off), np.broadcast_to(y, np.shape(th)), -np.cos(th) * (b + off) + 0.004], -1
    ).astype(F)


CC, CR, SC, SR = 7, 6, 10, 3


def skelett():
    from scipy.ndimage import gaussian_filter1d

    P = tuch("umhang")
    n, m = P.shape[:2]
    G = gaussian_filter1d(P, n / 9, axis=0, mode="nearest")
    g = np.stack(
        [
            [G[int(round(a * (n - 1) / (CC - 1))), int(round(b * (m - 1) / CR))] for b in range(CR + 1)]
            for a in range(CC)
        ]
    )
    R.sheet("cape", "chest", g)
    R.sheet(
        "skirt",
        "hips",
        np.stack(
            [
                [schoss(np.array(a / SC * 2 * np.pi), 0.985 - 0.50 * b / SR, -0.02) for b in range(SR + 1)]
                for a in range(SC)
            ]
        ),
    )


skelett()


# ---------------------------------------------------------------- Gewichte
def fest(P, **k):
    """feste Mischung: fest(P, clav_r=.4, arm_r=.6)"""
    J = np.zeros((len(P), 4), np.uint8)
    W = np.zeros((len(P), 4), F)
    for i, (n, w) in enumerate(k.items()):
        J[:, i] = R.i[n]
        W[:, i] = w
    return J, W


def starr(c, n, namen, k=0.05):
    J, W = R.weights(np.atleast_2d(c).astype(F), namen, k)
    return np.repeat(J, n, 0), np.repeat(W, n, 0)  # je Platte (Mitte c) ein Satz für n Ecken


def rock_w(P):
    """Beintaschen, Rock und was daran hängt: oben an der Hüfte, darunter am Oberschenkel der eigenen Seite, vorn und
    hinten in der Mitte weich gemischt.
    Der Stoff der Maschine schwingt höchstens gut 40 Grad aus, im Sprint stieße der Schenkel hindurch"""
    P = np.atleast_2d(P)
    n = len(P)
    t = 0.88 * st(0.955, 0.74, P[:, 1])
    r = st(-0.085, 0.085, P[:, 0])
    J = np.zeros((n, 4), np.uint8)
    J[:] = [R.i["hips"], R.i["leg_l"], R.i["leg_r"], 0]
    return J, np.stack([1 - t, t * (1 - r), t * r, 0 * t], 1).astype(F)


def schurz_w(P):
    """Schurz: geht mit dem Rock, sein freies Ende schwingt am Stoff (vordere Knochenreihe)"""
    P = np.atleast_2d(P)
    J, W = rock_w(P)
    JS, WS = R.sheet_weights("skirt", np.zeros(len(P), F), np.clip((0.985 - P[:, 1]) / 0.50, 0, 1), True)
    return R.blend((J, W), (JS, WS), 0.40 * st(0.86, 0.50, P[:, 1]))


def am(p):
    """starres Teil: überall die Gewichte seiner Mitte"""
    J, W = rock_w(np.asarray(p, F))
    return lambda P: (np.repeat(J, len(P), 0), np.repeat(W, len(P), 0))


def glatt_w(namen, k):
    return lambda P: R.weights(P, namen, k)


def teil(mat, P, N, T, w, uv=None, B=None, A=None, G=None):
    C = np.zeros((len(P), 4), F)
    C[:, 0] = 1
    C[:, 1] = 0 if G is None else G
    C[:, 2] = 0.5 if B is None else B
    C[:, 3] = 0 if A is None else A
    J, W = w(P) if callable(w) else w
    return skraw.Part(mat, P, N, T, uv, C, J, W)


def spiegel(p):
    """linke Seite aus der rechten"""
    q = skraw.Part(
        p.mat,
        p.pos * V(-1, 1, 1),
        p.nrm * V(-1, 1, 1),
        p.tris[:, ::-1],
        p.uv.copy(),
        p.col.copy(),
        None,
        p.weights.copy(),
    )
    m = np.arange(256)
    for n, i in R.i.items():
        if n.endswith("_r"):
            m[i] = R.i[n[:-2] + "_l"]
    q.joints = m[p.joints].astype(np.uint8)
    return q


def beide(L):
    L = L if isinstance(L, list) else [L]
    return L + [spiegel(p) for p in L]


def trennen(S, P, N, T, mats, w, uv=None, B=None):
    """Netz nach Marken auf Werkstoffe verteilen (um Hundertstelmillimeter versetzt: gemeinsame Ecken dürfte der Packer
    nie vereinfachen, das Strahlennetz bliebe riesig); Kanten außen heller (B), Mulden bekommen Belag (A)"""
    m = S.marke(P)
    k = woelbung(P, N, T, 3)
    M = m[T]
    t = np.where(M[:, 1] == M[:, 2], M[:, 1], M[:, 0])
    out = []
    b = np.clip(0.46 + 0.20 * nz(P, 11, 3, s=4) + 0.0011 * np.clip(k - 70, 0, 400), 0, 1)
    a = np.clip(-0.0040 * (k + 45), 0, 1)
    J, W = w(P) if callable(w) else w
    U = None if uv is None else uv(P)
    for g in np.unique([mats.get(int(x), mats[0]) for x in np.unique(t)]):
        q = T[np.isin(t, [x for x in np.unique(t) if mats.get(int(x), mats[0]) == g])]
        i, j = np.unique(q, return_inverse=True)
        out.append(
            teil(
                g,
                P[i] - N[i] * (2e-5 * len(out)),
                N[i],
                j.reshape(-1, 3).astype(np.uint32),
                (J[i], W[i]),
                None if U is None else U[i],
                b[i],
                a[i],
            )
        )
    return out


def gussteil(S, kasten, h, ziel, mats, w, uv=None):
    P, N, T = netz(S, *kasten, h)
    P, N, T = duenner(S, P, N, T, ziel)
    return trennen(S, P, N, T, mats, w, uv)


# ---------------------------------------------------------------- Lamellen, Schnüre, Bänder
def _lam():
    u = np.array([-1, -0.95, -0.84, -0.45, 0, 0.45, 0.84, 0.95, 1.0])
    v = np.array([0, 0.025, 0.08, 0.28, 0.52, 0.70, 0.82, 0.91, 0.965, 0.990, 1.0])
    return np.meshgrid(u, v, indexing="ij")


def lamellen(C, X, Y, B, H, r, seed, rund=0.42, t=0.0024, w=None, mat="h_lamelle", schnur=True, oben=False):
    """Platten an den Punkten C (Mitte), X Breitenrichtung, Y nach oben, B/H Maße, r Krümmungsradius der Unterlage. Jede
    Platte ist ein eigenes, leicht anderes Stück und hängt starr an ihren Knochen"""
    g = np.random.RandomState(seed)
    n = len(C)
    Z = np.cross(X, Y)
    U, Vv = _lam()
    nu, nv = U.shape
    B = np.broadcast_to(B, n) * g.uniform(0.95, 1.03, n)
    H = np.broadcast_to(H, n) * g.uniform(0.97, 1.03, n)
    # leicht verkantet, einzelne stehen ab
    a = g.normal(0, 0.034, n)
    c, s = np.cos(a)[:, None], np.sin(a)[:, None]
    X, Y = X * c + Y * s, Y * c - X * s
    k = g.normal(0, 0.042, n) + (g.rand(n) > 0.93) * g.uniform(0.03, 0.12, n)
    c, s = np.cos(k)[:, None], np.sin(k)[:, None]
    Y, Z = Y * c + Z * s, Z * c - Y * s
    g1 = g.normal(0, 0.045, n)
    c, s = np.cos(g1)[:, None], np.sin(g1)[:, None]
    X, Z = X * c + Z * s, Z * c - X * s
    # Umriss: unten rund, oben gekappt; v = 0 oben
    d = np.clip((Vv - (1 - rund)) / rund, 0, 1)
    br = np.sqrt(np.clip(1 - (d * 0.94) ** 2.6, 0, 1))
    d2 = np.clip((0.07 - Vv) / 0.07, 0, 1)
    br = br * (1 - 0.10 * d2 * d2)
    x = U * br
    e = np.minimum(1 - np.abs(U), np.minimum(Vv, (1 - Vv)) * 1.6)
    fase = np.clip(e / 0.085, 0, 1) ** 0.8
    P = []
    x0 = x.ravel()[None] * B[:, None] / 2
    y0 = (0.5 - Vv.ravel()[None]) * H[:, None]
    z0 = (
        -(x0**2) / (2 * np.broadcast_to(r, n)[:, None])
        + (t * (0.15 + 0.85 * fase)).ravel()[None]
        + 0.0011 * np.exp(-((U.ravel() / 0.13) ** 2))[None] * (fase.ravel()[None])
        - 0.0012 * ((Vv.ravel() - 0.5) ** 2 * 4)[None] * g.uniform(-0.6, 1.4, n)[:, None]
    )
    P = C[:, None] + X[:, None] * x0[..., None] + Y[:, None] * y0[..., None] + Z[:, None] * z0[..., None]
    Q = P - Z[:, None] * (z0 + (x0**2) / (2 * np.broadcast_to(r, n)[:, None]) + 0.0006)[..., None]
    i = np.arange((nu - 1) * nv).reshape(nu - 1, nv)[:, :-1].ravel()
    T0 = np.r_[np.stack([i, i + nv, i + nv + 1], 1), np.stack([i, i + nv + 1, i + 1], 1)]
    m = nu * nv
    # Rand und Rückseite teilen sich die Ecken mit der Vorderseite: sonst lässt sich die Platte für Ferne und Strahlen
    # nicht vereinfachen
    rand = np.r_[
        np.arange(nu) * nv,
        (nu - 1) * nv + np.arange(1, nv),
        np.arange(nu - 2, -1, -1) * nv + nv - 1,
        np.arange(nv - 2, 0, -1),
    ]
    l = len(rand)
    r2 = np.roll(rand, -1)
    un = np.arange(l) + m
    u2 = np.roll(un, -1)
    T1 = np.r_[np.stack([rand, un, u2], 1), np.stack([rand, u2, r2], 1)]
    li = np.r_[m, m + l - np.arange(1, nv - 1), m + l - (nv - 2) - 1]
    re_ = m + nu - 1 + np.arange(nv)
    T2 = np.r_[np.stack([li[:-1], li[1:], re_[1:]], 1), np.stack([li[:-1], re_[1:], re_[:-1]], 1)]
    pos = np.concatenate([P, Q[:, rand]], 1)
    k_ = pos.shape[1]
    p0 = pos[0]
    kreuz = lambda T: np.cross(p0[T[:, 1]] - p0[T[:, 0]], p0[T[:, 2]] - p0[T[:, 0]])
    T0 = T0 if (kreuz(T0) @ Z[0]).mean() > 0 else T0[:, ::-1]
    T1 = T1 if (kreuz(T1) * (p0[T1].mean(1) - P[0].mean(0))).sum() > 0 else T1[:, ::-1]
    T2 = T2 if (kreuz(T2) @ Z[0]).mean() < 0 else T2[:, ::-1]
    T = np.r_[T0, T1, T2]
    TT = (T[None] + np.arange(n)[:, None, None] * k_).reshape(-1, 3).astype(np.uint32)
    PP = pos.reshape(-1, 3).astype(F)
    NN = normalen(PP, TT)
    z = g.randint(0, 16, n)
    sp = np.where(g.rand(n) > 0.5, 1, -1)[:, None]
    uv0 = np.stack(
        [
            (x.ravel()[None] * sp * 0.46 + 0.5 + (z % 4)[:, None]) / 4,
            (Vv.ravel()[None] * 0.92 + 0.04 + (z // 4)[:, None]) / 4,
        ],
        -1,
    )
    uv = np.concatenate([uv0, uv0[:, rand]], 1).reshape(-1, 2)
    J, W = w(C)
    JJ, WW = np.repeat(J, k_, 0), np.repeat(W, k_, 0)
    kante = np.concatenate([np.clip(1 - fase.ravel() * 1.05, 0, 1), np.ones(l) * 0.6])
    out = [
        teil(
            mat,
            PP,
            NN,
            TT,
            (JJ, WW),
            uv,
            (np.repeat(g.uniform(0.25, 0.62, n), k_) + 0.30 * np.tile(kante, n)).clip(0, 1),
        )
    ]
    if schnur:
        # je Platte zwei Paar Schnurstege, die in den Löchern verschwinden, dazu die Querschnur
        wege = []
        ww = []
        for sx in (-0.52, 0.52):
            for y1, y2 in ((0.10, 0.24), (0.62, 0.80))[0 if oben else 1 :]:
                t_ = np.linspace(0, 1, 5)
                y = (0.5 - (y1 + (y2 - y1) * t_))[None] * H[:, None]
                xx = (sx * B / 2)[:, None] + g.normal(0, 0.0003, (n, 1))
                zz = (
                    t
                    + 0.0004
                    - xx**2 / (2 * np.broadcast_to(r, n)[:, None])
                    + np.sin(t_ * np.pi)[None] ** 0.5 * 0.0017
                    - 0.0012 * (t_ * 0 + 1) * (np.abs(t_ - 0.5) > 0.49)
                )
                wege.append(
                    C[:, None] + X[:, None] * xx[..., None] + Y[:, None] * y[..., None] + Z[:, None] * zz[..., None]
                )
                ww.append((J, W))
        weg = np.concatenate(wege)
        out.append(
            schnuere(
                weg,
                0.00135,
                (np.concatenate([a[0] for a in ww]), np.concatenate([a[1] for a in ww])),
                up=np.tile(Z, (len(wege), 1)),
                flach=0.72,
                seiten=5,
                seed=seed,
            )
        )
    return out


def schnuere(weg, r, w, up=None, seiten=6, flach=1.0, mat="h_schnur", seed=0, spitz=False, uvs=0.02):
    """Viele gleich lange Schläuche auf einmal: weg (n, k, 3), w = Gewichte je Schlauch (n,4) oder je Punkt (n·k,4)"""
    n, k = weg.shape[:2]
    t = np.gradient(weg, axis=1)
    t /= np.linalg.norm(t, axis=2)[..., None].clip(1e-9)
    u = np.broadcast_to(
        np.asarray((0, 0, 1.0) if up is None else up, float)[:, None]
        if np.ndim(up) == 2
        else np.asarray((0, 0, 1.0) if up is None else up, float),
        weg.shape,
    )
    s = np.cross(t, u)
    s /= np.linalg.norm(s, axis=2)[..., None].clip(1e-6)
    b = np.cross(s, t)
    a = np.arange(seiten + 1) / seiten * 2 * np.pi
    rr = (
        np.broadcast_to(np.asarray(r, float), (n, k))
        if np.ndim(r) != 1 or len(np.atleast_1d(r)) != k
        else np.broadcast_to(r, (n, k))
    )
    if seiten == 2:
        P = np.stack([weg - s * rr[..., None], weg + s * rr[..., None]], 2).reshape(-1, 3)
        N = np.repeat(b, 2, 1).reshape(-1, 3)
        N *= np.sign((N * np.repeat(u.reshape(-1, 3), 2, 0)).sum(1) + 1e-9)[:, None]
        i = np.arange(k - 1) * 2
        T = np.r_[np.stack([i, i + 1, i + 3], 1), np.stack([i, i + 3, i + 2], 1)]
        uv = np.stack(
            [
                np.tile([0.2, 0.8], n * k),
                np.repeat(np.tile(np.linspace(0, 1, k), n) + np.repeat(np.random.RandomState(seed).rand(n), k), 2)
                * 0.3,
            ],
            1,
        )
        J, W = w
        f = k * 2
        return teil(
            mat,
            P.astype(F),
            N.astype(F),
            (T[None] + np.arange(n)[:, None, None] * k * 2).reshape(-1, 3).astype(np.uint32),
            (np.repeat(J, f, 0), np.repeat(W, f, 0)),
            uv.astype(F),
            np.repeat(np.random.RandomState(seed + 1).uniform(0.2, 0.7, n), f),
        )
    q = s[:, :, None] * np.cos(a)[:, None] + b[:, :, None] * np.sin(a)[:, None] * flach
    P = (weg[:, :, None] + q * rr[:, :, None, None]).reshape(-1, 3)
    N = s[:, :, None] * np.cos(a)[:, None] * flach + b[:, :, None] * np.sin(a)[:, None]
    N = (N / np.linalg.norm(N, axis=-1)[..., None].clip(1e-9)).reshape(-1, 3)
    m = seiten + 1
    i = (np.arange(k - 1)[:, None] * m + np.arange(seiten)[None]).ravel()
    T = np.r_[np.stack([i, i + m + 1, i + m], 1), np.stack([i, i + 1, i + m + 1], 1)]
    if (np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]]) * N[T[:, 0]]).sum() < 0:
        T = T[:, ::-1]
    TT = (T[None] + np.arange(n)[:, None, None] * k * m).reshape(-1, 3).astype(np.uint32)
    L = (
        np.concatenate([np.zeros((n, 1)), np.cumsum(np.linalg.norm(np.diff(weg, axis=1), axis=2), 1)], 1)
        + np.random.RandomState(seed).rand(n)[:, None]
    )
    uv = np.stack(
        [np.broadcast_to(np.arange(m) / seiten, (n, k, m)), np.broadcast_to((L / uvs * 0.16)[..., None], (n, k, m))], -1
    ).reshape(-1, 2)
    J, W = w
    f = k * m if len(J) == n else m
    return teil(
        mat,
        P.astype(F),
        N.astype(F),
        TT,
        (np.repeat(J, f, 0), np.repeat(W, f, 0)),
        uv.astype(F),
        np.repeat(np.random.RandomState(seed + 1).uniform(0.2, 0.7, n), k * m),
    )


def seil(P, r, w, litzen=3, gang=5.2, mat="h_schnur", n=None, seed=0):
    """Geschlagenes Seil aus Litzen entlang der Punkte"""
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = n or max(int(L[-1] / (r * 0.55)), 8)
    s = np.linspace(0, L[-1], n)
    q = np.stack([np.interp(s, L, np.asarray(P)[:, k]) for k in range(3)], 1)
    t = np.gradient(q, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    u = np.cross(t, V(0.31, 0.9, 0.29))
    u /= np.linalg.norm(u, axis=1)[:, None]
    v = np.cross(t, u)
    weg = np.stack(
        [
            q
            + (
                u * np.cos(s / r / gang * 2 * np.pi + k * 2 * np.pi / litzen)[:, None]
                + v * np.sin(s / r / gang * 2 * np.pi + k * 2 * np.pi / litzen)[:, None]
            )
            * r
            * 0.52
            for k in range(litzen)
        ]
    )
    J, W = w(q.astype(F))
    return schnuere(
        weg,
        r * 0.54,
        (np.tile(J, (litzen, 1)), np.tile(W, (litzen, 1))),
        up=(0.2, 0.1, 0.97),
        seiten=8,
        mat=mat,
        seed=seed,
        uvs=r * 4,
    )


def band(P, N, breite, dicke, w, mat, zu=False, uvs=0.24, B=None, kanten=0.3):
    """Riemen: P Mittellinie, N Außenrichtung; Querschnitt mit gerundeten Kanten"""
    P = np.asarray(P, float)
    N = np.asarray(N, float)
    t = np.gradient(P, axis=0) if not zu else (np.roll(P, -1, 0) - np.roll(P, 1, 0))
    t /= np.linalg.norm(t, axis=1)[:, None]
    N = N - t * (N * t).sum(1)[:, None]
    N /= np.linalg.norm(N, axis=1)[:, None]
    s = np.cross(N, t)
    br = np.broadcast_to(breite, len(P))
    prof = np.array(
        [
            (-1, 0),
            (-1, 0.55),
            (-0.96, 0.88),
            (-0.88, 1.0),
            (-0.5, 1.03),
            (0, 1.05),
            (0.5, 1.03),
            (0.88, 1.0),
            (0.96, 0.88),
            (1, 0.55),
            (1, 0),
            (0, -0.02),
        ]
    )
    m = len(prof)
    n = len(P)
    Q = (
        (P[:, None] + s[:, None] * prof[None, :, :1] * br[:, None, None] / 2 + N[:, None] * prof[None, :, 1:] * dicke)
        .reshape(-1, 3)
        .astype(F)
    )
    i = np.arange(n if zu else n - 1)[:, None]
    j = np.arange(m)[None]
    a = (i * m + j).ravel()
    b = (((i + 1) % n) * m + j).ravel()
    c = (((i + 1) % n) * m + (j + 1) % m).ravel()
    d = (i * m + (j + 1) % m).ravel()
    T = np.r_[np.stack([a, b, c], 1), np.stack([a, c, d], 1)].astype(np.uint32)
    if (
        np.cross(Q[T[:, 1]] - Q[T[:, 0]], Q[T[:, 2]] - Q[T[:, 0]])
        * (Q[T[:, 0]] - np.repeat(P + N * dicke * 0.5, m, 0)[T[:, 0]])
    ).sum() < 0:
        T = T[:, ::-1]
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    uv = np.stack([np.repeat(L, m) / uvs, np.tile(prof[:, 0] * 0.5 + 0.5, n) * 0.5], 1)
    return teil(
        mat,
        Q,
        normalen(Q, T),
        T,
        w,
        uv,
        np.clip(0.42 + 0.25 * nz(Q, 14, 3, s=6) + kanten * np.tile((np.abs(prof[:, 0]) > 0.9) * 1.0, n), 0, 1),
    )


# ---------------------------------------------------------------- Teile
TEILE = {}


def baue(f):
    TEILE[f.__name__] = f
    return f


KOPF = lambda P: fest(P, head=1.0)


@baue
def maske_():
    S = maske()
    return gussteil(
        S,
        ((-0.125, 1.50, -0.165), (0.125, 1.80, 0.01)),
        0.00075,
        170000,
        {0: "h_maske", 1: "h_zahn", 2: "h_dunkel", 3: "h_maske", 4: "h_dunkel", 5: "h_maske"},
        KOPF,
    )


@baue
def helm_():
    S = helm()
    return gussteil(
        S,
        ((-0.15, 1.58, -0.14), (0.15, 1.90, 0.19)),
        0.0008,
        150000,
        {0: "h_eisen", 1: "h_bronze", 4: "h_dunkel"},
        KOPF,
    )


@baue
def gesicht():
    """Dunkler Kopf hinter der Maske, in den Augenhöhlen zwei schwach glimmende Augen"""
    S = Form()
    S.ell((0, 1.672, -0.004), (0.074, 0.098, 0.080))
    S.ell((0, 1.62, -0.03), (0.052, 0.07, 0.055), 0.03)
    S.kurve([(0, 1.60, 0.01), (0, 1.47, 0.025)], [0.058, 0.066], 0.03, sp=False)
    a = gussteil(
        S,
        ((-0.1, 1.42, -0.12), (0.1, 1.8, 0.12)),
        0.003,
        6000,
        {0: "h_dunkel"},
        lambda P: R.weights(P, ["head", "neck", "chest"], 0.06),
    )
    E = Form()
    E.ell(c(3.0, 0.95, 7.7), (0.0135,) * 3)
    b = gussteil(E, ((-0.06, 1.65, -0.10), (0.06, 1.70, -0.05)), 0.0009, 2500, {0: "h_auge"}, KOPF)
    for p in b:
        p.col[:, 2] = np.exp(-(((1 + p.nrm[:, 2]) / 0.055) ** 2))  # nur die Iris glimmt (glow_mask = -1)
    return a + b


@baue
def brust_():
    S = brust()
    return gussteil(
        S, KASTEN["brust"], 0.0009, 200000, {0: "h_eisen", 1: "h_bronze", 4: "h_dunkel"}, lambda P: fest(P, chest=1.0)
    )


def tiere():
    c_ = os.path.join(DIR, "tier.pkl")
    if os.path.exists(c_) and os.path.getmtime(c_) > os.path.getmtime(os.path.join(ROOT, "art", "held_ruestung.py")):
        return pickle.load(open(c_, "rb"))
    S = tier()
    P, N, T = netz(S, *KASTEN["tier"], 0.0008)
    out = []
    for z in (60000, 24000):
        p, n, t = duenner(S, P, N, T, z)
        out.append(
            trennen(S, p, n, t, {0: "h_bronze", 1: "h_zahn", 3: "h_bronze", 4: "h_dunkel"}, lambda q: fest(q, hips=1.0))
        )
    pickle.dump(out, open(c_, "wb"))
    return out


def setze(L, mitte, vorn, oben, sc, w):
    """Tierkopf mit Blickrichtung vorn an einen Ort setzen"""
    z = -np.asarray(vorn, float)
    z /= np.linalg.norm(z)
    x = np.cross(np.asarray(oben, float), z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    M = np.stack([x, y, z], 1)
    out = []
    for p in L:
        P = (p.pos @ M.T * sc + np.asarray(mitte)).astype(F)
        out.append(skraw.Part(p.mat, P, (p.nrm @ M.T).astype(F), p.tris, p.uv, p.col, *w(P)))
    return out


@baue
def schultern():
    G, K = tiere()
    w = lambda P: fest(P, clav_r=0.42, arm_r=0.58)
    v = V(0.80, 0.20, -0.60)
    v = v / np.linalg.norm(v)
    out = setze(G, SB + v * 0.090 + V(0, 0.004, 0), v, (-0.26, 0.96, 0.06), 0.98, w) + gussteil(
        schulterblech(), KASTEN["schulterblech"], 0.0009, 42000, {0: "h_eisen", 1: "h_bronze"}, w
    )
    # Kappe darunter und Lamellenreihen am Oberarm
    ax = R.d
    o = -R.inw
    f = V(0, 0, -1)
    A = R.A
    for i in range(5):
        h = 0.075 + 0.0335 * i
        rr = 0.083 - 0.0035 * i
        n = 9
        th = np.radians(np.linspace(-112, 112, n + 1) + (12.5 if i % 2 else 0) - 6)
        th = th[: n + (0 if i % 2 else 1)]
        D = np.cos(th)[:, None] * o + np.sin(th)[:, None] * f
        Xt = -np.sin(th)[:, None] * o + np.cos(th)[:, None] * f
        C = A + ax * h + D * (rr + 0.0016 * (np.arange(len(th)) % 2))[:, None]
        Y = np.broadcast_to(-ax, C.shape) * np.cos(0.13) + D * -np.sin(0.13)
        Xx = np.where((np.cross(Xt, Y) * D).sum(1)[:, None] > 0, Xt, -Xt)
        w = (
            lambda i: (
                lambda P: (
                    fest(P, clav_r=0.30 * (1 - i / 3), arm_r=1 - 0.30 * (1 - i / 3)) if i < 3 else fest(P, arm_r=1.0)
                )
            )
        )(i)
        out += lamellen(C, Xx, Y, 0.036, 0.052, rr, 20 + i, w=w, oben=i == 0)
    # Stoffpolster unter den Lamellen, Bronzekante unten
    th = np.radians(np.linspace(-118, 118, 40))
    D = np.cos(th)[:, None] * o + np.sin(th)[:, None] * f
    out.append(band(A + ax * 0.238 + D * 0.0675, D, 0.012, 0.0035, lambda P: fest(P, arm_r=1.0), "h_leder"))
    S = Form(False)
    S.kurve([A + ax * 0.03, A + ax * 0.12, A + ax * 0.232], [0.079, 0.077, 0.066])
    S.schale(0.006)
    S.ebene(A - o * 0.030, -o, 0.004)
    S.ebene(A + ax * 0.05, -ax, 0.003)
    S.ebene(A + ax * 0.236, ax, 0.002)
    out += gussteil(
        S, ((0.12, 1.18, -0.10), (0.42, 1.52, 0.12)), 0.0022, 6000, {0: "h_leder"}, lambda P: fest(P, arm_r=1.0)
    )
    return beide(out)


@baue
def schienen():
    a = gussteil(
        armschiene(),
        KASTEN["armschiene"],
        0.0009,
        36000,
        {0: "h_eisen", 1: "h_bronze", 5: "h_leder", 6: "h_schnur3"},
        lambda P: fest(P, fore_r=1.0),
    )
    b = gussteil(
        beinschiene(),
        KASTEN["beinschiene"],
        0.001,
        40000,
        {0: "h_eisen", 1: "h_bronze", 5: "h_leder"},
        lambda P: fest(P, shin_r=1.0),
    )
    k = setze(
        tiere()[1],
        V(0.100, 0.505, -0.052),
        (0.08, 0.10, -1),
        (0, 1, 0.10),
        0.74,
        lambda P: fest(P, shin_r=0.62, leg_r=0.38),
    )
    return beide(a + b + k)


@baue
def haende():
    return beide(
        gussteil(
            hand(),
            KASTEN["hand"],
            0.0007,
            46000,
            {0: "h_eisen", 1: "h_bronze", 5: "h_leder"},
            lambda P: R.weights(P, ["fore_r", "hand_r", "fingers_r"], 0.026),
        )
    )


@baue
def stiefel_():
    return beide(
        gussteil(
            stiefel(),
            KASTEN["stiefel"],
            0.0008,
            40000,
            {0: "h_eisen", 1: "h_bronze", 5: "h_leder", 7: "h_sohle"},
            lambda P: R.weights(P, ["shin_r", "foot_r", "toe_r"], 0.05),
        )
    )


def ring_auf(f, y, off, n=720):
    """Umfang einer Fläche f(th, y, off) nach Bogenlänge: Funktion Länge → Winkel, Gesamtlänge"""
    th = np.linspace(0, 2 * np.pi, n + 1)
    P = f(th, y, off)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    return (lambda s: np.interp(np.asarray(s) % L[-1], L, th)), L[-1]


def reihe(f, y, off, s, B, H, seed, w, neig=0.10, **k):
    """Lamellen an den Bogenlängen s einer Fläche; neig kippt den unteren Rand über die nächste Reihe"""
    th = ring_auf(f, y, off)[0](s)
    e = 0.01
    P = f(th, np.full(len(th), y), off + 0.0016 * (np.arange(len(th)) % 2))
    X_ = f(th + e, np.full(len(th), y), off) - f(th - e, np.full(len(th), y), off)
    X_ /= np.linalg.norm(X_, axis=1)[:, None]
    Y = f(th, np.full(len(th), y + 0.01), off) - f(th, np.full(len(th), y - 0.01), off)
    Y /= np.linalg.norm(Y, axis=1)[:, None]
    Z = np.cross(X_, Y)
    aus = P * V(1, 0, 1)
    m = (Z * aus).sum(1) < 0
    X_[m] *= -1
    Z[m] *= -1
    c_, s_ = np.cos(neig), np.sin(neig)
    Y = Y * c_ - Z * s_
    return lamellen(P.astype(F), X_, Y, B, H, 0.16, seed, w=w, **k)


def bauch_f(th, y, off):
    y = np.broadcast_to(y, np.shape(th))
    p = np.array(PROF)
    a, b, z = [np.interp(y, p[:, 0], p[:, k]) + (off if k < 3 else 0) for k in (1, 2, 3)]
    s, c_ = np.sin(th), np.cos(th)
    k = (np.abs(s) ** 2.3 + np.abs(c_) ** 2.3) ** (-1 / 2.3)
    return np.stack([s * k * a, y, -c_ * k * b + z], -1)


@baue
def lamellen_():
    out = []
    w = glatt_w(["hips", "spine", "chest"], 0.06)
    for i in range(5):
        y = 1.158 - 0.0305 * i
        off = (0.0135, 0.0205, 0.0235, 0.0250, 0.0260)[i]
        L = ring_auf(bauch_f, y, off)[1]
        n = int(L / 0.0275)
        out += reihe(bauch_f, y, off, (np.arange(n) + 0.5 * (i % 2)) * L / n, 0.0325, 0.046, 40 + i, w, oben=i == 0)
    # Beintaschen: zwei vorn, zwei hinten, vorn Platz für den Schurz
    for i in range(9):
        y = 0.940 - 0.0385 * i
        L = ring_auf(schoss, y, 0)[1]
        f = ring_auf(schoss, y, 0)[0]
        q = np.linspace(0, L * 0.99999, 2000)
        t = np.degrees(f(q))
        wl = lambda a: np.interp(a, t, q)
        for j, (a0, a1) in enumerate(((26 + 0.5 * i, 84), (90, 168), (192, 270), (276, 334 - 0.5 * i))):
            if i == 8 and j in (1, 2):
                continue
            s0, s1 = wl(a0), wl(a1)
            n = int(round((s1 - s0) / 0.0300))
            s = s0 + (np.arange(n) + 0.5) * (s1 - s0) / n
            s = s if i % 2 == 0 else np.r_[s - (s1 - s0) / n / 2, s1]
            out += reihe(schoss, y, 0.0, s, 0.0355, 0.056, 60 + i * 5 + j, rock_w, neig=0.115, oben=i == 0)
    # Einfassung der Taschen in Leder mit Bronzeknöpfen
    kn = Form(False)
    for j, (a0, a1, yu) in enumerate(((24, 86, 0.594), (88, 170, 0.632), (190, 272, 0.632), (274, 336, 0.594))):
        vo = np.linspace(0, 4.2, 30)
        a = np.radians(
            np.r_[
                a0 + vo * (a0 == 24),
                np.linspace(a0 + 4.2 * (a0 == 24), a1 - 4.2 * (a1 == 336), 50),
                a1 - (vo * (a1 == 336))[::-1],
            ]
        )
        y = np.r_[np.linspace(0.975, yu, 30), np.full(50, yu), np.linspace(yu, 0.975, 30)]
        P = schoss(a, y, 0.0045)
        N = P * V(1, 0, 1)
        N = N / np.linalg.norm(N, axis=1)[:, None]
        k = np.ones(len(P), bool)
        k[[29, 79]] = 0
        P, N = P[k], N[k]
        P = np.stack([np.convolve(np.pad(P[:, q], 2, "edge"), np.ones(5) / 5, "valid") for q in range(3)], 1)
        out.append(band(P, N, 0.017, 0.0042, rock_w, "h_leder"))
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        for s in np.arange(0.03, L[-1], 0.042):
            i = np.searchsorted(L, s).clip(0, len(P) - 1)
            kn.ell(P[i] + N[i] * 0.0040, (0.0042,) * 3)
    out += gussteil(kn, ((-0.32, 0.55, -0.28), (0.32, 1.0, 0.28)), 0.0012, 18000, {0: "h_bronze"}, rock_w)

    # Nackenschutz: vier Reihen am Helmrand, nach unten ausgestellt
    def nack(th, y, off):
        v = (1.632 - np.asarray(y)) / 0.13
        return np.stack(
            [
                np.sin(th) * (0.0985 + 0.050 * v + off),
                np.broadcast_to(y, np.shape(th)),
                -np.cos(th) * (0.116 + 0.046 * v + off) + 0.010 + 0.012 * v,
            ],
            -1,
        )

    for i in range(4):
        y = 1.603 - 0.027 * i
        t = np.linspace(68 + 3 * i, 292 - 3 * i, 400)
        P = nack(np.radians(t), y, 0)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        n = int(L[-1] / 0.0262)
        th = np.radians(np.interp((np.arange(n) + 0.5 * (i % 2) + 0.25) * L[-1] / n, L, t))
        f, LL = ring_auf(nack, y, 0)
        s = np.interp(th, f(np.linspace(0, LL * 0.99999, 3000)), np.linspace(0, LL, 3000))
        out += reihe(
            nack,
            y,
            0,
            s,
            0.0305,
            0.041,
            120 + i,
            (lambda i: lambda P: fest(P, head=1 - 0.13 * i, neck=0.13 * i))(i),
            neig=0.12,
            oben=i == 0,
        )
    return out


@baue
def guertel():
    out = []
    w = glatt_w(["hips", "spine"], 0.06)
    th = np.linspace(0, 2 * np.pi, 181)[:-1]
    P = bauch_f(th, np.full(180, 1.003) + 0.004 * np.sin(th * 2 + 1), 0.0345)
    N = P * V(1, 0, 1)
    N /= np.linalg.norm(N, axis=1)[:, None]
    out.append(band(P, N, 0.056, 0.0060, w, "h_leder", zu=True))
    for dy in (-0.0195, 0.0195):
        out.append(band(P + V(0, dy, 0) + N * 0.0058, N, 0.0075, 0.0022, w, "h_leder2", zu=True))
    K = Form(False)
    for t in np.radians([33, 52, 71, 95, 120, 145, 168, 192, 215, 240, 265, 289, 308, 327]):
        p = bauch_f(np.array([t]), 1.003 + 0.004 * np.sin(t * 2 + 1), 0.0345)[0]
        n = p * V(1, 0, 1)
        n /= np.linalg.norm(n)
        x = np.cross(V(0, 1, 0), n)
        M = np.stack([x, V(0, 1, 0), n], 1)
        K.quader(p + n * 0.0062, (0.0145, 0.0175, 0.0026), 0.0022, 0.0004, M)
        q = spirale((0, 0), 0.0095, 0.0018, 90, 1.5, 22)
        K.kurve(
            [p + n * 0.0092 + x * a + V(0, b, 0) for a, b in q], np.linspace(0.0024, 0.0014, 22), 0.0004, up=n, form=1.5
        )
        [
            K.ell(p + n * 0.0085 + x * a * 0.0115 + V(0, b * 0.0145, 0), (0.0019,) * 3, 0.0002)
            for a in (-1, 1)
            for b in (-1, 1)
        ]
    out += gussteil(K, ((-0.24, 0.95, -0.2), (0.24, 1.05, 0.2)), 0.0008, 25000, {0: "h_bronze"}, w)
    out += setze(tiere()[1], V(0, 1.004, -0.147), (0, 0.06, -1), (0, 1, 0), 0.80, lambda P: fest(P, hips=1.0))
    # Seil um die Hüfte mit Knoten und Enden
    th = np.linspace(0.5, 2 * np.pi + 0.42, 260)
    p = bauch_f(th, 0.967 + 0.010 * np.cos(th - 1.0), 0.046)
    out.append(seil(p, 0.0056, w))
    k = bauch_f(np.array([0.46]), 0.966, 0.056)[0]
    out.append(
        seil(
            spline(
                np.array(
                    [
                        k + V(*q) * 0.011
                        for q in (
                            (-1.3, 0.2, 0.3),
                            (0.2, 1.1, -0.5),
                            (1.2, 0.1, 0.1),
                            (0.1, -1.0, -0.7),
                            (-0.8, 0.4, -0.9),
                            (0.6, 0.9, -0.2),
                            (0.9, -0.7, 0.4),
                            (-0.6, -0.9, 0.1),
                            (-1.2, 0.5, -0.3),
                        )
                    ]
                ),
                80,
            ),
            0.0056,
            w,
        )
    )
    for d, L in ((-0.010, 0.23), (0.014, 0.17)):
        q = spline(
            np.array(
                [k + V(0, -0.008, 0), k + V(d * 0.6, -0.05, -0.004)]
                + [np.r_[schoss(np.array(0.46 + d * 4), k[1] - L * f, 0.022)] for f in (0.45, 0.75, 1.0)]
            ),
            70,
        )
        out.append(seil(q, 0.0052, rock_w))
        out += quaste(q[-1], 0.055, 90, 0.0095, rock_w, int(L * 100))
    return out


def quaste(p, L, n, r, w, seed, mat="h_quaste"):
    """Troddel: gewickelter Kopf und hängende Fäden"""
    g = np.random.RandomState(seed)
    a = g.uniform(0, 2 * np.pi, n)
    q = np.sqrt(g.rand(n)) * r * 0.7
    t = np.linspace(0, 1, 7)
    D = np.stack([np.cos(a), 0 * a, np.sin(a)], 1)
    weg = (
        p
        + D[:, None] * (q[:, None] * (0.7 + 0.75 * t[None] ** 1.2) + g.normal(0, 0.0012, (n, 1)) * t)[..., None]
        + V(0, -1, 0) * (t[None] * L * g.uniform(0.8, 1.08, (n, 1)))[..., None]
    )
    J, W = w(p[None].astype(F))
    K = Form(False)
    K.ell(p, (r * 0.95, r * 1.05, r * 0.95))
    K.ring(p - V(0, r * 0.95, 0), (0, 1, 0), r * 0.72, r * 0.22, r * 0.1)
    return [
        schnuere(
            weg, np.linspace(0.0009, 0.0005, 7), (np.repeat(J, n, 0), np.repeat(W, n, 0)), seiten=3, mat=mat, seed=seed
        )
    ] + gussteil(
        K,
        (p - r * 2.4, p + r * 2.4),
        0.0009,
        5000,
        {0: "h_bronze"},
        lambda P: (np.repeat(J, len(P), 0), np.repeat(W, len(P), 0)),
    )


@baue
def anhang():
    """Beutel, Kürbisflasche, Gebetsperlen, Holztäfelchen"""
    out = []
    t = np.radians(104)
    p = schoss(np.array(t), 0.905, 0.034)
    n = p * V(1, 0, 1)
    n = n / np.linalg.norm(n)
    x = np.cross(V(0, 1, 0), n)
    M = np.stack([x, V(0, 1, 0), n], 1)
    S = Form(False)
    S.quader(p, (0.047, 0.050, 0.021), 0.019, 0, M)
    S.ell(p - V(0, 0.022, 0), (0.047, 0.036, 0.028), 0.02, M)
    S.auf()
    S.quader(p + V(0, 0.018, 0) + n * 0.003, (0.050, 0.037, 0.0225), 0.017, 0, M)
    S.ell(p + V(0, -0.050, 0) + n * 0.02, (0.038, 0.038, 0.05), 0.004, M, mode=1)
    S.zu(0.001)
    S.ell(p + n * 0.0275 + V(0, -0.004, 0), (0.0075, 0.0075, 0.005), 0.0008, tag=1)
    S.rauh(0.0014, 38, 3, 3)
    out += gussteil(S, (p - 0.085, p + 0.085), 0.0012, 20000, {0: "h_leder", 1: "h_bronze"}, am(p))
    for s in (-1, 1):
        out.append(
            band(
                [
                    p + x * s * 0.028 + V(0, h, 0) + n * (0.026 - 0.006 * (h > 0.04))
                    for h in np.linspace(-0.004, 0.088, 12)
                ],
                [n] * 12,
                0.011,
                0.0028,
                am(p),
                "h_leder2",
            )
        )
    p = schoss(np.array(np.radians(243)), 0.845, 0.046)
    K = Form(False)
    K.ell(p - V(0, 0.030, 0), (0.036, 0.038, 0.036))
    K.ell(p + V(0, 0.020, 0), (0.023, 0.025, 0.023), 0.018)
    K.kurve([p + V(0, 0.04, 0), p + V(0.002, 0.060, 0)], [0.0085, 0.0065], 0.008, glatt=False)
    K.zyl(p + V(0.002, 0.066, 0), (0, 1, 0), 0.0078, 0.006, 0.0015, tag=1)
    K.rauh(0.0011, 30, 3, 6)
    out += gussteil(K, (p - 0.09, p + 0.09), 0.0012, 14000, {0: "h_kuerbis", 1: "h_holz"}, am(p))
    out.append(
        seil(
            spline(
                np.array([p + V(np.cos(a) * 0.0155, 0.0005 * a, np.sin(a) * 0.0155) for a in np.linspace(0, 12.5, 26)]),
                130,
            ),
            0.0022,
            am(p),
        )
    )
    out.append(
        seil(
            spline(
                np.array(
                    [
                        p + V(0.010, 0.004, 0.010),
                        p + V(0.012, 0.05, 0.008),
                        schoss(np.array(np.radians(243)), 0.955, 0.028),
                    ]
                ),
                40,
            ),
            0.0024,
            am(p),
        )
    )
    # Täfelchen an Schnüren
    for i, (a, L) in enumerate(((58, 0.115), (63.5, 0.150), (69, 0.095))):
        q0 = schoss(np.array(np.radians(a)), 0.965, 0.026)
        q1 = schoss(np.array(np.radians(a)), 0.965 - L, 0.020)
        n = q1 * V(1, 0, 1)
        n = n / np.linalg.norm(n)
        x = np.cross(V(0, 1, 0), n)
        r_ = rot("z", (-5, 4, -2)[i])
        M = np.stack([x, V(0, 1, 0), n], 1) @ r_
        T_ = Form(False)
        T_.quader(q1 - V(0, 0.028, 0), (0.0115, 0.030, 0.0024), 0.0016, 0, M)
        T_.zyl(q1 - V(0, 0.006, 0), n, 0.0028, 0.01, 0, 0.0006, mode=1)
        T_.rauh(0.0004, 60)
        out += gussteil(T_, (q1 - V(0.04, 0.07, 0.04), q1 + V(0.04, 0.03, 0.04)), 0.0008, 2500, {0: "h_holz"}, am(q1))
        out.append(
            seil(spline(np.array([q0, (q0 + q1) / 2 + n * 0.003, q1 - V(0, 0.006, 0) + n * 0.003]), 30), 0.0016, am(q1))
        )
    return out


def stoffnetz(q, fein, zu, uvm, mat, w, dicke=0.0, hem=None, A=None, maske=None):
    """Simuliertes Gitter fein unterteilen (glatte Kurven), Ausschnitte entfernen, feine Knitter zugeben"""
    from scipy.ndimage import map_coordinates

    n, m = q.shape[:2]
    nu, nv = int(n * fein), int(m * fein)
    u = np.linspace(0, n if zu else n - 1, nu + 1 if zu else nu)
    v = np.linspace(0, m - 1, nv)
    U, Vv = np.meshgrid(u, v, indexing="ij")
    Q = np.pad(q, ((6, 6), (0, 0), (0, 0)), "wrap") if zu else q
    P = np.stack(
        [map_coordinates(Q[..., k], [U + (6 if zu else 0), Vv], order=3, mode="nearest") for k in range(3)], -1
    )
    nu = P.shape[0]
    P = P.reshape(-1, 3).astype(F)
    i = np.arange((nu - 1) * nv).reshape(nu - 1, nv)[:, :-1].ravel()
    T = np.r_[np.stack([i, i + nv, i + nv + 1], 1), np.stack([i, i + nv + 1, i + 1], 1)]
    uu = (U / (n if zu else n - 1)).ravel().astype(F)
    vv = (Vv / (m - 1)).ravel().astype(F)
    N = normalen(P, T)
    if zu:
        a, b = np.arange(nv), np.arange(nv) + (nu - 1) * nv
        N[a] = N[b] = (N[a] + N[b]) / 2
    if maske is not None:
        k = maske(uu, vv, P)
        T = T[k[T].min(1) > 0]
    P = (
        P
        + N
        * (
            0.0007 * nz(np.stack([uu * uvm[0], vv * uvm[1], 0 * uu], 1), 55, 3, s=2)
            + 0.0010 * nz(np.stack([uu * uvm[0], vv * uvm[1], 0 * uu], 1), 17, 2, s=5)
        )[:, None]
    )
    i, j = np.unique(T, return_inverse=True)
    T = j.reshape(-1, 3).astype(np.uint32)
    P, uu, vv = P[i], uu[i], vv[i]
    N = normalen(P, T)
    N = N / np.linalg.norm(N, axis=1)[:, None].clip(1e-9)
    return P, N, T, uu, vv


def aussen(P, N, T, mitte):
    """Wicklung so drehen, dass die Normalen von der Körpermitte weg zeigen"""
    return (P, N, T) if (N * (P - mitte)).sum() > 0 else (P, -N, T[:, ::-1])


@baue
def aermel():
    q = tuch("aermel").copy()
    h = (q - R.A) @ R.d
    c0 = R.A + h[..., None] * R.d
    D = q - c0
    r = np.linalg.norm(D, axis=-1)
    z = np.interp(h, [0.235, 0.262, 0.29, 0.33], [0.2, 0.056, 0.043, 0.036])
    q = c0 + D * np.minimum(1, z / r.clip(1e-6))[..., None]
    P, N, T, u, v = stoffnetz(q, 1.25, True, (0.42, 0.60), None, None)
    ax = R.A + (P - R.A) @ R.d[:, None] * R.d
    P, N, T = aussen(P, N, T, ax)
    uv = np.stack([u * 0.42, v * 0.62], 1)
    return beide(
        [
            teil(
                "h_steppe",
                P,
                N,
                T,
                lambda P: R.weights(P, ["clav_r", "arm_r", "fore_r"], 0.075),
                uv,
                0.5 + 0.35 * nz(P, 13, 3, s=1),
                0.55 * st(0.1, 0.6, nz(P, 9, 4, s=8)),
            )
        ]
    )


@baue
def hose():
    q = tuch("hose").copy()
    y = q[..., 1]
    D = q - np.stack([0 * y + R.N[0] + (R.H[0] - R.N[0]) * st(0.5, 0.93, y), y, 0 * y], -1)
    r = np.linalg.norm(D, axis=-1)
    q = (
        q
        - D
        + D
        * np.minimum(1, np.interp(y, [0.44, 0.50, 0.56, 0.62], [0.052, 0.058, 0.070, 0.2]) / r.clip(1e-6))[..., None]
    )
    P, N, T, u, v = stoffnetz(q, 1.0, True, (0.60, 0.55), None, None)
    P, N, T = aussen(P, N, T, np.stack([0 * P[:, 0] + R.H[0], P[:, 1], 0 * P[:, 0]], 1))
    uv = np.stack([u * 0.6, v * 0.58], 1)
    return beide(
        [
            teil(
                "h_leinen",
                P,
                N,
                T,
                lambda P: R.weights(P, ["hips", "leg_r", "shin_r"], 0.08),
                uv,
                0.5 + 0.35 * nz(P, 13, 3, s=1),
                st(0.75, 1.0, v + 0.2 * nz(P, 12, 3)) * 0.8,
            )
        ]
    )


@baue
def rock():
    q = tuch("rock").copy()
    y = q[..., 1]
    a, b = schoss_r(y)
    lose = 1 + 0.10 * st(0.60, 0.46, y) - 0.15 * st(0.60, 0.70, y)
    k = np.sqrt((q[..., 0] / ((a - 0.009) * lose)) ** 2 + ((q[..., 2] - 0.004) / ((b - 0.009) * lose)) ** 2)
    s = np.where(k > 1, 1 / k, 1)
    q[..., 0] *= s
    q[..., 2] = (q[..., 2] - 0.004) * s + 0.004

    def weg(u, v, P):
        h = (
            0.955
            + 0.035 * nz(np.stack([u * 26, 0 * u, 0 * u], 1), 1, 4, 0.6, 3)
            - 0.10 * np.exp(-(((u - 0.155) / 0.0035) ** 2))
            - 0.13 * np.exp(-(((u - 0.62) / 0.003) ** 2))
            - 0.09 * np.exp(-(((u - 0.84) / 0.004) ** 2))
        )
        return v < h

    P, N, T, u, v = stoffnetz(q, 1.15, True, (2.4, 0.56), None, None, maske=weg)
    P, N, T = aussen(P, N, T, P * V(0, 1, 0))
    uv = np.stack([u * 2.4, v * 0.56], 1)
    return [
        teil(
            "h_rock",
            P,
            N,
            T,
            rock_w,
            uv,
            0.5 + 0.35 * nz(P, 11, 3, s=1),
            np.clip(st(0.70, 1.02, v + 0.16 * nz(P, 14, 4, s=2)), 0, 1),
        )
    ] + fransen(P, T, u, v, rock_w, "h_rockfaden", 5, 0.016, lambda v: v > 0.3)


def relief(satz, uv):
    """Höhe einer gekachelten Oberfläche an den Ecken: Stickerei bekommt echte Dicke"""
    from PIL import Image, ImageFilter
    from scipy.ndimage import map_coordinates

    h = (
        np.asarray(
            Image.open(os.path.join(ROOT, "cache", "art", "textures", satz + "_height.png"))
            .convert("L")
            .filter(ImageFilter.GaussianBlur(6)),
            F,
        )
        / 255
    )
    H, B = h.shape
    return np.clip(
        (map_coordinates(h, [(uv[:, 1] % 1) * H, (uv[:, 0] % 1) * B], order=1, mode="wrap") - 0.26) / 0.22, 0, 1
    )


@baue
def schurz():
    from scipy.ndimage import gaussian_filter

    gaussian = lambda z: gaussian_filter(z, (12, 3), mode="nearest")
    q = tuch("schurz").copy()
    x, y = q[..., 0], q[..., 1]
    a, b = schoss_r(y)
    fl = st(0.985, 0.90, y)
    a, b = a - 0.036 * (1 - fl) + 0.004, b - 0.030 * (1 - fl) + 0.004
    q[..., 2] = (
        np.minimum(q[..., 2] + 0.022 * (1 - fl), 0.004 - b * np.sqrt(np.clip(1 - (x / a) ** 2, 0.05, 1)))
        - 0.10 * (0.17 - 0.17 * np.sqrt(np.clip(1 - (x / 0.2) ** 2, 0, 1))) * 0
        + 0.35 * (q[..., 2] - gaussian(q[..., 2]))
    )

    def weg(u, v, P):
        h = (
            0.965
            + 0.03 * nz(np.stack([u * 11, 0 * u, 0 * u], 1), 1, 4, 0.6, 9)
            - 0.07 * np.exp(-(((u - 0.30) / 0.016) ** 2))
        )
        return v < h

    U, W_ = np.meshgrid(np.linspace(0, 1, q.shape[0]), np.linspace(0, 1, q.shape[1]), indexing="ij")
    s_ = U * 1.0 + 0.07 * np.sin(W_ * 3.1 + 0.6)
    fa = 0.5 + 0.5 * np.sin(s_ * 2 * np.pi * 2.6 + 0.7 + 0.5 * np.sin(W_ * 4))
    q[..., 2] -= (0.013 * fa**1.4 + 0.005 * (0.5 + 0.5 * np.sin(s_ * 2 * np.pi * 5.7 + 2 + W_ * 2))) * st(
        0.04, 0.55, W_
    )
    P, N, T, u, v = stoffnetz(q, 2.1, False, (0.2, 0.6), None, None, maske=weg)
    P, N, T = aussen(P, N, T, P * V(1, 1, 0))
    b = (u - 0.5) * (0.152 + 0.068 * v)
    uv = np.stack([b, v * 0.60], 1)
    P0 = P - N * 0.0028
    P = (
        P
        + N
        * (
            0.0009 * relief("h_brokat", uv / 0.16) * (np.minimum(u, 1 - u) * 0.19 > 0.021)
            + 0.0016 * st(0.026, 0.019, np.minimum(u, 1 - u) * 0.19)
        )[:, None]
    )
    N = normalen(P, T)
    N /= np.linalg.norm(N, axis=1)[:, None].clip(1e-9)
    rand = np.minimum(np.minimum(u, 1 - u) * 0.19, 1)
    t = rand[T].mean(1) < 0.021
    w = schurz_w
    out = []
    for m, k, U in (
        ("h_brokat", ~t, uv / 0.16),
        ("h_borte", t, np.stack([v * 0.60 / 0.24, 0.5 - np.clip(np.minimum(u, 1 - u) * 0.19 / 0.0255, 0, 1) * 0.5], 1)),
    ):
        i, j = np.unique(T[k], return_inverse=True)
        out.append(
            teil(
                m,
                P[i] - N[i] * (2e-5 * len(out)),
                N[i],
                j.reshape(-1, 3).astype(np.uint32),
                w,
                U[i],
                (0.5 + 0.35 * nz(P[i], 11, 3, s=1)),
                0.8 * st(0.72, 1.02, v[i] + 0.16 * nz(P[i], 14, 4, s=2)),
            )
        )
    # Eingeschlagene Kante: der Schurz ist ein doppelt gelegtes Stück Stoff, kein Blatt Papier
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1)
    e, c_ = np.unique(e, axis=0, return_counts=True)
    e = e[c_ == 1]
    i, j = np.unique(e, return_inverse=True)
    j = j.reshape(-1, 2)
    l = len(i)
    KP = np.r_[P[i], P0[i]]
    KT = np.r_[np.stack([j[:, 0], j[:, 1], j[:, 1] + l], 1), np.stack([j[:, 0], j[:, 1] + l, j[:, 0] + l], 1)].astype(
        np.uint32
    )
    m_ = P.mean(0)
    KN = normalen(KP, KT)
    KN /= np.linalg.norm(KN, axis=1)[:, None].clip(1e-9)
    out.append(
        teil(
            "h_rock",
            KP - V(0, 1e-5, 0),
            KN,
            KT,
            w,
            np.r_[uv[i], uv[i] + 0.003],
            0.4 + 0 * KP[:, 0],
            0.6 * st(0.72, 1.02, np.r_[v[i], v[i]]),
        )
    )
    return out + fransen(P, T, u, v, schurz_w, "h_goldfaden", 7, 0.022, lambda v: v > 0.3)


def fransen(P, T, u, v, w, mat, seed, L, wo, dicht=700):
    """Ausgefranste Fäden an der offenen Kante"""
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1)
    k, i, c_ = np.unique(e[:, 0].astype(np.int64) * len(P) + e[:, 1], return_index=True, return_counts=True)
    e = e[i[c_ == 1]]
    e = e[wo(v[e].min(1))]
    g = np.random.RandomState(seed)
    l = ln(P[e[:, 0]] - P[e[:, 1]])
    n = int(l.sum() * dicht)
    i = g.choice(len(e), n, p=(l / l.sum()).astype(np.float64) / (l / l.sum()).astype(np.float64).sum())
    a = g.rand(n)[:, None]
    p = P[e[i, 0]] * (1 - a) + P[e[i, 1]] * a
    t = np.linspace(0, 1, 4)
    d = g.normal(0, 0.32, (n, 3)) + V(0, -1, 0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    b = g.normal(0, 0.45, (n, 3))
    ll = L * g.uniform(0.15, 1, n) ** 1.6
    weg = (
        p[:, None]
        - d[:, None] * 0.002
        + (d[:, None] * t[None, :, None] + b[:, None] * (t[None, :, None] ** 2)) * ll[:, None, None]
    )
    J, W = w(p.astype(F))
    return [schnuere(weg, np.linspace(0.00042, 0.00016, 4), (J, W), seiten=3, mat=mat, seed=seed)]


@baue
def umhang():
    q = tuch("umhang")
    riss = (
        (0.17, 0.16, 0.006),
        (0.285, 0.30, 0.0045),
        (0.52, 0.12, 0.008),
        (0.66, 0.22, 0.005),
        (0.815, 0.34, 0.0045),
        (0.93, 0.10, 0.010),
    )

    def weg(u, v, P):
        h = 0.955 + 0.040 * nz(np.stack([u * 17, 0 * u, 0 * u], 1), 1, 5, 0.62, 2)
        for a, t, b in riss:
            h = np.minimum(
                h,
                1
                - t
                * np.clip(1 - np.abs(u - a - 0.010 * np.sin(v * 30)) / (b * (1 + 1.8 * st(1 - t, 1, v))), 0, 1) ** 0.35,
            )
        l = 1.0
        for a, b, r in ((0.36, 0.72, 0.013), (0.60, 0.83, 0.017), (0.74, 0.62, 0.009), (0.22, 0.86, 0.012)):
            l = l * (
                (((u - a) * 1.35) ** 2 + ((v - b) * 1.15) ** 2) ** 0.5
                > r * (1 + 0.5 * nz(np.stack([u * 40, v * 40, 0 * u], 1), 1, 3, s=6))
            )
        return (v < h) & (l > 0)

    P, N, T, u, v = stoffnetz(q, 1.55, False, (1.5, 1.2), None, None, maske=weg)
    P, N, T = aussen(P, N, T, P * V(1, 1, 0))
    b = 0.86 + 0.84 * v
    s = (u - 0.5) * b
    r_ = np.minimum((b / 2 - np.abs(s)), (1 - v) * 1.17)
    t = r_[T].mean(1) < 0.118
    seite = (b / 2 - np.abs(s)) < (1 - v) * 1.17
    w = lambda P: None
    J, W = R.sheet_weights("cape", u, v)
    out = []
    S_ = seite[T[:, 0]]
    mud = np.clip(st(0.74, 1.0, v + 0.17 * nz(P, 8, 5, s=2)), 0, 1)
    for m, k, U in (
        ("h_umhang", ~t, np.stack([s, v * 1.17], 1)),
        ("h_borte", t & S_, np.stack([v * 1.17 / 0.24, np.clip(0.5 - 0.5 * (b / 2 - np.abs(s)) / 0.12, 0, 0.5)], 1)),
        ("h_borte", t & ~S_, np.stack([s / 0.24, np.clip(0.5 - 0.5 * (1 - v) * 1.17 / 0.12, 0, 0.5)], 1)),
    ):
        i, j = np.unique(T[k], return_inverse=True)
        out.append(
            teil(
                m,
                P[i] - N[i] * (2e-5 * len(out)),
                N[i],
                j.reshape(-1, 3).astype(np.uint32),
                (J[i], W[i]),
                U[i],
                0.5 + 0.35 * nz(P[i], 7, 4, s=1),
                mud[i] * 0.9,
            )
        )

    def nah(p):
        from scipy.spatial import cKDTree

        i = cKDTree(P).query(p)[1]
        return J[i], W[i]

    return out + fransen(
        P,
        T,
        u,
        np.where((np.minimum(u, 1 - u) < 0.012) & (v < 0.93), 0, v),
        nah,
        "h_wollfaden",
        3,
        0.024,
        lambda v: v > 0.55,
    )


@baue
def halstuch():
    out = []
    for i, n in enumerate(("halstuch", "halstuch2")):
        q = tuch(n)
        P, N, T, u, v = stoffnetz(q, 1.7, True, (0.80, 0.20), None, None)
        P, N, T = aussen(P, N, T, P * V(0, 1, 0) + V(0, 0, 0.02))
        out.append(
            teil(
                "h_tuch",
                P,
                N,
                T,
                lambda P: R.weights(P, ["chest", "neck"], 0.05),
                np.stack([u * 0.80, v * 0.21 + i * 0.37], 1),
                0.5 + 0.35 * nz(P, 13, 3, s=1),
                0.6 * st(0.15, 0.6, nz(P, 14, 4, s=8)),
            )
        )
    return out


@baue
def gambeson():
    """Gestepptes Unterkleid am Rumpf, sichtbar an Hals und Achseln"""
    S = Form()
    S.rumpf(PROF, 0.009)
    S.kurve([R.A - R.d * 0.02, R.A + R.d * 0.07], [0.070, 0.068], 0.05, glatt=False)
    S.rauh(0.004, 22, 3, 4)
    S.ebene((0, 0.93, 0), (0, -1, 0), 0.01)
    S.ebene(R.A + R.d * 0.06, R.d, 0.004)
    return gussteil(
        S,
        ((-0.27, 0.92, -0.17), (0.27, 1.57, 0.19)),
        0.003,
        24000,
        {0: "h_steppe2"},
        glatt_w(["hips", "spine", "chest", "neck", "clav", "arm"], 0.07),
    )


def haare(p, d, n_, L, W, seed, k=5, fall=0.5, kraus=0.16, bueschel=None, spitze=0.12):
    """Strähnen: jede folgt zur Spitze hin der Mitte ihres Büschels, dünn auslaufend. Liefert Punkte (n, k+1, 3) und
    Dicken"""
    g = np.random.RandomState(seed)
    n = len(p)
    t = np.linspace(0, 1, k + 1)
    L = L * g.uniform(0.55, 1.2, n)
    d = d / ln(d)[:, None]
    s = np.cross(d, n_)
    s /= ln(s)[:, None].clip(1e-6)
    sd = g.normal(0, kraus, n)
    weg = (
        p[:, None]
        + d[:, None] * (L[:, None] * t)[..., None]
        + s[:, None] * (L[:, None] * sd[:, None] * t**1.7)[..., None]
        + V(0, -1, 0) * (L[:, None] * t**2 * fall * g.uniform(0.5, 1.4, (n, 1)))[..., None]
        - n_[:, None] * 0.0012 * (t < 0.01)[None, :, None]
    )
    if bueschel:
        from scipy.spatial import cKDTree

        m = max(n // bueschel, 1)
        z = g.choice(n, m, replace=False)
        i = z[cKDTree(p[z]).query(p)[1]]
        f = (t**1.3)[None, :, None] * g.uniform(0.35, 0.82, (n, 1, 1))
        weg = weg * (1 - f) + weg[i] * f
    weg = weg + g.normal(0, 0.0022, (n, 1, 3)) * t[None, :, None]
    return weg, W * g.uniform(0.6, 1.3, n)[:, None] * (1 - t**2.2 * (1 - spitze))[None]


def zonen(P, N, T, n, seed, keep=None):
    from figure import scatter

    return scatter(P, N, T, n, seed, keep)


@baue
def kragen():
    """Pelzkragen: Haut, dichte Unterwolle, längere Grannen in Büscheln"""
    S = Form()
    S.ring((0, 1.462, 0.034), (0, 1, 0.17), 0.150, 0.030, sp=False, sq=(1.10, 0.98))
    S.ell((0.150, 1.472, 0.030), (0.060, 0.026, 0.070), 0.04, rot("z", -14))
    S.ell((0, 1.445, 0.150), (0.13, 0.040, 0.030), 0.04)
    S.quader((0, 1.47, -0.20), (0.050, 0.10, 0.12), 0.02, 0.02, mode=1)
    P, N, T = netz(S, (-0.27, 1.37, -0.18), (0.27, 1.55, 0.24), 0.003)
    w = lambda q: R.weights(q, ["chest", "clav", "arm"], 0.07)
    out = [teil("h_fellgrund", *duenner(S, P, N, T, 6000), w)]
    m = V(0, 1.462, 0.034)
    for i, (n, L, W, b, k) in enumerate(((9000, 0.022, 0.00036, 12, 3), (9200, 0.044, 0.00037, 16, 3))):
        p, nn = zonen(P, N, T, n, 3 + i, lambda q: (q[:, 1] > 1.438) * 1.0 + 0.35 + 1.6 * st(-0.03, -0.09, q[:, 2]))
        o = (p - m) * V(1, 0.25, 1)
        o /= ln(o)[:, None]
        d = nn * 0.55 + o * 0.75 + V(0, -0.38, 0) + np.random.RandomState(i).normal(0, 0.20, p.shape).astype(F)
        weg, r = haare(p, d, nn, L * (1 - 0.50 * st(-0.045, -0.105, p[:, 2])), W, 7 + i, k, 0.45, 0.22, b)
        out.append(schnuere(weg, r, w(p), up=nn, seiten=(2, 3)[i], mat=("h_fell", "h_fell2")[i], seed=i))
    return out


@baue
def schweif():
    """Rosshaar aus der Helmtülle, lose Strähnen über dem Nacken"""
    g = np.random.RandomState(5)
    n = 900
    a = g.uniform(0, 2 * np.pi, n)
    q = np.sqrt(g.rand(n))
    o = c(0, 12.8, -8.6)
    t = np.linspace(0, 1, 13)
    L = 0.36 * g.uniform(0.45, 1.12, n)
    br = q * np.cos(a) * 0.011
    ti = q * np.sin(a) * 0.010
    s = L[:, None] * t
    bg = np.array(
        [
            [0, 0, 0],
            [0, 0.030, 0.030],
            [0, 0.022, 0.078],
            [0, -0.045, 0.112],
            [0, -0.15, 0.128],
            [0, -0.27, 0.140],
            [0, -0.40, 0.150],
        ]
    )
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(bg, axis=0), axis=1))]
    B = spline(bg, 80)
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(B, axis=0), axis=1))]
    weg = o + np.stack([np.interp(s, l, B[:, k]) for k in range(3)], -1)
    br2 = 1 + 2.6 * st(0.05, 0.30, s)
    welle = np.sin(s * 22 + a[:, None] * 0.6) * 0.004 * st(0.08, 0.3, s)
    weg[..., 0] += br[:, None] * br2 + welle + (g.normal(0, 0.020, n)[:, None] * t**2)
    weg[..., 2] += ti[:, None] * (1 + 0.9 * st(0, 0.2, s)) + (g.normal(0, 0.010, n)[:, None] * t**2)
    z = g.choice(n, 45, replace=False)
    from scipy.spatial import cKDTree

    i = z[cKDTree(np.c_[br, ti][z]).query(np.c_[br, ti])[1]]
    f = (0.15 + 0.6 * t)[None, :, None] * g.uniform(0.4, 0.95, (n, 1, 1))
    weg = weg * (1 - f) + weg[i] * f
    P = weg.reshape(-1, 3).astype(F)
    k = st(1.66, 1.42, P[:, 1]) * st(0.10, 0.16, P[:, 2])
    J, W = R.blend(fest(P, head=1.0), R.weights(P, ["neck", "chest"], 0.08), k * 0.75)
    return [schnuere(weg, 0.00052 * (1 - t**2.5 * 0.8), (J, W), seiten=3, mat="h_rosshaar", seed=4)]


# ---------------------------------------------------------------- Zusammenbau
def verdecken(L):
    """Verdeckung über alle Teile: nah und kräftig, dazu weiter und schwach. Haare zählen nur halb"""
    P = np.concatenate([p.pos for p in L])
    o = np.cumsum([0] + [len(p.pos) for p in L])
    T = np.concatenate([p.tris.astype(np.int64) + a for p, a in zip(L, o)])
    S = Strahl(P, T)
    for p in L:
        h = p.mat in HAAR
        a = verdeckung(S, p.pos, p.nrm, 8 if h else 26, 0.035 if h else 0.05, 0.0006)
        b = 1.0 if h else verdeckung(S, p.pos, p.nrm, 10, 0.16, 0.001, 7)
        k = a ** (0.6 if h else 1.15) * (1 if h else 0.45 + 0.55 * b)
        p.col[:, 0] = np.clip(k, 0.30 if p.mat in NADELN else 0.10, 1)
        print("  %-12s %8d Dreiecke" % (p.mat, len(p.tris)), flush=True)


HAAR = {"h_fell", "h_fell2", "h_rosshaar", "h_wollfaden", "h_rockfaden", "h_goldfaden", "h_quaste"}
NADELN = {
    "h_umhang": 0.018,
    "h_borte": 0.012,
    "h_brokat": 0.010,
    "h_rock": 0.018,
    "h_leinen": 0.022,
    "h_steppe": 0.020,
    "h_tuch": 0.017,
}


def nadeln(L):
    """Hält Stoff im groben Strahlennetz an seinen Falten fest. Die Maschine rührt Ecken nicht an, die zwei Materialien
    teilen:
    in regelmäßigem Abstand bekommt je eine Stoffecke ein winziges, verdecktes Dreieck aus einem anderen Material"""
    out = []
    for p in L:
        if p.mat not in NADELN or len(p.tris) < 3000:
            continue
        d = NADELN[p.mat]
        z = np.floor(p.pos / d).astype(np.int64)
        m = np.abs(p.pos - (z + 0.5) * d).sum(1)
        o = np.lexsort((m, z[:, 2], z[:, 1], z[:, 0]))
        k = np.r_[True, np.any(np.diff(z[o], axis=0) != 0, axis=1)]
        i = o[k]
        from scipy.spatial import cKDTree

        Q = p.pos[i]
        b = cKDTree(Q)
        weg = np.zeros(len(Q), bool)
        for a, c in sorted(b.query_pairs(d * 0.55)):
            weg[c] |= not weg[a]
        i = i[~weg]
        q, N = p.pos[i], p.nrm[i]
        x = np.cross(N, V(0.31, 0.9, 0.3))
        x /= np.linalg.norm(x, axis=1)[:, None].clip(1e-6)
        P = np.stack([q, q - N * 0.0004 + x * 0.0002, q - N * 0.0004 - x * 0.0002], 1).reshape(-1, 3).astype(F)
        C = np.repeat(p.col[i], 3, 0)
        C[:, 0] = 0.1
        out.append(
            skraw.Part(
                "h_dunkel",
                P,
                np.repeat(N, 3, 0),
                np.arange(len(P), dtype=np.uint32).reshape(-1, 3),
                np.zeros((len(P), 2), F),
                C,
                np.repeat(p.joints[i], 3, 0),
                np.repeat(p.weights[i], 3, 0),
            )
        )
    print("Nadeln", sum(len(p.tris) for p in out))
    return out


def bau(neu=()):
    import inspect, hashlib

    L = []
    os.makedirs(os.path.join(DIR, "teile"), exist_ok=True)
    for n, f in TEILE.items():
        if n in os.environ.get("OHNE", "").split():
            continue
        t = time.time()
        c_ = os.path.join(DIR, "teile", n + ".pkl")
        k = hashlib.md5(inspect.getsource(f).encode()).hexdigest()
        r = None
        if os.path.exists(c_) and n not in neu and "alle" not in neu:
            a, r = pickle.load(open(c_, "rb"))
            r = r if a == k else None
        if r is None:
            r = f()
            pickle.dump((k, r), open(c_, "wb"), 5)
            print("%-12s %8d Dreiecke %5.1f s" % (n, sum(len(p.tris) for p in r), time.time() - t), flush=True)
        L += r
    verdecken(L)
    L += nadeln(L)
    d = {}
    for p in L:
        d.setdefault(p.mat, []).append(p)
    skraw.write(ZIEL, [p for m in sorted(d) for p in d[m]], R.bones())
    print("Dreiecke", sum(len(p.tris) for p in L), "Knochen", len(R.b))


if __name__ == "__main__":
    bau(sys.argv[1:])
