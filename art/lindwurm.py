"""Der Lindwurm: geflügelter Drache, 26 m Spannweite, rund 17 m lang. Leib, Kopf und Glieder aus Abstandsfunktionen, Schuppen als Verschiebung,
Flughaut als Tuch zwischen den Fingern. Texturen: art/lindwurm_haut.py
LAUT=1 python art/lindwurm.py      schreibt cache/art/models/lindwurm.skraw. FEIN=2 rechnet grob zum Ausprobieren."""
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import leise
import numpy as np, sdf as S
from scipy.interpolate import PchipInterpolator, CubicSpline
from scipy.spatial import cKDTree
from skraw import Part, write
W = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); ART = os.path.join(W, 'cache', 'art'); F = np.float32; V = S.V; PI = np.pi
FEIN = float(os.environ.get('FEIN', 1))
ss = S.st
def gl(x, m, s): return np.exp(-((x-m)/s)**2)
def einheit(v): return v/np.linalg.norm(v, axis=-1, keepdims=True).clip(1e-9)

# ---------------------------------------------------------------- Skelett (rechte Seite x > 0, links gespiegelt)
NS, LS = 26, 15.6; GL = LS/(NS-1)
SCH, ELL, HAND = V(.62, .52, 4.45), V(3.35, .78, 5.75), V(6.75, .98, 3.45)
FING = [[V(6.75, .98, 3.45), V(9.5, 1.12, 3.35), V(11.7, .98, 4.15), V(13.3, .70, 5.75)], [V(6.75, .95, 3.5), V(8.75, 1.05, 5.0), V(10.4, .88, 7.0), V(11.5, .55, 9.35)],
        [V(6.7, .93, 3.55), V(7.55, 1.0, 5.6), V(8.2, .82, 8.0), V(8.5, .45, 10.5)], [V(6.62, .92, 3.6), V(6.2, .95, 5.7), V(5.75, .78, 8.0), V(5.2, .42, 10.3)]]
HUE, KNI, FER, BAL = V(.50, -.18, 7.55), V(1.02, -1.25, 6.65), V(.98, -1.95, 7.95), V(.98, -2.55, 7.45)
ZEHEN = ((-.30, -.62, 1), (0, -.78, 1), (.30, -.62, 1), (.04, .50, .8))
BON = []; IDX = {}
def bone(n, p, pos): IDX[n] = len(BON); BON.append((n, -1 if p is None else IDX[p], np.asarray(pos, float)))
for i in range(NS): bone(f'spine_{i:02}', None if i == 0 else f'spine_{i-1:02}', (0, 0, i*GL))
bone('head', 'spine_00', (0, .04, -.10)); bone('jaw', 'head', (0, -.16, -.24))
for s, x in (('l', -1), ('r', 1)):
    m = V(x, 1, 1); bone(f'fl_{s}_0', 'spine_07', SCH*m); bone(f'fl_{s}_1', f'fl_{s}_0', ELL*m); bone(f'fl_{s}_2', f'fl_{s}_1', HAND*m); bone(f'daumen_{s}', f'fl_{s}_2', (HAND+V(-.05, .1, -.1))*m)
    for k in range(4):
        for j in range(3): bone(f'f{k}_{s}_{j}', f'fl_{s}_2' if j == 0 else f'f{k}_{s}_{j-1}', FING[k][j]*m)
    for k in range(3):
        for j, t in enumerate((.35, 1.25)):
            a, b = FING[k], FING[k+1]; i = int(t); q = t-i; p = ((a[i]*(1-q)+a[i+1]*q)+(b[i]*(1-q)+b[i+1]*q))/2; bone(f'tuch{k}_{s}_{j}', f'fl_{s}_2' if j == 0 else f'tuch{k}_{s}_0', p*m)
    bone(f'tuch3_{s}_0', f'fl_{s}_1', V(3.9, .75, 6.2)*m); bone(f'tuch3_{s}_1', f'tuch3_{s}_0', V(3.4, .62, 8.0)*m); bone(f'vorn_{s}', f'fl_{s}_0', V(3.2, .85, 4.4)*m)
    bone(f'bein_{s}_0', 'spine_12', HUE*m); bone(f'bein_{s}_1', f'bein_{s}_0', KNI*m); bone(f'bein_{s}_2', f'bein_{s}_1', FER*m); bone(f'zeh_{s}_0', f'bein_{s}_2', BAL*m); bone(f'zeh_{s}_1', f'bein_{s}_2', (BAL+V(0, .05, .22))*m)
POS = np.array([b[2] for b in BON])

