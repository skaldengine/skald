"""Orun: Glefe. Schaft aus schwarzem Holz, Bronzebeschläge, Wicklung; die Klinge steckt im Unterkiefer eines Drachen.
Ursprung = Griff der rechten Hand, Waffe längs +x, Schneide +z, y quer zur Klinge. Maße der 1,80-m-Figur.
python art/glefe.py [bild]   → cache/art/models/glefe.skraw"""
from orun_kopf import Umbau, knochenrisse
from orun_werk import *
import maserung, numba
from scipy.spatial import cKDTree
STARR = lambda P: fest(P, chest=1.)
HINTEN, KRAGEN, SPITZE = -.55, .56, 1.245

# ---------------------------------------------------------------- Klinge als Feld
UMRISS = np.array([(.560, .016), (.605, .030), (.655, .058), (.735, .088), (.84, .106), (.95, .110), (1.06, .095), (1.15, .058), (1.215, .006), (1.245, -.052), (1.205, -.034), (1.14, -.020), (1.085, -.020), (1.058, -.034), (1.035, -.078), (1.012, -.040), (.985, -.026), (.90, -.024), (.78, -.024), (.66, -.022), (.56, -.016)])
RUECKEN = 9                                   # ab hier Rücken
def _umriss():
    a = spline(np.c_[UMRISS[:RUECKEN+1], np.zeros(RUECKEN+1)], 260)[:, :2]; b = np.concatenate([np.linspace(UMRISS[i], UMRISS[i+1], 14, endpoint=False) for i in range(RUECKEN, len(UMRISS)-1)]+[UMRISS[-1:]]); return a, b
EDGE, BACK = _umriss()
@numba.njit(parallel=True, cache=True)
def _innen(q, V_):
    o = np.zeros(len(q), np.bool_)
    for i in numba.prange(len(q)):
        x, y = q[i]; c = False; j = len(V_)-1
        for k in range(len(V_)):
            if (V_[k, 1] > y) != (V_[j, 1] > y) and x < (V_[j, 0]-V_[k, 0])*(y-V_[k, 1])/(V_[j, 1]-V_[k, 1])+V_[k, 0]: c = not c
            j = k
        o[i] = c
    return o
