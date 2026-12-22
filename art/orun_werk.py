"""Werkbank für Orun: Gewichte, Netz auf Werkstoffe verteilen, Lamellen, Schnüre, Bänder, Stoffnetze, Haare.
Bauweise wie beim Helden (art/held.py), eigenes Skelett."""
from orun_form import *
import skraw

def fest(P, **k):
    """feste Mischung: fest(P, clav_r=.4, arm_r=.6)"""
    J = np.zeros((len(P), 4), np.uint8); W = np.zeros((len(P), 4), F)
    for i, (n, w) in enumerate(k.items()): J[:, i] = R.i[n]; W[:, i] = w
    return J, W
def starr(c, n, namen, k=.05): J, W = R.weights(np.atleast_2d(c).astype(F), namen, k); return np.repeat(J, n, 0), np.repeat(W, n, 0)      # je Platte (Mitte c) ein Satz für n Ecken
def glatt_w(namen, k): return lambda P: R.weights(P, namen, k)
def teil(mat, P, N, T, w, uv=None, B=None, A=None, G=None):
    C = np.zeros((len(P), 4), F); C[:, 0] = 1; C[:, 1] = 0 if G is None else G; C[:, 2] = .5 if B is None else B; C[:, 3] = 0 if A is None else A; J, W = w(P) if callable(w) else w; return skraw.Part(mat, P, N, T, uv, C, J, W)
def spiegel(p):
    """linke Seite aus der rechten"""
    q = skraw.Part(p.mat, p.pos*V(-1, 1, 1), p.nrm*V(-1, 1, 1), p.tris[:, ::-1], p.uv.copy(), p.col.copy(), None, p.weights.copy()); m = np.arange(256)
    for n, i in R.i.items():
        if n.endswith('_r'): m[i] = R.i[n[:-2]+'_l']
    q.joints = m[p.joints].astype(np.uint8); return q
def beide(L): L = L if isinstance(L, list) else [L]; return L+[spiegel(p) for p in L]
LICHT = ('o_naht', 'o_naht2', 'o_riss')
SCHMUTZ = .75                                 # Belag in Flecken und Läufen, rechts mehr; Maske und Glefe setzen ihn herab
def trennen(S, P, N, T, mats, w, uv=None, B=None):
    """Netz nach Marken auf Werkstoffe verteilen (um Hundertstelmillimeter versetzt: gemeinsame Ecken dürfte der Packer nie vereinfachen, das Strahlennetz bliebe riesig); Kanten außen heller (B), Mulden bekommen Belag (A)"""
    m = S.marke(P); k = woelbung(P, N, T, 3); M = m[T]; t = np.where(M[:, 1] == M[:, 2], M[:, 1], M[:, 0]); out = []; b = np.clip(.46+.20*nz(P, 11, 3, s=4)+.0011*np.clip(k-70, 0, 400), 0, 1); a = np.clip(-.0042*(k+38), 0, 1); a = np.clip(np.maximum(a, mats.get('s', SCHMUTZ)*(st(.02, .42, nz(P, (13, 7, 13), 5, .6, 41)+.30*st(-.02, .16, P[:, 0]))*(.55+.45*nz(P, 60, 3, s=42)))), 0, 1); J, W = w(P) if callable(w) else w; U = None if uv is None else uv(P); q = S
    while not hasattr(q, 'glimmen') and hasattr(q, 'S'): q = q.S
    gl = q.glimmen(P) if hasattr(q, 'glimmen') else None                          # Leuchten läuft weich aus: Stärke in B, Werkstoff mit glow_mask = -1
    for g in np.unique([mats.get(int(x), mats.get(0, next(iter(mats.values())))) for x in np.unique(t)]):
        q = T[np.isin(t, [x for x in np.unique(t) if mats.get(int(x), mats.get(0, next(iter(mats.values())))) == g])]; i, j = np.unique(q, return_inverse=True); out.append(teil(g, P[i]-N[i]*(2e-5*len(out)), N[i], j.reshape(-1, 3).astype(np.uint32), (J[i], W[i]), None if U is None else U[i], gl[i] if gl is not None and g in LICHT else b[i], a[i]))
    return out