# ---------------------------------------------------------------- Leib
ZS = [-.6, 0, 1.2, 2.5, 3.5, 4.4, 5.3, 6.3, 7.2, 8.0, 9.0, 10.5, 12.5, 14.3, 15.5, 16.2]
BR, OB, UN = (PchipInterpolator(ZS, a) for a in ([.36, .38, .37, .46, .70, .98, 1.06, .92, .80, .70, .53, .39, .245, .13, .05, .01], [.36, .40, .42, .52, .70, .86, .92, .82, .76, .68, .54, .40, .25, .135, .05, .01], [.34, .36, .44, .62, .92, 1.22, 1.32, 1.08, .82, .66, .50, .37, .235, .125, .05, .01]))
def radius(z, phi):
    w, o, u = BR(z), OB(z), UN(z); s, c = np.sin(phi), np.cos(phi); k = np.where(c > 0, o, u); n = 2.2; r = (np.abs(s/w)**n+np.abs(c/k)**n)**(-1/n); a = np.abs(phi)
    # Flugmuskel mit Kiel, Schulterblatt, Flanke eingezogen, Keule, Rückgrat, Rippenbogen, Halssehnen
    r = r*(1+.12*gl(z, 5.0, 1.0)*gl(a, 2.35, .45)-.07*gl(z, 5.0, 1.2)*gl(a, PI, .16)+.13*gl(z, 4.7, .75)*gl(a, .75, .35)-.09*gl(z, 6.7, .45)*gl(a, 1.9, .5)+.14*gl(z, 7.7, .55)*gl(a, 1.5, .5)+.07*gl(a, 0, .15)-.05*gl(a, .42, .18))
    return r*(1+.022*np.sin((z+.5*a)*2*PI/.44)*ss(4.9, 5.4, z)*ss(6.8, 6.3, z)*gl(a, 1.6, .5)+.05*gl(np.abs(a-1.9), 0, .16)*ss(3.6, 2.6, z)*ss(.2, 1., z)-.04*gl(np.abs(a-1.45), 0, .14)*ss(3.6, 2.6, z))
def d_leib(p):
    r = np.sqrt(p[:, 0]**2+p[:, 1]**2); phi = np.arctan2(p[:, 0], p[:, 1]); z = np.clip(p[:, 2], -.55, 15.9); d = (r-radius(z, phi))*.82; return np.maximum(d, np.maximum(-.5-p[:, 2], p[:, 2]-15.8)).astype(F)
def d_arm(q):
    a = S.limb(q, SCH+V(-.35, -.1, 0), ELL, [(0, .50), (.18, .46), (.42, .36), (.75, .235), (1, .22)], ((0, 1, 0), .82)); b = S.limb(q, ELL, HAND, [(0, .215), (.16, .245), (.45, .19), (.8, .135), (1, .155)], ((0, 1, 0), .85))
    d = S.smin(a, b, .16); d = S.smin(d, S.ball(q, ELL+V(0, -.02, .10), .15), .10); return S.smin(d, S.ell(q, HAND, (.17, .13, .22)), .08)
def d_bein(q):
    a = S.limb(q, HUE, KNI, [(0, .62), (.3, .56), (.65, .36), (1, .23)], ((1, 0, 0), .72)); b = S.limb(q, KNI, FER, [(0, .23), (.25, .27), (.6, .17), (1, .125)]); c = S.limb(q, FER, BAL, [(0, .14), (.5, .12), (1, .15)]); d = S.smin(S.smin(a, b, .14), c, .08)
    for zx, zz, l in ZEHEN: e = BAL+V(zx, -.16, zz)*V(l, 1, l); m = (BAL+e)/2+V(0, .09, 0); d = S.smin(d, S.poly(q, [BAL, m, e], [.13, .105, .085]), .06)
    return d
def koerper(p):
    q = p*V(1, 1, 1); q[:, 0] = np.abs(q[:, 0]); d = d_leib(p); d = S.smin(d, d_bein(q), .22); d = S.smin(d, d_arm(q), .26)
    # Falten an der Kehle
    fa = S.noise(p*V(.6, .6, 2.6), 1.6, 3, .55, 3); return d+.022*fa*ss(4.2, 3.0, p[:, 2])*ss(.2, -.3, p[:, 1])-.02*S.noise(p, 1.5, 3, .5, 9)

# ---------------------------------------------------------------- Kopf
AUGE = V(.335, .235, -.80)
def lippe(z): return .035*np.sin((z+.55)*4.2)*ss(-.5, -.7, z)-.05*ss(-1.72, -1.95, z)
def oberkopf(p):
    q = p.copy(); q[:, 0] = np.abs(q[:, 0]); x, y, z = q[:, 0], q[:, 1], q[:, 2]
    d = S.ell(q, (0, .10, -.38), (.42, .36, .60)); d = S.smin(d, S.limb(q, (0, .09, -.55), (0, -.01, -1.98), [(0, .36), (.35, .30), (.7, .235), (1, .20)], ((0, 1, 0), .82)), .14)
    d = S.smin(d, S.limb(q, (0, .32, -.5), (0, .13, -1.85), [(0, .12), (.5, .095), (1, .07)]), .12); d = S.smin(d, S.poly(q, [(.12, .27, -1.35), (.27, .39, -1.0), (.40, .43, -.62), (.47, .43, -.22)], [.06, .10, .125, .10]), .07)
    d = S.smin(d, S.poly(q, [(.19, .02, -1.45), (.33, .03, -1.0), (.44, .03, -.55), (.46, -.02, -.12)], [.08, .10, .14, .16]), .10); d = S.smin(d, S.ell(q, (.33, .02, -.05), (.20, .32, .34)), .16); d = S.smin(d, S.ell(q, (.125, .11, -1.80), (.095, .115, .20)), .07)
    # Augenhöhle, Nüstern, Furche zwischen Schnauze und Jochbein, Runzeln auf der Schnauze, Lippe, Gaumen
    d = S.smax(d, -S.ell(q, AUGE+V(.10, -.005, -.02), (.17, .125, .20)), .05); d = S.smax(d, -S.poly(q, [(.115, .20, -2.0), (.165, .155, -1.93), (.185, .09, -1.80)], [.034, .046, .022]), .02); d = d+.030*gl(y, .17-.05*(z+1), .045)*ss(-.98, -1.12, z)*ss(-1.75, -1.55, z)*ss(.10, .2, x)
    d = d-.016*np.maximum(np.sin(z*2*PI/.135), 0)*ss(.02, .12, y)*ss(-1.0, -1.15, z)*ss(-1.75, -1.6, z)*ss(.26, .12, x)
    d = S.smax(d, (-.115+lippe(z)-y)*.9*np.where(z < -.30, 1, 0)+np.where(z < -.30, 0, -9), .035); return S.smax(d, -S.ell(q, (0, -.13, -1.12), (.215, .115, .78)), .03)