class Klinge:
    """Keilschliff aus dem Abstand zur Schneide, Scharten, Schmiedewellen, Gravur und Adern. Marken 0 Stahl, 5 Ader, 1 Gold"""
    def __init__(s):
        s.k, s.r = cKDTree(EDGE), cKDTree(np.r_[BACK, UMRISS[-1:]*.5+UMRISS[:1]*.5])
        # Adern: Äste vom Kiefer in den Stahl
        g = np.random.RandomState(6); A = []
        def ast(p, w, L, r, tiefe):
            q = [np.array(p)]; n = max(int(L/.004), 3)
            for i in range(n): w += g.normal(0, .17)+.10*np.sin(i*.33+p[0]*50); q.append(q[-1]+.004*np.array([np.cos(w), np.sin(w)])); (tiefe < 2 and i > 3 and g.rand() < .085) and ast(q[-1], w+g.choice([-1, 1])*g.uniform(.4, .95), L*(1-i/n)*g.uniform(.4, .8), r*(1-i/n*.6)*.75, tiefe+1)
            m = max(len(q)*8, 8); u = np.linspace(0, len(q)-1, m); q = np.array(q); t = u/u[-1]; A.append(np.c_[np.interp(u, np.arange(len(q)), q[:, 0]), np.interp(u, np.arange(len(q)), q[:, 1]), r*(1-t**1.3*.85)*(1+.25*np.sin(u*.9+p[0]*90))])
        for x, w, L in ((.63, .75, .13), (.70, .70, .14), (.77, .55, .17), (.85, .42, .22), (.92, .25, .26), (.99, .10, .20)): ast((x, -.012), w, L, .0030, 0)
        A = np.concatenate(A); s.a, s.ar = cKDTree(A[:, :2]), A[:, 2]
    def teile(s, p):
        q = p[:, [0, 2]].astype(np.float64); e = s.k.query(q)[0]; b = s.r.query(q)[0]; i = _innen(q, np.r_[EDGE, BACK]); d2 = np.where(i, -1, 1)*np.minimum(e, b)
        schart = .0060*np.clip(nz(np.c_[q[:, 0], 0*q], 34, 3, .6, 5)-.12, 0, 1)+.0105*np.clip(nz(np.c_[q[:, 0], 0*q], 13, 2, .5, 9)-.32, 0, 1)*2; e = np.where(i, e, -e)-schart*(e < .03)
        w = .0066*np.clip(e/.052, 0, 1)**.82*np.clip(1-.20*(e > .052)*st(.052, .058, e), 0, 1)*np.clip(.35+b/.012, 0, 1); a, j = s.a.query(q); ad = a-s.ar[j]; return q, e, b, d2, w, ad
    def welle(s, q, e, b):
        # eingehauene Wasserwellen im oberen Drittel, vom Kiefer weg flacher
        o = np.stack([q[:, 0]*1.0, q[:, 1]*1.0], 1); m = st(.054, .062, e)*st(.004, .010, b); r_ = np.full(len(o), 9.); hoch = np.full(len(o), -1.)
        for j in range(3):
            for i in range(9): c = np.array([.585+.060*i+.030*(j % 2), -.026+.0165*j]); r = np.linalg.norm(o-c, axis=1); k = (r < .033) & (hoch < 0); r_[k] = r[k]; hoch[k] = 1      # Seigaiha: Wellenbögen, vordere verdecken hintere
        return m*st(.15, .70, np.sin(r_*2*np.pi/.0082+.6))*(r_ < .033)*st(-.35, .10, nz(np.c_[q, 0*e], 14, 3, s=12))
    def __call__(s, p):
        p = np.asarray(p, F); r = np.full(len(p), .05, F); grob = np.maximum(np.abs(p[:, 1])-.012, np.maximum(p[:, 0]-1.26, .54-p[:, 0])); n = np.nonzero(grob < .02)[0]
        if len(n):
            z = p[n]; q, e, b, d2, w, ad = s.teile(z); h = w-.0014*s.welle(q, e, b)-.0016*np.clip(1-ad/.0008, 0, 1)*(ad < .0008)+.0007*np.exp(-((ad-.0022)/.0011)**2)+.00042*nz(z*V(1, 0, 1), 42, 4, .6, 3)+.0011*np.minimum(0, nz(z*V(1, 0, 1), 70, 3, .6, s=8)+.16)+.0003*np.sin((q[:, 1]+.25*q[:, 0]+.006*nz(z, 9, 3, s=2))*2*np.pi/.011)*st(.010, .040, e)*st(.060, .046, e); r[n] = np.maximum(np.abs(z[:, 1])-h, np.maximum(d2, -e))*.85
        r[grob >= .02] = grob[grob >= .02]; return r.astype(F)
    def marke(s, p): q, e, b, d2, w, ad = s.teile(np.asarray(p, F)); return np.where(ad < .0003, 5, 0)

# ---------------------------------------------------------------- Kiefer, Kragen, Schaft
def kiefer():
    """Unterkiefer: zwei Äste links und rechts der Klinge, vorn verwachsen. Marken 0 Knochen, 1 Zahn, 2 Zahnfleischrest"""
    S = Form(False); g = np.random.RandomState(3)
    for s in (-1, 1):
        y = lambda v: s*v; S.kurve([(.545, y(.018), .030), (.580, y(.021), .012), (.640, y(.0165), -.018), (.72, y(.0145), -.033), (.82, y(.0140), -.040), (.92, y(.0135), -.040), (1.0, y(.0110), -.034), (1.050, y(.004), -.024)], [.0110, .0185, .0190, .0165, .0155, .0165, .0190, .0130], .004, form=1.7, up=(0, s, 0), flach=.68)
        S.kurve([(.575, y(.021), .010), (.560, y(.0215), -.016), (.548, y(.021), -.042), (.556, y(.0195), -.060)], [.0105, .0085, .0065, .0025], .005, form=1.6); S.ell((.545, y(.021), .031), (.0105, .0095, .0105), .003)      # Kronenfortsatz, Gelenkkopf
        S.kurve([(.60, y(.030), .003), (.70, y(.0265), -.020), (.84, y(.0265), -.028), (.96, y(.0235), -.030)], [.001, .0030, .0032, .001], .004, form=1.5)
        for i, x in enumerate(np.linspace(.655, 1.005, 11)):
            if (s, i) in ((1, 3), (-1, 6)): S.ell((x, y(.0135), -.052), (.006, .005, .006), .002, mode=1); continue                  # Lücken
            L = (.026+.018*np.sin(np.pi*min(i/7., 1))**1.2+(.030 if i in (4, 9) else 0)+.026*(i == 10))*g.uniform(.88, 1.12); r = .0056+.0036*(L/.05); q = V(x, y(.0135), np.interp(x, [.64, .82, .92, 1.0], [-.034, -.053, -.053, -.047])); S.kurve([q+V(0, 0, .010), q+V(-.002, s*.001, -.002), q+V(-.0045-.08*L, s*.0035, -L*.55), q+V(-.004-.50*L, s*.001, -L*.93)], [r*.92, r*1.05, r*.66, .0004], .0008, tag=1, form=1.8, flach=.80, up=(0, 1, 0)); S.ring(q+V(-.001, 0, -.0035), (.1, 0, 1), r*1.02, .0014, .0018)
    return Umbau(S, knochenrisse(4, .0012, 60., .06), .012)