def gussteil(S, kasten, h, ziel, mats, w, uv=None): P, N, T = netz(S, *kasten, h); P, N, T = duenner(S, P, N, T, ziel); return trennen(S, P, N, T, mats, w, uv)
def _lam():
    u = np.array([-1, -.95, -.84, -.45, 0, .45, .84, .95, 1.]); v = np.array([0, .025, .08, .28, .52, .70, .82, .91, .965, .990, 1.]); return np.meshgrid(u, v, indexing='ij')
def lamellen(C, X, Y, B, H, r, seed, rund=.42, t=.0024, w=None, mat='o_lamelle', schnur=True, oben=False):
    """Platten an den Punkten C (Mitte), X Breitenrichtung, Y nach oben, B/H Maße, r Krümmungsradius der Unterlage. Jede Platte ist ein eigenes, leicht anderes Stück und hängt starr an ihren Knochen"""
    g = np.random.RandomState(seed); n = len(C); Z = np.cross(X, Y); U, Vv = _lam(); nu, nv = U.shape; B = np.broadcast_to(B, n)*g.uniform(.95, 1.03, n); H = np.broadcast_to(H, n)*g.uniform(.97, 1.03, n)
    # leicht verkantet, einzelne stehen ab
    a = g.normal(0, .034, n); c, s = np.cos(a)[:, None], np.sin(a)[:, None]; X, Y = X*c+Y*s, Y*c-X*s; k = g.normal(0, .042, n)+(g.rand(n) > .93)*g.uniform(.03, .12, n); c, s = np.cos(k)[:, None], np.sin(k)[:, None]; Y, Z = Y*c+Z*s, Z*c-Y*s; g1 = g.normal(0, .045, n); c, s = np.cos(g1)[:, None], np.sin(g1)[:, None]; X, Z = X*c+Z*s, Z*c-X*s
    # Umriss: unten rund, oben gekappt; v = 0 oben
    d = np.clip((Vv-(1-rund))/rund, 0, 1); br = np.sqrt(np.clip(1-(d*.94)**2.6, 0, 1)); d2 = np.clip((.07-Vv)/.07, 0, 1); br = br*(1-.10*d2*d2); x = U*br; e = np.minimum(1-np.abs(U), np.minimum(Vv, (1-Vv))*1.6); fase = np.clip(e/.085, 0, 1)**.8; P = []; 
    x0 = x.ravel()[None]*B[:, None]/2; y0 = (.5-Vv.ravel()[None])*H[:, None]; z0 = -(x0**2)/(2*np.broadcast_to(r, n)[:, None])+(t*(.15+.85*fase)).ravel()[None]+.0011*np.exp(-(U.ravel()/.13)**2)[None]*(fase.ravel()[None])-.0012*((Vv.ravel()-.5)**2*4)[None]*g.uniform(-.6, 1.4, n)[:, None]
    P = C[:, None]+X[:, None]*x0[..., None]+Y[:, None]*y0[..., None]+Z[:, None]*z0[..., None]; Q = P-Z[:, None]*(z0+(x0**2)/(2*np.broadcast_to(r, n)[:, None])+.0006)[..., None]
    i = np.arange((nu-1)*nv).reshape(nu-1, nv)[:, :-1].ravel(); T0 = np.r_[np.stack([i, i+nv, i+nv+1], 1), np.stack([i, i+nv+1, i+1], 1)]; m = nu*nv
    # Rand und Rückseite teilen sich die Ecken mit der Vorderseite: sonst lässt sich die Platte für Ferne und Strahlen nicht vereinfachen
    rand = np.r_[np.arange(nu)*nv, (nu-1)*nv+np.arange(1, nv), np.arange(nu-2, -1, -1)*nv+nv-1, np.arange(nv-2, 0, -1)]; l = len(rand); r2 = np.roll(rand, -1); un = np.arange(l)+m; u2 = np.roll(un, -1); T1 = np.r_[np.stack([rand, un, u2], 1), np.stack([rand, u2, r2], 1)]
    li = np.r_[m, m+l-np.arange(1, nv-1), m+l-(nv-2)-1]; re_ = m+nu-1+np.arange(nv); T2 = np.r_[np.stack([li[:-1], li[1:], re_[1:]], 1), np.stack([li[:-1], re_[1:], re_[:-1]], 1)]; pos = np.concatenate([P, Q[:, rand]], 1); k_ = pos.shape[1]
    p0 = pos[0]; kreuz = lambda T: np.cross(p0[T[:, 1]]-p0[T[:, 0]], p0[T[:, 2]]-p0[T[:, 0]]); T0 = T0 if (kreuz(T0)@Z[0]).mean() > 0 else T0[:, ::-1]; T1 = T1 if (kreuz(T1)*(p0[T1].mean(1)-P[0].mean(0))).sum() > 0 else T1[:, ::-1]; T2 = T2 if (kreuz(T2)@Z[0]).mean() < 0 else T2[:, ::-1]; T = np.r_[T0, T1, T2]
    TT = (T[None]+np.arange(n)[:, None, None]*k_).reshape(-1, 3).astype(np.uint32); PP = pos.reshape(-1, 3).astype(F); NN = normalen(PP, TT); z = g.randint(0, 16, n); sp = np.where(g.rand(n) > .5, 1, -1)[:, None]; uv0 = np.stack([(x.ravel()[None]*sp*.46+.5+(z % 4)[:, None])/4, (Vv.ravel()[None]*.92+.04+(z//4)[:, None])/4], -1); uv = np.concatenate([uv0, uv0[:, rand]], 1).reshape(-1, 2)
    J, W = w(C); JJ, WW = np.repeat(J, k_, 0), np.repeat(W, k_, 0); kante = np.concatenate([np.clip(1-fase.ravel()*1.05, 0, 1), np.ones(l)*.6]); out = [teil(mat, PP, NN, TT, (JJ, WW), uv, (np.repeat(g.uniform(.25, .62, n), k_)+.30*np.tile(kante, n)).clip(0, 1), np.clip(.85*st(-.02, .45, nz(PP, 21, 4, .6, 9)+np.repeat(g.uniform(-.25, .35, n), k_))+.55*st(.80, 1.0, np.tile(np.concatenate([Vv.ravel(), Vv.ravel()[rand]]), n)), 0, .95))]
    if schnur:
        # je Platte zwei Paar Schnurstege, die in den Löchern verschwinden, dazu die Querschnur
        wege = []; ww = []
        for sx in (-.52, .52):
            for y1, y2 in ((.10, .24), (.62, .80))[0 if oben else 1:]: 
                t_ = np.linspace(0, 1, 5); y = (.5-(y1+(y2-y1)*t_))[None]*H[:, None]; xx = (sx*B/2)[:, None]+g.normal(0, .0003, (n, 1)); zz = t+.0004-xx**2/(2*np.broadcast_to(r, n)[:, None])+np.sin(t_*np.pi)[None]**.5*.0017-.0012*(t_*0+1)*(np.abs(t_-.5) > .49); wege.append(C[:, None]+X[:, None]*xx[..., None]+Y[:, None]*y[..., None]+Z[:, None]*zz[..., None]); ww.append((J, W))
        weg = np.concatenate(wege); out.append(schnuere(weg, .00135, (np.concatenate([a[0] for a in ww]), np.concatenate([a[1] for a in ww])), up=np.tile(Z, (len(wege), 1)), flach=.72, seiten=5, seed=seed))
    return out
def schnuere(weg, r, w, up=None, seiten=6, flach=1., mat='o_schnur', seed=0, spitz=False, uvs=.02, belag=None):
    """Viele gleich lange Schläuche auf einmal: weg (n, k, 3), w = Gewichte je Schlauch (n,4) oder je Punkt (n·k,4)"""
    n, k = weg.shape[:2]; t = np.gradient(weg, axis=1); t /= np.linalg.norm(t, axis=2)[..., None].clip(1e-9); u = np.broadcast_to(np.asarray((0, 0, 1.) if up is None else up, float)[:, None] if np.ndim(up) == 2 else np.asarray((0, 0, 1.) if up is None else up, float), weg.shape); s = np.cross(t, u); s /= np.linalg.norm(s, axis=2)[..., None].clip(1e-6); b = np.cross(s, t); a = np.arange(seiten+1)/seiten*2*np.pi; rr = np.broadcast_to(np.asarray(r, float), (n, k)) if np.ndim(r) != 1 or len(np.atleast_1d(r)) != k else np.broadcast_to(r, (n, k))
    if seiten == 2:
        P = np.stack([weg-s*rr[..., None], weg+s*rr[..., None]], 2).reshape(-1, 3); N = np.repeat(b, 2, 1).reshape(-1, 3); N *= np.sign((N*np.repeat(u.reshape(-1, 3), 2, 0)).sum(1)+1e-9)[:, None]; i = np.arange(k-1)*2; T = np.r_[np.stack([i, i+1, i+3], 1), np.stack([i, i+3, i+2], 1)]; uv = np.stack([np.tile([.2, .8], n*k), np.repeat(np.tile(np.linspace(0, 1, k), n)+np.repeat(np.random.RandomState(seed).rand(n), k), 2)*.3], 1); J, W = w; f = k*2 if len(J) == n else 2; return teil(mat, P.astype(F), N.astype(F), (T[None]+np.arange(n)[:, None, None]*k*2).reshape(-1, 3).astype(np.uint32), (np.repeat(J, f, 0), np.repeat(W, f, 0)), uv.astype(F), np.repeat(np.random.RandomState(seed+1).uniform(.2, .7, n), k*2), None if belag is None else np.repeat(np.broadcast_to(belag, (n, k)).ravel(), 2))
    q = s[:, :, None]*np.cos(a)[:, None]+b[:, :, None]*np.sin(a)[:, None]*flach; P = (weg[:, :, None]+q*rr[:, :, None, None]).reshape(-1, 3); N = s[:, :, None]*np.cos(a)[:, None]*flach+b[:, :, None]*np.sin(a)[:, None]; N = (N/np.linalg.norm(N, axis=-1)[..., None].clip(1e-9)).reshape(-1, 3); m = seiten+1; i = (np.arange(k-1)[:, None]*m+np.arange(seiten)[None]).ravel(); T = np.r_[np.stack([i, i+m+1, i+m], 1), np.stack([i, i+1, i+m+1], 1)]
    if (np.cross(P[T[:, 1]]-P[T[:, 0]], P[T[:, 2]]-P[T[:, 0]])*N[T[:, 0]]).sum() < 0: T = T[:, ::-1]
    TT = (T[None]+np.arange(n)[:, None, None]*k*m).reshape(-1, 3).astype(np.uint32); L = np.concatenate([np.zeros((n, 1)), np.cumsum(np.linalg.norm(np.diff(weg, axis=1), axis=2), 1)], 1)+np.random.RandomState(seed).rand(n)[:, None]; uv = np.stack([np.broadcast_to(np.arange(m)/seiten, (n, k, m)), np.broadcast_to((L/uvs*.16)[..., None], (n, k, m))], -1).reshape(-1, 2); J, W = w; f = k*m if len(J) == n else m; return teil(mat, P.astype(F), N.astype(F), TT, (np.repeat(J, f, 0), np.repeat(W, f, 0)), uv.astype(F), np.repeat(np.random.RandomState(seed+1).uniform(.2, .7, n), k*m), None if belag is None else np.repeat(np.broadcast_to(belag, (n, k)).ravel(), m))
def seil(P, r, w, litzen=3, gang=5.2, mat='o_schnur', n=None, seed=0):
    """Geschlagenes Seil aus Litzen entlang der Punkte"""
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]; n = n or max(int(L[-1]/(r*.55)), 8); s = np.linspace(0, L[-1], n); q = np.stack([np.interp(s, L, np.asarray(P)[:, k]) for k in range(3)], 1); t = np.gradient(q, axis=0); t /= np.linalg.norm(t, axis=1)[:, None]; u = np.cross(t, V(.31, .9, .29)); u /= np.linalg.norm(u, axis=1)[:, None]; v = np.cross(t, u); weg = np.stack([q+(u*np.cos(s/r/gang*2*np.pi+k*2*np.pi/litzen)[:, None]+v*np.sin(s/r/gang*2*np.pi+k*2*np.pi/litzen)[:, None])*r*.52 for k in range(litzen)]); J, W = w(q.astype(F)); return schnuere(weg, r*.54, (np.tile(J, (litzen, 1)), np.tile(W, (litzen, 1))), up=(.2, .1, .97), seiten=8, mat=mat, seed=seed, uvs=r*4)
def band(P, N, breite, dicke, w, mat, zu=False, uvs=.24, B=None, kanten=.3):
    """Riemen: P Mittellinie, N Außenrichtung; Querschnitt mit gerundeten Kanten"""
    P = np.asarray(P, float); N = np.asarray(N, float); t = np.gradient(P, axis=0) if not zu else (np.roll(P, -1, 0)-np.roll(P, 1, 0)); t /= np.linalg.norm(t, axis=1)[:, None]; N = N-t*(N*t).sum(1)[:, None]; N /= np.linalg.norm(N, axis=1)[:, None]; s = np.cross(N, t); br = np.broadcast_to(breite, len(P)); prof = np.array([(-1, 0), (-1, .55), (-.96, .88), (-.88, 1.), (-.5, 1.03), (0, 1.05), (.5, 1.03), (.88, 1.), (.96, .88), (1, .55), (1, 0), (0, -.02)]); m = len(prof); n = len(P)
    Q = (P[:, None]+s[:, None]*prof[None, :, :1]*br[:, None, None]/2+N[:, None]*prof[None, :, 1:]*dicke).reshape(-1, 3).astype(F); i = np.arange(n if zu else n-1)[:, None]; j = np.arange(m)[None]; a = (i*m+j).ravel(); b = (((i+1) % n)*m+j).ravel(); c = (((i+1) % n)*m+(j+1) % m).ravel(); d = (i*m+(j+1) % m).ravel(); T = np.r_[np.stack([a, b, c], 1), np.stack([a, c, d], 1)].astype(np.uint32)
    if (np.cross(Q[T[:, 1]]-Q[T[:, 0]], Q[T[:, 2]]-Q[T[:, 0]])*(Q[T[:, 0]]-np.repeat(P+N*dicke*.5, m, 0)[T[:, 0]])).sum() < 0: T = T[:, ::-1]
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]; uv = np.stack([np.repeat(L, m)/uvs, np.tile(prof[:, 0]*.5+.5, n)*.5], 1); return teil(mat, Q, normalen(Q, T), T, w, uv, np.clip(.42+.25*nz(Q, 14, 3, s=6)+kanten*np.tile((np.abs(prof[:, 0]) > .9)*1., n), 0, 1))
def ring_auf(f, y, off, n=720):
    """Umfang einer Fläche f(th, y, off) nach Bogenlänge: Funktion Länge → Winkel, Gesamtlänge"""
    th = np.linspace(0, 2*np.pi, n+1); P = f(th, y, off); L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]; return (lambda s: np.interp(np.asarray(s) % L[-1], L, th)), L[-1]
def reihe(f, y, off, s, B, H, seed, w, neig=.10, **k):
    """Lamellen an den Bogenlängen s einer Fläche; neig kippt den unteren Rand über die nächste Reihe"""
    th = ring_auf(f, y, off)[0](s); e = .01; P = f(th, np.full(len(th), y), off+.0016*(np.arange(len(th)) % 2)); X_ = f(th+e, np.full(len(th), y), off)-f(th-e, np.full(len(th), y), off); X_ /= np.linalg.norm(X_, axis=1)[:, None]; Y = f(th, np.full(len(th), y+.01), off)-f(th, np.full(len(th), y-.01), off); Y /= np.linalg.norm(Y, axis=1)[:, None]; Z = np.cross(X_, Y); aus = P*V(1, 0, 1); m = (Z*aus).sum(1) < 0; X_[m] *= -1; Z[m] *= -1; c_, s_ = np.cos(neig), np.sin(neig); Y = Y*c_-Z*s_; return lamellen(P.astype(F), X_, Y, B, H, .16, seed, w=w, **k)
def quaste(p, L, n, r, w, seed, mat='o_quaste'):
    """Troddel: gewickelter Kopf und hängende Fäden"""
    g = np.random.RandomState(seed); a = g.uniform(0, 2*np.pi, n); q = np.sqrt(g.rand(n))*r*.7; t = np.linspace(0, 1, 6); D = np.stack([np.cos(a), 0*a, np.sin(a)], 1); weg = p+D[:, None]*(q[:, None]*(.7+.75*t[None]**1.2)+g.normal(0, .0012, (n, 1))*t)[..., None]+V(0, -1, 0)*(t[None]*L*g.uniform(.8, 1.08, (n, 1)))[..., None]; J, W = w(p[None].astype(F)); K = Form(False); K.ell(p, (r*.95, r*1.05, r*.95)); K.ring(p-V(0, r*.95, 0), (0, 1, 0), r*.72, r*.22, r*.1); return [schnuere(weg, np.linspace(.0009, .0005, 6), (np.repeat(J, n, 0), np.repeat(W, n, 0)), seiten=3, mat=mat, seed=seed)]+gussteil(K, (p-r*2.4, p+r*2.4), .0009, 1600, {0: 'o_bronze'}, lambda P: (np.repeat(J, len(P), 0), np.repeat(W, len(P), 0)))
def rand_glatt(P, T, X=(), fest=None, n=5):
    """Offene Kanten entlang des Randes glätten, damit Risse nicht den Gitterstufen folgen. X: weitere Werte je Ecke"""
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1); _, i, c = np.unique(e[:, 0].astype(np.int64)*len(P)+e[:, 1], return_index=True, return_counts=True); e = e[i[c == 1]]
    if fest is not None: e = e[~(fest[e[:, 0]] & fest[e[:, 1]])]
    g = np.bincount(e.ravel(), minlength=len(P)); r = g > 0; r = r if fest is None else r & ~fest; A = np.c_[P, np.stack(X, 1)].astype(float) if len(X) else P.astype(float)
    for _ in range(n): s = np.zeros_like(A); np.add.at(s, e[:, 0], A[e[:, 1]]); np.add.at(s, e[:, 1], A[e[:, 0]]); A[r] = A[r]*.45+.55*s[r]/g[r][:, None]
    A = A.astype(F); return (A[:, :3],)+tuple(A[:, 3+k] for k in range(len(X)))