def unterkiefer(p):
    q = p.copy(); q[:, 0] = np.abs(q[:, 0]); y, z = q[:, 1], q[:, 2]; d = S.poly(q, [(.37, -.20, -.16), (.355, -.25, -.55), (.26, -.265, -1.15), (.13, -.25, -1.80)], [.165, .135, .105, .095]); d = S.smin(d, S.ell(q, (0, -.265, -1.80), (.15, .095, .13)), .08); d = S.smin(d, S.ell(q, (0, -.33, -1.0), (.30, .085, .92)), .07)
    d = S.smin(d, S.ell(q, (0, -.36, -1.78), (.05, .10, .07)), .05); d = S.smax(d, (y+.135-lippe(z))*.9*np.where(z < -.34, 1, 0)+np.where(z < -.34, 0, -9), .03); return S.smax(d, -S.ell(q, (0, -.13, -1.12), (.20, .13, .80)), .03)

# ---------------------------------------------------------------- Schuppen als Verschiebung entlang der Normalen
def schuppen(p, groesse, seed, schief=.55):
    """groesse(p) = Schuppenbreite. Gibt Höhe 0..1, Fuge 0..1, Zufall. Die Mitten werden aus den Ecken gezogen und ausgedünnt"""
    r = np.random.default_rng(seed); g = groesse(p); st = V(1, 1, .74); q = p*st; wahl = r.permutation(len(p)); kl = np.round(np.log2(g)*3); mitte = []; gm = []
    for klasse in np.unique(kl):
        k = wahl[kl[wahl] == klasse]; s = 2**(klasse/3)*.80; zelle = np.floor(q[k]/s*1.45).astype(np.int64); _, e = np.unique(zelle@np.array([1, 7919, 104729]), return_index=True); c = q[k[e]]; weg = np.zeros(len(c), bool)
        for a, b in cKDTree(c).query_pairs(s*.62): weg[b] |= not weg[a]
        mitte.append(c[~weg]); gm.append(np.full((~weg).sum(), s))
    mitte, gm = np.concatenate(mitte), np.concatenate(gm); d, i = cKDTree(mitte).query(q, 2, workers=6); s = gm[i[:, 0]]; rand = (d[:, 1]-d[:, 0])/s; lage = ((q-mitte[i[:, 0]])[:, 2])/s; z = r.random(len(mitte))[i[:, 0]]
    h = np.sqrt(np.clip(1-(1-np.clip(rand/.55, 0, 1))**2, 0, 1))*(.62+schief*np.clip(lage+.45, 0, 1)); return h.astype(F), ss(.22, .03, rand).astype(F), z.astype(F)

def narben(p, n):
    """Alte Hiebe und Risse: Rillen mit wulstigem Rand. Gibt Tiefe, Maske"""
    r = np.random.default_rng(12); t = np.zeros(len(p), F); m = np.zeros(len(p), F)
    L = [(V(.75, .35, 5.2), V(.2, -.75, 1), 1.9, .05), (V(.85, .25, 5.45), V(.2, -.8, 1), 1.6, .045), (V(.9, .1, 5.7), V(.2, -.8, 1), 1.4, .04), (V(-.6, -.4, 3.4), V(-.1, .7, .6), 1.2, .045), (V(-.35, .42, -.75), V(.3, .3, 1), .8, .022), (V(-.7, .4, 7.4), V(0, -.5, 1), 1.4, .05)]
    for _ in range(34): z = r.uniform(.3, 12); f = r.uniform(-2, 2); L.append((V(np.sin(f), np.cos(f), 0)*radius(np.array([z]), np.array([f]))[0]+V(0, 0, z), V(*r.normal(size=3)), r.uniform(.25, .9), r.uniform(.018, .04)))
    for c, d, l, b in L:
        i = np.where(((p-c)**2).sum(1) < l*l*.4)[0]
        if not len(i): continue
        d = d/np.linalg.norm(d); q = p[i]-c; u = q@d; v = np.linalg.norm(q-u[:, None]*d-(q*n[i]).sum(1)[:, None]*n[i], axis=1)+.03*S.noise(p[i], 5, 2); k = ss(l/2, l/2-.25*l, np.abs(u)); w = b*(.4+.6*k)
        t[i] += k*(-np.exp(-(v/w)**2)*w*.9+np.exp(-((v-1.7*w)/w)**2)*w*.45); m[i] = np.maximum(m[i], k*ss(3.4*w, 1.2*w, v))
    return t, m