def kragen():
    """Bronzekragen mit Lotusblättern, Bändern um Kiefer und Klinge, Jadeaugen. Marken 2 Bronze, 1 Gold, 5 Jade"""
    S = Form(False); X = (1, 0, 0); S.kurve([(.455, 0, 0), (.475, 0, 0), (.50, 0, 0), (.535, 0, 0), (.560, 0, 0)], [.0170, .0205, .0195, .0245, .0190], tag=2)
    for x, r, t, m in ((.457, .0185, .0030, 1), (.470, .0215, .0024, 2), (.498, .0205, .0032, 1), (.515, .0215, .0020, 2)): S.ring((x, 0, 0), X, r, t, .0006, tag=m)
    for k in range(9):
        for lag, (l, r, w0) in enumerate(((.052, .0245, 0), (.036, .0225, .5))): a = (k+w0)*2*np.pi/9; d = V(0, np.cos(a), np.sin(a)); S.kurve([V(.510, 0, 0)+d*(r-.004), V(.510+l*.5, 0, 0)+d*(r+.0035), V(.510+l, 0, 0)+d*(r+.0055+.003*lag)], [.0062, .0078, .0008], .0006, tag=2, flach=.34, up=d, form=1.7)
    for x, b, n0, n1 in ((.612, .0065, .044, -.040), (.795, .0055, .012, -.052), (.965, .0045, .008, -.054)):      # Bänder: umschließen Kiefer und Klingenrücken
        for s in (-1, 1): S.kurve([(x, s*.006, n0+.004), (x, s*.0145, n0-.012), (x+.002, s*.0285 if x < .7 else s*.0275, n0*.2-.014), (x+.002, s*.026, n1-.002), (x, s*.010, n1-.012), (x, 0, n1-.013)], b, .0006, tag=2, flach=.36, up=(0, s, .02), form=4.); S.ell((x, s*.0155 if x < .7 else s*.0135, n0-.006), (.0042, .0042, .0042), .0006, tag=1); S.ell((x+.002, s*.0305, -.018), (.0040, .0035, .0040), .0006, tag=1)
    for s in (-1, 1): S.ell((.578, s*.0315, .008), (.0088, .0052, .0088), .0002, tag=5); S.ring((.578, s*.0305, .008), (0, 1, 0), .0098, .0020, .0008, tag=1)
    return Umbau(S, lambda p: .0005*nz(p, 70, 3, s=2)+.0009*np.minimum(0, nz(p, 26, 3, s=7)+.22), .01)
def schaft():
    """Holz mit Längsrissen und Ästen, leicht krumm. Marken 0 Holz"""
    S = Form(False); x = np.linspace(HINTEN+.03, .47, 14); S.kurve(np.c_[x, .0016*np.sin(x*7), .0020*np.sin(x*5+1)], .0145+.0010*np.sin(x*11), glatt=True)
    for q, a in ((-.23, .5), (.235, 2.4), (.33, 5.), (.40, 1.2)): S.ell((q, np.cos(a)*.0125, np.sin(a)*.0125), (.010, .0055, .0055), .006)
    return Umbau(S, lambda p: -.0011*np.exp(-(nz(p, (7, 90, 90), 3, .5, 4)/.07)**2)*st(-.1, .3, nz(p, 9, 2, s=2))+.0005*nz(p, (16, 170, 170), 3, s=5), .01)