FEIN = .90; FRANS = .68                      # Sparregler: Maschenweite der Stoffe, Dichte der Fransen
def stoffnetz(q, fein, zu, uvm, mat, w, dicke=0., hem=None, A=None, maske=None):
    """Simuliertes Gitter fein unterteilen (glatte Kurven), Ausschnitte entfernen, feine Knitter zugeben"""
    from scipy.ndimage import map_coordinates; n, m = q.shape[:2]; fein = fein*FEIN; nu, nv = int(n*fein), int(m*fein); u = np.linspace(0, n if zu else n-1, nu+1 if zu else nu); v = np.linspace(0, m-1, nv); U, Vv = np.meshgrid(u, v, indexing='ij'); Q = np.pad(q, ((6, 6), (0, 0), (0, 0)), 'wrap') if zu else q; P = np.stack([map_coordinates(Q[..., k], [U+(6 if zu else 0), Vv], order=3, mode='nearest') for k in range(3)], -1)
    nu = P.shape[0]; P = P.reshape(-1, 3).astype(F); i = np.arange((nu-1)*nv).reshape(nu-1, nv)[:, :-1].ravel(); T = np.r_[np.stack([i, i+nv, i+nv+1], 1), np.stack([i, i+nv+1, i+1], 1)]; uu = (U/(n if zu else n-1)).ravel().astype(F); vv = (Vv/(m-1)).ravel().astype(F); N = normalen(P, T)
    if zu: a, b = np.arange(nv), np.arange(nv)+(nu-1)*nv; N[a] = N[b] = (N[a]+N[b])/2
    if maske is not None: k = maske(uu, vv, P); T = T[k[T].min(1) > 0]
    P = P+N*(.0007*nz(np.stack([uu*uvm[0], vv*uvm[1], 0*uu], 1), 55, 3, s=2)+.0010*nz(np.stack([uu*uvm[0], vv*uvm[1], 0*uu], 1), 17, 2, s=5))[:, None]; i, j = np.unique(T, return_inverse=True); T = j.reshape(-1, 3).astype(np.uint32); P, uu, vv = P[i], uu[i], vv[i]; P, uu, vv = rand_glatt(P, T, (uu, vv), (uu < 1e-5) | (uu > 1-1e-5) if zu else None); N = normalen(P, T); N = N/np.linalg.norm(N, axis=1)[:, None].clip(1e-9); return P, N, T, uu, vv