# ---------------------------------------------------------------- Gewichte
def vier(G):
    j = np.argpartition(-G, 4, axis=1)[:, :4]; w = np.take_along_axis(G, j, 1); return j.astype(np.uint8), w/w.sum(1, keepdims=True).clip(1e-6)
def wirbel(G, z, was=1.):
    n = np.arange(len(G)); q = np.clip(z/GL, 0, NS-1.001); i = np.floor(q).astype(int); f = ss(0, 1, q-i); G[n, i] += (1-f)*was; G[n, i+1] += f*was
def fest(n, name): j = np.zeros((n, 4), np.uint8); j[:, 0] = IDX[name]; w = np.zeros((n, 4), F); w[:, 0] = 1; return j, w
def spur(p): G = np.zeros((len(p), len(BON)), F); wirbel(G, np.full(len(p), p[:, 2].min())); return vier(G)
def gewichte(p):
    G = np.zeros((len(p), len(BON)), F); wirbel(G, p[:, 2]); rumpf = d_leib(p)
    for s, x in (('l', -1), ('r', 1)):
        q = p*V(x, 1, 1); seite = ss(-.02, .10, q[:, 0])
        for name, pts, dist, w, sp in (('fl', [SCH, ELL, HAND, HAND+(HAND-ELL)*.2], d_arm, .10, .55), ('bein', [HUE, KNI, FER, BAL], d_bein, .06, .55)):
            seg = [S.seg(q, a, b) for a, b in zip(pts[:-1], pts[1:])]; D = np.stack([a[0] for a in seg], 1); g = np.exp(-(D-D.min(1, keepdims=True))/w); g /= g.sum(1, keepdims=True); L = np.linalg.norm(pts[1]-pts[0]); d = dist(q)-rumpf
            m = np.where(g[:, 0] < .5, seite*ss(.3, -.1, d), seite*ss(.16, -.16, d)*ss(-.05, sp/L*1.2, seg[0][1])); G *= (1-m)[:, None]
            for j in range(3): G[:, IDX[f'{name}_{s}_{j}']] += m*g[:, j]
            if name == 'bein':
                u = ss(.0, .16, ((q-BAL)*V(0, -.35, -1)).sum(1))*ss(-2.2, -2.45, q[:, 1]); v = ss(.02, .16, q[:, 2]-BAL[2]-.03)*ss(-2.35, -2.5, q[:, 1]); b_ = IDX[f'bein_{s}_2']
                for a, b in ((u, 0), (v, 1)): mm = G[:, b_]*a; G[:, b_] -= mm; G[:, IDX[f'zeh_{s}_{b}']] += mm
    return vier(G)

# ---------------------------------------------------------------- Einzelteile
def normalen(p, t):
    f = np.cross(p[t[:, 1]]-p[t[:, 0]], p[t[:, 2]]-p[t[:, 0]]); return einheit(np.stack([np.bincount(t.ravel(), np.repeat(f[:, k], 3), len(p)) for k in range(3)], 1))
def gitter(nu, nv, zu=False):
    i = np.arange(nu*nv).reshape(nu, nv); j = np.roll(i, -1, 1) if zu else i[:, 1:]; i = i if zu else i[:, :-1]; return np.concatenate([np.stack([i[:-1], i[1:], j[1:]], -1).reshape(-1, 3), np.stack([i[:-1], j[1:], j[:-1]], -1).reshape(-1, 3)])
def rohr(pts, rad, nu=16, rille=0., breit=1.):
    """Schlauch durch Punkte mit Radien. Gibt pos, nrm, tris, Lage 0..1, uv"""
    pts = np.asarray(pts, float); n = len(pts); t = einheit(np.gradient(pts, axis=0)); a = np.zeros_like(t); a[0] = einheit(np.cross(t[0], [0, 1, .01]))
    for i in range(1, n): a[i] = einheit(a[i-1]-t[i]*(a[i-1]@t[i]))
    b = np.cross(t, a); u = np.arange(nu)*2*PI/nu; r = np.asarray(rad)[:, None]*(1+rille*np.cos(u*5)[None]); q = (pts[:, None]+(a[:, None]*np.cos(u)[None, :, None]*breit+b[:, None]*np.sin(u)[None, :, None])*r[..., None]).reshape(-1, 3); T = gitter(n, nu, True); N = normalen(q, T)
    if (N*(q-np.repeat(pts, nu, 0))).sum() < 0: T = T[:, ::-1]; N = -N
    return q, N, T, np.repeat(np.linspace(0, 1, n), nu), np.stack([np.tile(u/(2*PI), n), np.repeat(np.linspace(0, 1, n), nu)], 1)
def bogen(a, b, c, n): t = np.linspace(0, 1, n)[:, None]; a, b, c = (np.asarray(x, float) for x in (a, b, c)); return a*(1-t)**2+2*b*t*(1-t)+c*t**2
def kurve(P, n): P = np.asarray(P, float); s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]; t = np.linspace(0, s[-1], n); return CubicSpline(s, P)(t), t/s[-1], s/s[-1]
def dorn(teile, mat, pts, r0, name=None, nu=14, ringe=0., seed=0, breit=1., dunkel=True):
    """Horn, Stachel, Zahn, Kralle. Ohne Knochen hängt er an der Wirbelsäule"""
    n = len(pts); t = np.linspace(0, 1, n); rad = r0*(1-t)**.72*(1+ringe*np.maximum(np.sin(t*46), 0)*(1-t))*(1+.05*np.sin(t*9+seed)); rad[-1] = .002; q, N, T, tt, uv = rohr(pts, rad, nu, .05, breit); j, w = fest(len(q), name) if name else spur(q)
    teile.append(Part(mat, q, N, T, uv=uv, col=np.stack([.45+.55*ss(0, .18, tt), 0*tt, np.full(len(tt), (seed*.377) % 1), ss(.15, .9, tt) if dunkel else 0*tt], 1), joints=j, weights=w))