def beschlag():
    """Schuh, Ringe, Hülsen am Schaft. Marken 2 Bronze, 1 Gold, 5 Jade, 6 Grünspan"""
    S = Form(False); X = (1, 0, 0); a = HINTEN; S.kurve([(a-.045, 0, 0), (a-.030, 0, 0), (a-.012, 0, 0), (a+.010, 0, 0), (a+.030, 0, 0), (a+.055, 0, 0)], [.0015, .0085, .0150, .0205, .0180, .0168], tag=2)
    for k in range(6): w = k*np.pi/3; d = V(0, np.cos(w), np.sin(w)); S.kurve([V(a-.012, 0, 0)+d*.0145, V(a+.012, 0, 0)+d*.0235, V(a+.032, 0, 0)+d*.0190], [.0008, .0058, .0008], .0006, tag=2, flach=.45, up=d)
    S.ell((a-.024, 0, 0), (.012, .0118, .0118), .0004, tag=5)
    for x, r, t, m in ((a+.036, .0185, .0026, 1), (a+.052, .0180, .0020, 2), (-.290, .0165, .0030, 2), (-.282, .0165, .0018, 1), (-.150, .0163, .0024, 2), (.132, .0163, .0030, 2), (.142, .0165, .0018, 1), (.300, .0158, .0020, 2), (.312, .0165, .0036, 2), (.324, .0158, .0020, 1)): S.ring((x, 0, 0), X, r, t, .0007, tag=m)
    for x0, x1 in ((.150, .200), (-.275, -.235)):      # Hülsen mit durchbrochenem Wolkenmuster
        S.auf(); S.kurve([(x0, 0, 0), (x1, 0, 0)], .0172, tag=2, glatt=False); [S.zyl(((x0+x1)/2+dx, np.cos(w)*.017, np.sin(w)*.017), (0, np.cos(w), np.sin(w)), .0052, .006, .001, .0008, mode=1) for w, dx in ((k*np.pi/3, .010*(-1)**k) for k in range(6))]; S.zu()
    # Öse mit zwei losen Ringen
    S.ring((.312, .0, -.0245), (0, 1, 0), .0062, .0020, .001, tag=2); S.ring((.314, .003, -.0455), (.9, .4, .1), .0165, .0021, 0, tag=2); S.ring((.318, -.004, -.0480), (.5, .85, -.1), .0190, .0018, 0, tag=1)
    return Umbau(S, lambda p: .0004*nz(p, 80, 3, s=2)+.0008*np.minimum(0, nz(p, 30, 3, s=7)+.2), .01, lambda p, m: np.where((m == 2) & (nz(p, 24, 4, .6, 5) > .10), 6, m))
def wicklung(x0, x1, gang, r, seed, r0=.0150):
    """Enge Lage Schnur, darüber ein Kreuzband; einzelne Gänge sitzen locker"""
    n = int((x1-x0)/gang); u = np.linspace(0, n*2*np.pi, n*20); x = x0+(x1-x0)*u/u[-1]+gang*.35*nz(np.c_[u*.05, 0*u, 0*u+seed], 1, 2); h = r0+r*.55+.0011*np.clip(nz(np.c_[u*.10, 0*u+3, 0*u+seed], 1, 3), 0, 1); W = np.stack([x, np.cos(u)*h, np.sin(u)*h], 1)[None]; out = [schnuere(W, r, fest(W[0].astype(F), chest=1.), up=(1, 0, 0), seiten=6, flach=.8, seed=seed, uvs=.016)]
    m = max(int((x1-x0)/.034), 2)
    for s_ in (-1, 1): u = np.linspace(0, m*2*np.pi, m*40); h = r0+r*1.7+.0010*(1+s_*np.sin(2*u)); W = np.stack([x0+(x1-x0)*u/u[-1], np.cos(s_*u+1)*h, np.sin(s_*u+1)*h], 1)[None]; out.append(schnuere(W, .0026, fest(W[0].astype(F), chest=1.), up=(1, 0, 0), seiten=7, flach=.55, mat='o_leder', seed=seed+3, uvs=.016))
    return out
def schweif():
    """Nasser Haarschweif am Kragen und eine Quaste: liegen am Schaft nach hinten an"""
    g = np.random.RandomState(8); n = 1500; k = 9; t = np.linspace(0, 1, k); a = g.uniform(0, 2*np.pi, n); b = np.round(a/(2*np.pi)*15+g.normal(0, .22, n))/15*2*np.pi; L = g.uniform(.06, .17, n)*(1-.25*(np.cos(b) > .4)); w = a[:, None]*(1-t**.6)+(b[:, None]+.5*np.sin(b*3)[:, None]*t)*t**.6; r = .0175+(.0065*np.sin(np.pi*np.minimum(t*1.15, 1))+.004*t)[None]*g.uniform(.3, 1.5, (n, 1))+.014*(np.sin(b*5)*.5+.5)[:, None]*t**2; P = np.stack([.448-L[:, None]*t, np.cos(w)*r, np.sin(w)*r], -1); return schnuere(P, .00075*g.uniform(.6, 1.2, (n, 1))*(1-t**3*.8)[None], fest(P[:, 0].astype(F), chest=1.), up=(.1, .2, 1), seiten=3, mat='o_quaste', seed=2)