def aussen(P, N, T, mitte):
    """Wicklung so drehen, dass die Normalen von der Körpermitte weg zeigen"""
    return (P, N, T) if (N*(P-mitte)).sum() > 0 else (P, -N, T[:, ::-1])
def fransen(P, T, u, v, w, mat, seed, L, wo, dicht=700):
    """Ausgefranste Fäden an der offenen Kante"""
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1); k, i, c_ = np.unique(e[:, 0].astype(np.int64)*len(P)+e[:, 1], return_index=True, return_counts=True); e = e[i[c_ == 1]]; e = e[wo(v[e].min(1))]; g = np.random.RandomState(seed); l = ln(P[e[:, 0]]-P[e[:, 1]]); n = int(l.sum()*dicht*FRANS); i = g.choice(len(e), n, p=(l/l.sum()).astype(np.float64)/(l/l.sum()).astype(np.float64).sum()); a = g.rand(n)[:, None]; p = P[e[i, 0]]*(1-a)+P[e[i, 1]]*a; t = np.linspace(0, 1, 4); d = g.normal(0, .55, (n, 3))+V(0, -1, 0); d /= np.linalg.norm(d, axis=1)[:, None]; b = g.normal(0, .75, (n, 3)); ll = L*g.uniform(.15, 1, n)**1.6; weg = p[:, None]-d[:, None]*.002+(d[:, None]*t[None, :, None]+b[:, None]*(t[None, :, None]**2))*ll[:, None, None]; J, W = w(p.astype(F)); return [schnuere(weg, np.linspace(.00055, .00022, 4), (J, W), up=(.3, .1, .95), seiten=2, mat=mat, seed=seed)]
def haare(p, d, n_, L, W, seed, k=5, fall=.5, kraus=.16, bueschel=None, spitze=.12):
    """Strähnen: jede folgt zur Spitze hin der Mitte ihres Büschels, dünn auslaufend. Liefert Punkte (n, k+1, 3) und Dicken"""
    g = np.random.RandomState(seed); n = len(p); t = np.linspace(0, 1, k+1); L = L*g.uniform(.55, 1.2, n); d = d/ln(d)[:, None]; s = np.cross(d, n_); s /= ln(s)[:, None].clip(1e-6); sd = g.normal(0, kraus, n); weg = p[:, None]+d[:, None]*(L[:, None]*t)[..., None]+s[:, None]*(L[:, None]*sd[:, None]*t**1.7)[..., None]+V(0, -1, 0)*(L[:, None]*t**2*fall*g.uniform(.5, 1.4, (n, 1)))[..., None]-n_[:, None]*.0012*(t < .01)[None, :, None]
    if bueschel:
        from scipy.spatial import cKDTree; m = max(n//bueschel, 1); z = g.choice(n, m, replace=False); i = z[cKDTree(p[z]).query(p)[1]]; f = (t**1.3)[None, :, None]*g.uniform(.35, .82, (n, 1, 1)); weg = weg*(1-f)+weg[i]*f
    weg = weg+g.normal(0, .0022, (n, 1, 3))*t[None, :, None]; return weg, W*g.uniform(.6, 1.3, n)[:, None]*(1-t**2.2*(1-spitze))[None]
def zonen(P, N, T, n, seed, keep=None):
    """Zufallspunkte auf einem Netz, nach Fläche und keep(Punkte) verteilt"""
    r = np.random.RandomState(seed); a, b, c = P[T[:, 0]], P[T[:, 1]], P[T[:, 2]]; w = ln(np.cross(b-a, c-a)).astype(np.float64)*(1. if keep is None else np.maximum(keep((a+b+c)/3), 0)); i = r.choice(len(T), n, p=w/w.sum()); u, v = r.rand(2, n); m = u+v > 1; u[m], v[m] = 1-u[m], 1-v[m]; q = lambda A: A[T[i, 0]]*(1-u-v)[:, None]+A[T[i, 1]]*u[:, None]+A[T[i, 2]]*v[:, None]; k = q(N); return q(P).astype(F), (k/ln(k)[:, None].clip(1e-9)).astype(F)