# ---------------------------------------------------------------- Flughaut
def tuch(teile, P, G, x, nu, nv):
    q = P.reshape(-1, 3); p = q*V(x, 1, 1); T = gitter(nu, nv); N = normalen(p, T)
    if N[:, 1].mean() < 0: T = T[:, ::-1]; N = -N
    j, w = vier(G); teile.append(Part('l_flughaut', p, N, T, uv=np.stack([(q[:, 0]-.3)/13.4, (q[:, 2]-2.9)/8.4], 1), col=np.tile(V(1, 0, .5, 0), (len(p), 1)), joints=j, weights=w))
def huelle(teile):
    fk = [kurve(f, 90) for f in FING]; arm = kurve([SCH+V(.0, -.05, .25), SCH*.45+ELL*.55+V(0, 0, .12), ELL+V(0, 0, .16), (ELL+HAND)/2+V(0, 0, .10), HAND+V(-.05, -.03, .14)], 90)[0]
    def auf(c, v): i = np.clip(v*(len(c)-1), 0, len(c)-1.001); a = i.astype(int); f = (i-a)[..., None]; return c[a]*(1-f)+c[a+1]*f
    def fg(k, v): kn = fk[k][2]; b1, b2 = ss(kn[1]-.10, kn[1]+.10, v), ss(kn[2]-.10, kn[2]+.10, v); return auf(fk[k][0], v), np.stack([1-b1, b1*(1-b2), b2], -1)
    for s, x in (('l', -1), ('r', 1)):
        for k in range(4):
            nu, nv = 56, 96; U, VV = np.meshgrid(np.linspace(0, 1, nu), np.linspace(0, 1, nv), indexing='ij'); G = np.zeros((nu*nv, len(BON)), F); bauch = 4*U*(1-U)
            if k < 3:
                v = VV*(1-.20*bauch**.8*(1+.10*np.sin(U*17+k)))*.985; a, wa = fg(k, v); b, wb = fg(k+1, v); P = a*(1-U[..., None])+b*U[..., None]; w = bauch*ss(.02, .45, VV); t = ss(.25, .75, VV)
                for j in range(3): G[:, IDX[f'f{k}_{s}_{j}']] += ((1-U)*(1-.72*w)*wa[..., j]).ravel(); G[:, IDX[f'f{k+1}_{s}_{j}']] += (U*(1-.72*w)*wb[..., j]).ravel()
                G[:, IDX[f'tuch{k}_{s}_0']] += (.72*w*(1-t)).ravel(); G[:, IDX[f'tuch{k}_{s}_1']] += (.72*w*t).ravel()
            else:
                # Zwischen Finger 4 und Leib: oben der Arm, unten die Hinterkante bis zur Hüfte
                la = 1-U; oben = auf(arm, la); rand, w4 = fg(3, VV*.985); unten = FING[3][3]*la[..., None]+V(.62, -.02, 8.7)*U[..., None]+V(0, .05, -1.5)*(bauch**.8)[..., None]; P = oben*(1-VV[..., None])+unten*VV[..., None]; P = P+(rand-P[:1])*(la**5)[..., None]
                w = np.clip(ss(.05, .45, VV)*bauch*.85*(1-.5*ss(.7, 1, U)), 0, 1); hin = 1-w; f4 = la**1.6*ss(0, .3, VV); koe = np.maximum(ss(.80, 1.0, U), U**2.2*VV); rest = np.clip(1-f4-koe, 0, 1)
                te = {f'fl_{s}_0': ss(.62, .42, la), f'fl_{s}_1': ss(.42, .62, la)*ss(1.0, .93, la), f'fl_{s}_2': ss(.93, 1.0, la)}; su = np.maximum(sum(te.values()), .05)
                for n_, a_ in te.items(): G[:, IDX[n_]] += (hin*rest*a_/su).ravel()
                for j in range(3): G[:, IDX[f'f3_{s}_{j}']] += (hin*f4*w4[..., j]).ravel()
                wirbel(G, P[..., 2].ravel(), (hin*koe).ravel()); t = ss(.35, .8, VV); G[:, IDX[f'tuch3_{s}_0']] += (w*(1-t)).ravel(); G[:, IDX[f'tuch3_{s}_1']] += (w*t).ravel()
            # Wölbung und Falten, die von den Gelenken ausstrahlen
            falte = np.sin(U*PI*(7+k))*bauch*(.02+.03*VV)*(1-.5*VV)+.02*np.sin(VV*21+U*5)*bauch*ss(.6, 1, VV); P = P.copy(); P[..., 1] += .16*bauch*ss(0, .5, VV)*(1.4 if k == 3 else 1)+falte-.04; tuch(teile, P, G, x, nu, nv)
        # Vorhaut zwischen Schulter und Handgelenk
        nu, nv = 50, 16; U, VV = np.meshgrid(np.linspace(0, 1, nu), np.linspace(0, 1, nv), indexing='ij'); vo = bogen(V(.55, .45, 3.35), V(3.6, .95, 4.2), HAND+V(0, .02, -.10), 200); P = (auf(arm, U)-V(0, 0, .12))*(1-VV[..., None])+auf(vo, U)*VV[..., None]; P[..., 1] += .08*np.sin(VV*PI)
        G = np.zeros((nu*nv, len(BON)), F); wv = .8*VV*4*U*(1-U); b1 = ss(.40, .60, U); s0 = ss(.22, .0, U)
        for n_, a_ in ((f'fl_{s}_0', (1-b1)*(1-s0)), (f'fl_{s}_1', b1*(1-s0)), ('spine_06', s0)): G[:, IDX[n_]] += (a_*(1-wv)).ravel()
        G[:, IDX[f'vorn_{s}']] += wv.ravel(); tuch(teile, P, G, x, nu, nv)
        # Finger selbst, mit Knoten an den Gelenken
        for k in range(4):
            c, tt, kn = kurve(FING[k], 150); r = np.interp(tt, [0, .06, .5, .85, 1], [.115, .092, .060, .032, .012])*(1+.55*gl(tt, kn[1], .022)+.6*gl(tt, kn[2], .02)+.35*gl(tt, 0, .03)); q, N, T, tv, uv = rohr(c*V(x, 1, 1), r, 14); b1, b2 = ss(kn[1]-.03, kn[1]+.03, tv), ss(kn[2]-.03, kn[2]+.03, tv)
            G = np.zeros((len(q), len(BON)), F); G[:, IDX[f'f{k}_{s}_0']] = 1-b1; G[:, IDX[f'f{k}_{s}_1']] = b1*(1-b2); G[:, IDX[f'f{k}_{s}_2']] = b2; j, w = vier(G); f = S.noise(q, 9, 3); q = q+N*(.006*f)[:, None]; teile.append(Part('l_haut', q, N, T, col=np.stack([.75+.2*f, 0*tv, .5+.5*f, .25+.25*np.clip(f*2, 0, 1)], 1), joints=j, weights=w))