def bau(bild=False):
    L = []; B = {0: 'o_klinge', 5: 'o_ader', 1: 'o_gold', 's': .5}; f = STARR
    def drei(S, k, h, z, m): t = gussteil(S, k, h, z, m, f); print(sum(len(p.tris) for p in t), [p.mat for p in t], flush=True); L.extend(t)
    drei(Klinge(), ((.55, -.013, -.085), (1.252, .013, .116)), .00085, 190000, B)
    drei(kiefer(), ((.52, -.037, -.125), (1.075, .037, .050)), .0010, 120000, {0: 'o_knochen', 1: 'o_zahn'})
    drei(kragen(), ((.445, -.040, -.065), (.985, .040, .055)), .0009, 90000, {0: 'o_bronze', 2: 'o_bronze', 1: 'o_gold', 5: 'o_jade'})
    drei(schaft(), ((-.54, -.022, -.022), (.48, .022, .022)), .0010, 45000, {0: 'o_holz'})
    drei(beschlag(), ((-.60, -.030, -.072), (.335, .030, .030)), .0009, 90000, {0: 'o_bronze', 2: 'o_bronze', 1: 'o_gold', 5: 'o_jade', 6: 'o_gruenspan'})
    L += wicklung(-.140, .124, .0040, .0021, 1)+wicklung(-.485, -.300, .0040, .0021, 2)+[schweif()]
    # Lederband mit Zettelrest und Wirbel am Ring
    from orun_ruestung import wirbel, scheibe; import orun_ruestung as RU
    for q, x, z, s in ((gussteil(RU.scheibe(), RU.KASTEN_R['scheibe'], .0007, 1600, {0: 'o_jade'}, f), .300, -.066, 1.),):
        for p in q: M = rot('x', 78); p.pos = (p.pos@M.T*s+V(x+.012, .002, z)).astype(F); p.nrm = (p.nrm@M.T).astype(F); L.append(p)
    P = np.concatenate([p.pos for p in L]); o = np.cumsum([0]+[len(p.pos) for p in L]); S = Strahl(P, np.concatenate([p.tris.astype(np.int64)+a for p, a in zip(L, o)]))
    for p in L: a = verdeckung(S, p.pos, p.nrm, 26, .04, .0005); p.col[:, 0] = np.clip(a, .12, 1)
    maserung.dach = lambda P, C: C; maserung.HOLZ = set(); skraw.write(os.path.join(ROOT, 'cache', 'art', 'models', 'glefe.skraw'), L)
    if bild:
        FA = {'o_klinge': (.30, .31, .30), 'o_ader': (.2, 1.3, .7), 'o_gold': (.6, .4, .15), 'o_knochen': (.45, .38, .27), 'o_zahn': (.55, .47, .32), 'o_bronze': (.20, .13, .07), 'o_jade': (.25, .45, .33), 'o_holz': (.05, .04, .035), 'o_gruenspan': (.13, .22, .17), 'o_leder': (.05, .035, .025), 'o_schnur': (.18, .14, .10), 'o_quaste': (.35, .33, .28)}; C = np.concatenate([np.broadcast_to(np.array(FA[p.mat], F), p.pos.shape) for p in L]); N = np.concatenate([p.nrm for p in L]); T = np.concatenate([p.tris.astype(np.int64)+a for p, a in zip(L, o)]); D = os.path.join(ROOT, 'cache', 'bilder'); M = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]], F); P, N = P@M.T, N@M.T      # Schneide nach oben
        zeig(P, N, T, D+'/g0.png', (.35, .1, 4.), (.35, 0, 0), 14, 1800, 460, C); zeig(P, N, T, D+'/g1.png', (.72, .15, .95), (.86, .01, 0), 37, 1800, 900, C); zeig(P, N, T, D+'/g2.png', (.10, .10, .8), (.30, -.01, 0), 34, 1800, 700, C); from PIL import Image; I = [Image.open(D+'/g%d.png' % i) for i in range(3)]; O = Image.new('RGB', (1800, sum(i.height for i in I))); y = 0
        for i in I: O.paste(i, (0, y)); y += i.height
        O.save(D+'/glefe.png')
if __name__ == '__main__': bau('bild' in sys.argv)