# ---------------------------------------------------------------- Zusammenbau
def richte(p, n, d, t): q = p+n*d[:, None]; N = normalen(q, t); return q, np.where(((N*n).sum(1) < 0)[:, None], -N, N)
def leib(teile):
    p, n, t = S.mesh(koerper, (-7.1, -2.95, -.6), (7.1, 1.25, 15.9), .0175*FEIN); print('Leib', len(p), flush=True)
    z = p[:, 2]; phi = np.arctan2(p[:, 0], p[:, 1]); ap = np.abs(phi); innen = ss(.22, .05, np.hypot(p[:, 0], p[:, 1])-radius(np.clip(z, -.5, 15.8), phi)); hals = .35*ss(4, 2, z); bauch = innen*ss(2.30-hals, 2.55-hals, ap)*ss(13.5, 11, z)
    def groesse(q): a = np.abs(np.arctan2(q[:, 0], q[:, 1])); z = q[:, 2]; g = .055+.075*ss(-.5, 4.5, z)*ss(15, 7, z)+.03*gl(a, .3, .5); return np.where(np.abs(q[:, 0]) > 1.3, .062, g)*np.where(q[:, 1] < -1.5, .75, 1)
    h, fuge, zuf = schuppen(p, groesse, 3); g = groesse(p); tief, na = narben(p, n)
    # Bauchschilde: quer liegende Platten, hinten überlappend
    b = z/.26+.10*S.noise(p, 1.2, 2); fb = b-np.floor(b); platte = (.35+.65*fb)*ss(0, .10, fb)*ss(1, .955, fb); fugeb = ss(.12, .02, np.minimum(fb, 1-fb))
    d = (h*g*.24*(.7+.6*zuf)*(1-.75*na))*(1-bauch)+bauch*platte*.040+tief+.006*S.noise(p, 14, 3, .6, 5); f = fuge*(1-bauch)+fugeb*bauch; q, N = richte(p, n, d, t); ao = S.occlusion(koerper, p, n, (.05, .15, .45, 1.1))*(1-.45*f)
    hell = np.clip(bauch*(.75+.25*zuf)+.9*na+.55*innen*ss(1.75, 2.5, ap)*(1-bauch)*ss(.25, .75, zuf+.4*S.noise(p, .9, 3, .5, 7))+.25*ss(.25, .6, S.noise(p, .55, 4, .55, 21)), 0, 1)*(1-.5*f); j, w = gewichte(p); teile.append(Part('l_haut', q, N, t, col=np.stack([ao, 0*ao, zuf, hell], 1), joints=j, weights=w))
def kopf(teile):
    for fn, name, lo, hi in ((oberkopf, 'head', (-.75, -.40, -2.2), (.75, .65, .42)), (unterkiefer, 'jaw', (-.6, -.56, -2.05), (.6, .02, .06))):
        p, n, t = S.mesh(fn, lo, hi, .0095*FEIN); gk = lambda q: .020+.026*ss(-1.5, -.2, q[:, 2])+.034*ss(.06, .20, q[:, 1]+.10*(q[:, 2]+1.2))*ss(.24, .08, np.abs(q[:, 0]))+.03*ss(.30, .42, q[:, 1]); h, fuge, zuf = schuppen(p, gk, 8, .4); g = gk(p); q = p.copy(); q[:, 0] = np.abs(q[:, 0]); maul = ss(.03, -.01, S.ell(q, (0, -.13, -1.12), (.225, .13, .80))); lid = ss(.075, .03, np.abs(S.ell(q, AUGE, (.145, .125, .15)))); tief, na = narben(p, n)
        d = h*g*.30*(.6+.7*zuf)*(1-maul)*(1-.7*na)*(1-.6*lid)+tief*.7+.0035*S.noise(p, 26, 3, .6, 5)+maul*.006*np.sin(p[:, 2]*70)*ss(-.02, -.1, p[:, 1]); q2, N = richte(p, n, d, t); ao = S.occlusion(fn, p, n, (.02, .06, .15, .35))*(1-.45*fuge*(1-maul))
        hell = np.clip(.8*na+.6*ss(-.12, -.32, p[:, 1])*(.4+.6*zuf)+.35*ss(.3, .7, S.noise(p, 1.6, 4, .55, 2)), 0, 1)*(1-.5*fuge); mt = maul[t].mean(1) > .5; j, w = fest(len(p), name)
        if name == 'head': k = ss(-.05, .38, p[:, 2]); j[:, 1] = IDX['spine_00']; w[:, 0] = 1-k; w[:, 1] = k
        for mat, sel in (('l_haut', ~mt), ('l_maul', mt)):
            i, inv = np.unique(t[sel], return_inverse=True)
            if len(i): teile.append(Part(mat, q2[i], N[i], inv.reshape(-1, 3), col=np.stack([ao, 0*ao, zuf, hell], 1)[i], joints=j[i], weights=w[i]))
        print(name, len(p), flush=True)
def auge(teile):
    for x in (-1, 1):
        c = AUGE*V(x, 1, 1); g = einheit(V(.90*x, .06, -.42)); a = einheit(np.cross(g, V(0, 1, 0))); b = np.cross(a, g); T, A = np.meshgrid(np.linspace(0, PI, 28), np.linspace(0, 2*PI, 49), indexing='ij'); d = (g*np.cos(T)[..., None]+(a*np.cos(A)[..., None]*x+b*np.sin(A)[..., None])*np.sin(T)[..., None]).reshape(-1, 3); t = gitter(28, 49); p = c+d*.118
        fn = np.cross(p[t[400, 1]]-p[t[400, 0]], p[t[400, 2]]-p[t[400, 0]]); t = t if fn@d[t[400, 0]] > 0 else t[:, ::-1]; j, w = fest(len(p), 'head'); teile.append(Part('l_auge', p, d, t, uv=np.stack([A.ravel()/(2*PI), 1-T.ravel()/PI], 1), col=np.tile(V(1, 0, .5, 0), (len(p), 1)), joints=j, weights=w))
        # Lider: zwei Wülste, das obere finster herabgezogen
        for hoch, r, w0 in ((1, .030, 1.25), (-1, .024, 1.15)):
            f = np.linspace(-w0, w0, 40); r0 = einheit(g*np.cos(f)[:, None]-a*x*np.sin(f)[:, None]+b*(hoch*(.36 if hoch > 0 else .46)*np.cos(f*1.2)+(.10*np.sin(f) if hoch > 0 else 0))[:, None])*.126; q, N, T2, tv, uv = rohr(c+r0, r*(.5+.5*np.cos(f*1.1)), 12); j, w = fest(len(q), 'head'); teile.append(Part('l_haut', q, N, T2, col=np.tile(V(.55, 0, .5, .15), (len(q), 1)), joints=j, weights=w))
def zaehne(teile):
    r = np.random.default_rng(2)
    for x in (-1, 1):
        for oben in (1, 0):
            for i, z in enumerate(np.arange(-1.93, -.62, .098+.012*(1-oben))+(0 if oben else .05)):
                if r.random() < .13 and abs(z+1.7) > .15: continue
                lang = (.07+.10*r.random()**1.5)*(1+1.5*gl(z, -1.66 if oben else -1.78, .07)+.45*gl(z, -1.15, .16)); br = np.interp(-z, [.6, 1.0, 1.5, 1.95], [.335, .275, .20, .10] if oben else [.34, .27, .185, .09]); s = -1 if oben else 1; a = V(x*br, -.115+lippe(z)-s*.05, z); e = a+V(x*(.012+.03*r.random()), s*(lang+.05), .03+.05*r.random())
                dorn(teile, 'l_zahn', bogen(a, (a+e)/2+V(x*.012, 0, -.02), e, 10), .026*(.8+lang*2.2), 'head' if oben else 'jaw', nu=9, seed=i, dunkel=False)
    q, N, T, tv, uv = rohr(bogen((0, -.27, -.35), (0, -.18, -1.0), (0, -.235, -1.62), 40), .10*np.sin(np.linspace(.35, 3.05, 40))**.5+.005, 20, 0, 1.25); q[:, 1] = -.24+(q[:, 1]+.24)*.55; j, w = fest(len(q), 'jaw'); teile.append(Part('l_maul', q, einheit(N*V(.55, 1, .55)), T, col=np.tile(V(.8, 0, .5, 0), (len(q), 1)), joints=j, weights=w))
def hoerner(teile):
    r = np.random.default_rng(9)
    for x in (-1, 1):
        v = lambda a: V(a[0]*x, a[1], a[2]); D = lambda a, b, c, r0, n=40, nu=18, ri=.05, s=0: dorn(teile, 'l_horn', bogen(v(a), v(b), v(c), n), r0, 'head', nu, ri, s); se = 'r' if x > 0 else 'l'
        P = kurve([v(a) for a in ((.27, .36, -.18), (.40, .62, .18), (.62, .80, .72), (.78, .72, 1.32), (.74, .86, 1.85))], 90)[0]; dorn(teile, 'l_horn', P, .155, 'head', 22, .10, 1+(x > 0)); D((.45, .30, -.06), (.72, .38, .3), (.92, .30, .72), .095, s=3); D((.48, .02, 0), (.72, -.02, .25), (.86, -.10, .58), .075, s=4); D((.42, -.22, .02), (.58, -.34, .22), (.62, -.48, .48), .058, s=5)
        for i, z in enumerate((-1.02, -.84, -.64, -.42)): D((.36+.03*i, .47, z), (.42+.03*i, .60, z+.03), (.46+.035*i, .68+.02*i, z+.16), .045, 14, 10, 0, i)
        for i, z in enumerate((-.35, -.62, -.92, -1.25)): D((.37-.05*i, -.30, z), (.42-.05*i, -.40, z+.06), (.42-.05*i, -.50+.02*i, z+.17), .035, 12, 9, 0, i)
        # Zacken an Ellbogen, Knie und Ferse
        for n, b, c, e, r0 in (('fl', 1, ELL+V(-.02, .05, .18), V(.0, .12, .62), .10), ('fl', 1, ELL+V(.35, .06, -.02), V(.08, .22, .34), .06), ('bein', 2, FER+V(0, 0, .08), V(0, .10, .42), .06), ('bein', 1, KNI+V(.06, .1, -.18), V(.05, .25, -.18), .07)): a = v(c); d = v(e); dorn(teile, 'l_horn', bogen(a, a+d*.5+V(0, .05, 0), a+d, 16), r0, f'{n}_{se}_{b}', 12)
    for i, (z, h) in enumerate(((-1.78, .05), (-1.55, .06), (-1.32, .07), (-1.1, .08), (-.88, .07))): y = .16+.12*(z+1.9); dorn(teile, 'l_horn', bogen((0, y, z), (0, y+.06+h, z), (0, y+.08+h*1.7, z+.12), 12), .035+h*.2, 'head', 10, 0, i)
    # Rückenkamm: große Platten auf der Mitte, zwei kleinere Reihen daneben, am Schwanz seitliche Dornen
    z = .12; i = 0
    while z < 15.3:
        g = .22+.42*gl(z, 4.6, 1.8)+.20*gl(z, 1.5, 1.2)+.30*gl(z, 14.6, .8)+.12*gl(z, 9, 3); g *= .85+.3*r.random(); ab = r.random() < .09; y = float(OB(z))*1.04; dorn(teile, 'l_horn', bogen((0, y-.06, z), (0, y+g*.75, z+g*.15), (0, y+g*(.55 if ab else 1.05), z+g*.95), 18), g*.20, None, 12, 0, i, .55)
        for x in (-1, 1):
            for f, k in ((.33, .42), (.62, .27)):
                if r.random() < .12: continue
                zz = z+.12*r.random()+(.1 if f > .5 else 0); R = radius(np.array([zz]), np.array([f]))[0]; o = V(np.sin(f)*x, np.cos(f), 0); q = o*R+V(0, 0, zz); dorn(teile, 'l_horn', bogen(q-o*.03, q+o*g*k*.7+V(0, 0, .02), q+o*g*k*.9+V(0, 0, g*k*1.1), 10), g*k*.27, None, 9, 0, i)
            if z > 9.5: R = float(BR(z)); L = .16+.38*gl(z, 14.8, .9); dorn(teile, 'l_horn', bogen((x*R*.9, 0, z), (x*(R+L*.6), .02, z+.05), (x*(R+L*.8), 0, z+L*.9), 12), L*.17, None, 10, 0, i)
        z += .17+.30*g; i += 1
def krallen(teile):
    for s, x in (('l', -1), ('r', 1)):
        for zx, zz, l in ZEHEN: e = (BAL+V(zx, -.16, zz)*V(l, 1, l))*V(x, 1, 1); d = einheit(V(zx*x*.4, 0, zz)); dorn(teile, 'l_kralle', bogen(e-d*.05, e+d*.22+V(0, .10, 0), e+d*.36+V(0, -.16, 0), 18), .078, f'zeh_{s}_{int(zz > 0)}', 14)
        a = (HAND+V(-.05, .06, -.12))*V(x, 1, 1); dorn(teile, 'l_kralle', bogen(a, a+V(-.08*x, .28, -.34), a+V(-.12*x, .10, -.72), 26), .095, f'daumen_{s}', 14)

if __name__ == '__main__':
    teile = []
    for f in (leib, kopf, auge, zaehne, hoerner, krallen, huelle): f(teile)
    write(os.path.join(ART, 'models', 'lindwurm.skraw'), teile, [dict(name=a, parent=b, pos=[float(v) for v in c-(BON[b][2] if b >= 0 else 0)], rot=[0, 0, 0, 1]) for a, b, c in BON])
