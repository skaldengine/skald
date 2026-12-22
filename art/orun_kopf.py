"""Oruns Kopf: Totenmaske aus Jade und Gold, Drachenschädel, Geweih, Krone aus Orgelpfeifen, das verdorrte Gesicht darunter.
python art/orun_kopf.py maske|schaedel|geweih|krone|kopf [Raster] [zorn]"""
from orun_werk import *

@nb.njit(parallel=True, fastmath=True)
def _risse(P, C, weg, amp, f):
    """je Punkt: Abstand zur nächsten Bruchkante, Nummer der Scherbe, Nummer der Nachbarin, Lage zu den fehlenden Scherben (>0 = fehlt)"""
    n = len(P); E = np.empty(n, np.float32); I = np.empty(n, np.int32); J = np.empty(n, np.int32); G = np.empty(n, np.float32)
    for i in nb.prange(n):
        x, y, z = P[i, 0], P[i, 1], P[i, 2]; x += amp*fb(x*f, y*f, z*f, 3, .55); y += amp*fb(x*f+9.1, y*f, z*f+3.3, 3, .55); z += amp*fb(x*f, y*f+5.7, z*f+1.9, 3, .55); b = 1e9; k = 0; a0 = 1e9; a1 = 1e9; k0 = 0; k1 = 0
        for c in range(len(C)):
            d = (x-C[c, 0])**2+(y-C[c, 1])**2+(z-C[c, 2])**2
            if d < b: b = d; k = c
            if weg[c]:
                if d < a1: a1 = d; k1 = c
            elif d < a0: a0 = d; k0 = c
        e = 1e9; j = k
        for c in range(len(C)):
            if c == k: continue
            ux = C[c, 0]-C[k, 0]; uy = C[c, 1]-C[k, 1]; uz = C[c, 2]-C[k, 2]; l = np.sqrt(ux*ux+uy*uy+uz*uz)+1e-9; g = -((x-(C[c, 0]+C[k, 0])/2)*ux+(y-(C[c, 1]+C[k, 1])/2)*uy+(z-(C[c, 2]+C[k, 2])/2)*uz)/l
            if g < e: e = g; j = c
        E[i] = e; I[i] = k; J[i] = j
        if a1 > 1e8: G[i] = -1.
        else: l = np.sqrt((C[k0, 0]-C[k1, 0])**2+(C[k0, 1]-C[k1, 1])**2+(C[k0, 2]-C[k1, 2])**2); G[i] = (a0-a1)/(2*l)
    return E, I, J, G
class Bruch:
    """Form mit Sprüngen: manche mit Gold gefüllt (Marke gold), manche offen, einzelne Scherben fehlen. Jede Scherbe sitzt ein wenig anders"""
    def __init__(s, S, C, weg=None, gold=.62, wulst=.0006, breit=.00085, amp=.012, f=26., marke=7, versatz=.0004, seed=3):
        s.S = S; s.C = np.asarray(C, np.float64); s.weg = np.zeros(len(C), np.bool_) if weg is None else np.asarray(weg, np.bool_); s.gold = gold; s.w = wulst; s.b = breit; s.amp = amp; s.f = f; s.m = marke; g = np.random.RandomState(seed); s.v = (g.normal(0, versatz, len(C))).astype(F); s.h = g.rand(len(C), len(C)); s.h = (s.h+s.h.T) % 1
    def _r(s, p): return _risse(np.asarray(p, np.float64), s.C, s.weg, s.amp, s.f)
    def __call__(s, p):
        p = np.asarray(p, F); d = s.S(p); n = np.nonzero(np.abs(d) < .02)[0]
        if len(n):
            E, I, J, G = s._r(p[n]); g = s.h[I, J] < s.gold; e = np.exp(-(E/s.b)**2).astype(F); q = d[n]+s.v[I]*(1-e); q = np.where(g, q-s.w*e, q+s.w*1.6*np.exp(-(E/(s.b*.6))**2)); d[n] = np.maximum(q, G) if s.weg.any() else q
        return d
    def marke(s, p):
        m = s.S.marke(p); E, I, J, G = s._r(p); return np.where((E < s.b*1.5) & (s.h[I, J] < s.gold) & ((m == 0) | (m == 3)) & (G < -.0006), s.m, m)
    def glimmen(s, p): return np.exp(-(s._r(p)[0]/(s.b*.80))**2).astype(F)

def maske(zorn=False):
    """Ruhiges, geschlossenes Gesicht. Marken: 0 Jade, 1 Gold, 4 innen, 7 Goldnaht"""
    S = Form(); G = Satz(S, MG); E, K, haft = G.E, G.K, G.haft; Z = (0, -.5, -1)
    # Schädel, schmales Untergesicht, Kinn, Wangenbeine
    E(0, .9, -.4, 6.9, 10.4, 8.6); E(0, -4.6, 2.2, 5.1, 5.6, 6.5, 2.4); E(0, -8.0, 6.9, 1.9, 1.5, 1.9, 1.8); E(3.55, -1.6, 5.0, 2.25, 2.0, 2.4, 2.0, rot('z', 18)); E(2.4, -6.0, 5.0, 1.7, 2.6, 2.0, 1.5)
    # Augenhöhlen flach, hohe geschwungene Brauen als feiner Grat
    E(2.95, .95, 9.5, 2.05, 1.20, 2.1, 1.3, rot('z', 4), mode=1)
    K([(.75, 1.6, 8.4), (1.5, 2.65, 8.5), (2.9, 3.25, 7.9), (4.5, 2.95, 6.5), (5.9, 1.7, 4.4)], [.30, .36, .34, .30, .10], .55, form=1.5)
    # geschlossene Lider: gewölbter Augapfel, Lidspalte tief gezogen, Lidfalte darüber
    E(2.95, .72, 6.35, 1.62, 1.22, 1.45, .45, rot('z', -2)); lid = [(1.35, .62), (1.9, .18), (2.75, -.12), (3.6, -.02), (4.35, .38), (4.85, .72)]
    K(haft([(x, y+.10, 7.5) for x, y in lid], .02, Z), [.10, .17, .20, .20, .17, .04], .10, form=1.6, tag=1); K(haft([(x, y-.17, 7.5) for x, y in lid], -.02, Z), [.05]*6, amp=.0016, breit=.0009); K(haft([(x*1.0+.05, y*.55+1.38, 7.3) for x, y in lid], -.01, Z), [.05]*6, amp=.0012, breit=.0011)
    # Nase: langer schmaler Rücken
    K([(0, 2.4, 8.05), (0, .9, 8.75), (0, -.7, 9.75), (0, -1.75, 10.45)], [.62, .56, .62, .66], 1.25, form=1.9); E(0, -1.95, 10.35, .82, .66, .80, .45); E(.98, -2.15, 9.35, .62, .58, .85, .35, rot('y', 14)); E(.52, -2.72, 9.75, .30, .26, .62, .16, mode=1, tag=4)
    # Mund: volle, ruhige Lippen, Winkel kaum gehoben
    E(0, -4.0, 7.0, 2.7, 2.1, 2.45, 1.5); K([(0, -3.92, 9.38), (.55, -3.72, 9.36), (1.25, -3.92, 8.95), (2.05, -4.10, 8.15), (2.5, -4.08, 7.65)], [.34, .40, .35, .22, .05], .22, form=1.7); K([(0, -4.88, 9.25), (.9, -4.86, 9.02), (1.7, -4.52, 8.35), (2.35, -4.16, 7.75)], [.52, .46, .30, .05], .22, form=1.8)
    K(haft([(0, -4.38, 9), (.6, -4.28, 9), (1.4, -4.34, 8.6), (2.2, -4.20, 7.8), (2.85, -3.92, 7.1)], -.05, Z), [.05]*5, amp=.0026, breit=.0009); K(haft([(0, -2.95, 9), (0, -3.6, 9)], 0, Z), [.05]*2, amp=.0014, breit=.0022, sp=False); K(haft([(0, -5.95, 9), (.9, -5.85, 8.6)], 0, Z), [.05]*2, amp=.0018, breit=.0035)
    # lange Ohren mit Ring
    K([(6.5, 1.6, .2), (7.3, 2.6, -.8), (7.75, 1.6, -1.7), (7.6, -.6, -1.6), (7.3, -2.4, -1.0), (7.35, -5.2, -.7), (7.2, -6.6, -.5), (6.9, -5.4, -.2), (6.8, -2.6, .2), (6.75, -.6, .4), (6.6, 1.0, .5)], [.30, .42, .42, .38, .36, .42, .46, .30, .26, .26, .22], .25, form=1.8); K([(6.9, 1.0, -.3), (7.15, -.4, -.7), (6.95, -1.8, -.3)], [.35, .42, .25], .3)
    S.ring(G.P(7.25, -7.35, -.55), (.15, 0, 1), .0078, .0019, 0, tag=1); S.ell(G.P(7.3, -8.55, -.55), (.0036, .0062, .0036), .001, tag=1)
    G.basis = S.stand()
    # Gold: Randwulst, Tränenbahnen, Quellzeichen auf der Stirn
    pts = np.array([(-90, 0, -9.7, 7.6), (-72, 2.0, -9.3, 6.4), (-55, 3.8, -7.9, 4.6), (-35, 5.3, -5.2, 3.0), (-12, 6.2, -1.6, 2.2), (10, 6.55, 1.6, 2.0), (32, 6.35, 4.8, 2.0), (55, 4.6, 7.8, 2.6), (75, 2.0, 9.6, 3.0), (90, 0, 10.0, 3.1)]); rand = haft([[np.interp(a, pts[:, 0], pts[:, k]) for k in (1, 2, 3)] for a in np.linspace(-90, 90, 60)], .06, Z, 3); rand = np.stack([np.interp(np.linspace(0, 59, 40), np.arange(60), __import__('scipy.ndimage').ndimage.gaussian_filter1d(rand[:, k], 3, mode='nearest' if k != 0 else 'nearest')) for k in range(3)], 1); rand[[0, -1], 0] = 0
    K(rand, [.42]*40, .06, form=2.4, flach=.7, tag=1, n=140); K(rand*[.945, .955, 1]+[0, 0, .55], [.13]*40, .04, tag=1, n=140)
    for i, (x0, dx, r) in enumerate(((2.75, .55, .17), (3.35, 1.0, .12))): t = np.linspace(0, 1, 9); K(haft(np.c_[x0+dx*t-1.0*t**2.4*(1+i*.4)+.10*np.sin(t*9+i), -.35-t*(7.0-i*1.5), 7.5-2.2*t], .03, Z, 1), np.r_[[.06], np.full(7, r), [r*1.6]], .05, form=1.6, tag=1)
    for r, w in ((1.55, .15), (1.05, .12)): t = np.linspace(-.5*np.pi, .5*np.pi, 14); K(haft(np.c_[np.cos(t)*r, 5.6+np.sin(t)*r*1.25, np.full(14, 8.)], .02, Z), [w]*14, .04, form=1.7, tag=1)
    E(*haft([(0, 5.5, 8.)], .05, Z)[0], .55, .85, .40, .05, tag=1, sp=False); K(haft([(0, 6.6, 8), (0, 7.9, 7), (0, 9.3, 5.6)], .04, Z), [.30, .22, .08], .05, form=1.5, tag=1, sp=False)
    G.basis = None; S.rauh(.00028, 60, 3, 2); S.rauh(.0005, 14, 2, 5); S.schale(.0040, .0008)
    # nur die Vorderseite, unten offen
    S.auf(); S.ebene(G.P(0, 0, 1.4), (0, -.10, 1), 0, 0); [S.auf(), S.ebene(G.P(0, 0, -2.6), (0, 0, 1), 0, 0), S.ebene(G.P(6.25, 0, 0), (-1, 0, 0), 0, 2), S.zu(0, 0)]; S.zu(.0008, 2)
    # Scherben: dicht um den Schlag am rechten Jochbein
    g = np.random.RandomState(11); q = g.uniform((-7, -9.5, 0), (7, 10.5, 0), (150, 3)); w = np.exp(-((q[:, 0]-4.2)**2+(q[:, 1]-3.5)**2)/16)*.7+.13; q = q[g.rand(150) < w*(1.2 if zorn else .62)]; q[:, 2] = 8.6-.105*q[:, 0]**2-.035*(q[:, 1]-.5)**2; C = np.array([G.P(a) for a in q])
    if zorn: weg = q[:, 0]+.22*q[:, 1]+1.1*np.sin(q[:, 1]*1.1) > -.2; weg |= ((q[:, 0]+3)**2+(q[:, 1]+7.4)**2 < 3.0)
    else: e = np.array([(4.9, 6.4), (3.3, 7.3), (5.6, 4.2), (3.9, 4.6), (4.0, 8.6), (4.6, -6.6), (3.1, -7.4)]); q = np.r_[q[np.hypot(q[:, 0]-4.6, q[:, 1]-6.2) > 2.6], np.c_[e, 8.6-.105*e[:, 0]**2-.035*(e[:, 1]-.5)**2]]; C = np.array([G.P(a) for a in q]); weg = np.arange(len(q)) == len(q)-7; weg[-2] = True
    return Bruch(S, C, weg)

DS = rot('x', -5); MK = MS+V(0, .020, 0)
class Umbau:
    """Verschiebungsfeld auf einer Form, nur nahe der Fläche; m(p, marke) ändert Marken"""
    def __init__(s, S, f, nah=.012, m=None): s.S = S; s.f = f; s.nah = nah; s.m = m
    def __call__(s, p): p = np.asarray(p, F); d = s.S(p); n = np.nonzero(np.abs(d) < s.nah)[0]; d[n] += s.f(p[n]) if len(n) else 0; return d
    def marke(s, p): m = s.S.marke(p); return m if s.m is None else s.m(p, m)
def knochenrisse(seed=0, tief=.0011, f=34., breit=.055): return lambda p: tief*(np.exp(-(nz(p, (f, f, f*.45), 3, .5, seed)/breit)**2)*st(-.15, .35, nz(p, 12, 2, s=seed+4)))+.0004*nz(p, 95, 3, s=seed+1)+.0011*nz(p, 22, 3, s=seed+2)

def schaedel(sc=1.12, M=None, D=None):
    """Oberer Drachenschädel, sitzt wie ein Helm über der Maske. Marken: 0 Knochen, 1 Zahn, 2 Bronze, 4 dunkel"""
    S = Form(); H = Satz(S, MK if M is None else M, DS if D is None else D, sc); E, K = H.E, H.K; haft = H.haft
    E(0, 1.6, -3.2, 5.4, 4.0, 6.6); E(0, 1.2, 3.0, 4.9, 3.4, 5.5, 2.2)                                                                    # Hirnschädel, Stirn
    K([(0, 1.5, 4), (0, 1.4, 9), (0, .7, 15), (0, .1, 20), (0, -.5, 23.4)], [4.2, 3.35, 2.6, 2.35, 1.7], 1.8, flach=.80, up=(0, 1, -.1)); E(0, .1, 22.0, 2.15, 1.35, 1.9, 1.2); K([(0, .9, 19.5), (0, 1.0, 22.6), (0, .1, 24.6), (0, -1.6, 25.0)], [.6, .8, .75, .15], .7, form=1.5, sp=False)   # Schnauze mit breiter Nase
    K([(1.6, 3.6, -4), (2.3, 4.2, 2), (2.0, 3.5, 8), (1.5, 2.6, 14), (1.2, 1.8, 19)], [.5, .9, .75, .55, .3], .8, form=1.5); K([(0, 4.6, -8), (0, 5.2, -3), (0, 4.4, 3), (0, 3.5, 9)], [.5, .8, .6, .1], .8, form=1.4, sp=False)
    # Oberkieferleiste, Jochbogen, Hinterhaupt
    K([(2.0, -1.4, 21.5), (2.9, -1.5, 16), (3.7, -1.7, 10), (4.7, -1.9, 4.5), (5.9, -1.8, .5)], [.95, 1.0, 1.1, 1.1, .9], .9, form=2.); K([(4.6, -.6, 5), (6.7, -.9, 1.6), (7.3, -1.0, -3), (6.2, -.7, -7), (4.6, .4, -8.6)], [.85, .80, .75, .85, .9], .7, form=1.7, flach=.8); K([(4.4, 2.4, 3.2), (5.9, 1.4, 1.2), (6.8, -.6, .2)], [.8, .55, .6], .5)
    K([(3.6, 4.2, 5.2), (5.0, 4.8, 3.0), (6.2, 5.6, -.6), (7.3, 6.9, -4)], [.9, 1.0, .7, .05], .7, form=1.6); K([(4.8, 3.6, -3.2), (6.2, 4.2, -5.0)], [1.6, 2.0], .9)                          # Brauenhorn, Rosenstock
    for x, y, f, L in ((5.0, .4, -8.5, 3.4), (3.4, 2.0, -9.2, 4.2), (6.6, -1.4, -6.2, 2.8)): K([(x, y, f), (x*1.25, y+.5, f-L*.6), (x*1.38, y+1.3, f-L)], [.8, .5, .05], .6, form=1.6)
    # Öffnungen: Augen, Fenster davor, Nase, Schläfe
    E(4.6, 1.5, 4.0, 1.9, 1.75, 2.3, .5, rot('z', -18), mode=1, tag=4); E(5.0, 1.0, 3.0, 2.2, 1.2, 1.6, .5, mode=1, tag=4); K([(3.9, .9, 8.0), (3.4, .7, 12.5)], [1.15, .55], .4, mode=1, tag=4); K([(1.35, 1.35, 18.9), (1.55, .75, 22.4)], [.62, .72], .30, mode=1, tag=4); E(5.0, 1.7, -4.5, 1.7, 1.7, 2.2, .6, mode=1, tag=4)
    for f in np.linspace(9, 20, 7): E(3.4-.10*(f-9), -.5, f, .22, .26, .7, .1, mode=1, tag=4)
    # innen hohl, unten offen
    E(0, -2.2, -2.5, 5.6, 4.9, 7.4, .5, mode=1, tag=4); K([(0, -2.6, 3), (0, -2.6, 12), (0, -2.4, 20)], [3.4, 2.5, 1.4], .5, mode=1, tag=4)
    # Zähne: ungleich, einzelne fehlen
    g = np.random.RandomState(7); f = 21.6; i = 0
    while f > .8:
        for s in (-1, 1):
            x = np.interp(f, [.5, 4.5, 10, 16, 21.5], [5.85, 4.7, 3.7, 2.9, 2.0]); gross = {1: 3.0, 2: 3.6, 5: 3.4, 6: 2.6}.get(i, 1.7)*g.uniform(.8, 1.15); kaputt = g.rand() < .14; r = .30+.115*gross
            if g.rand() < .06: continue
            q = np.array([(x, -2.0, f), (x*1.04, -2.3-gross*.55, f+.10*gross), (x*1.0, -2.3-gross, f-.16*gross)]); q = q[:2] if kaputt else q; q[:, 0] *= s; K(q, [r, r*.70, .04][:len(q)], .25, tag=1, sp=False)
        f -= g.uniform(1.25, 1.75); i += 1
    for f in (22.8, 23.6): K([(.75*(24.4-f), -1.7, f), (.75*(24.4-f), -3.1, f+.2), (.7*(24.4-f), -4.0, f-.1)], [.42, .28, .04], .2, tag=1)
    # Reif aus Bronze um die Schnauze und die Stirn, Kordelloch
    for f0, y0, w in ((13.4, .9, .55), (-.6, 1.4, .75)):
        t = np.linspace(-.12*np.pi, 1.12*np.pi, 26); Q = haft(np.c_[np.cos(t)*9, y0+np.sin(t)*9, np.full(26, f0)], .10, (0, y0-1., f0), 1); K(Q, [w]*26, .05, form=3., flach=.34, tag=2, sp=False, n=70)
        for a in Q[2:-1:3]: q = np.array([0, y0-1, f0]); d = (a-q)/np.linalg.norm(a-q); E(*(a+d*.16), .24, .24, .24, .03, tag=2, sp=False)
    S.rauh(.0010, 26, 3, 3); return Umbau(S, knochenrisse(2))
KASTEN_KOPF = {'maske': ((-.085, 1.575, -.175), (.085, 1.815, .0)), 'schaedel': ((-.13, 1.68, -.34), (.13, 1.96, .14)), 'geweih': ((-.50, 1.76, -.22), (.54, 2.42, .26)), 'krone': ((-.16, 1.77, -.03), (.16, 2.13, .22)), 'gesicht': ((-.10, 1.30, -.17), (.10, 1.80, .13))}

def geweih(zorn=False, seite=0):
    """Beide Stangen, gerieft und beknotet. Marken: 0 Horn, 1 Goldkappe, 2 Bronzering, 3 Bruch"""
    S = Form(False); g = np.random.RandomState(4)
    for s, L in ((-1, GEWEIH_L), (1, GEWEIH_R)):
        if seite and s != seite: continue
        H = Satz(S, MS)
        for i, (p, r) in enumerate(L):
            p, r = np.array(p, float), np.array(r)
            if zorn and s < 0:                                                                   # die linke Stange ist im zweiten Drittel abgeschlagen
                if i in (3, 4, 5): continue
                if i == 0: q = spline(np.c_[p, r], 60)[:29]; p, r = q[:, :3], q[:, 3]
            q = spline(np.c_[p, r], 44); t = np.linspace(0, 1, 44); q[:, :3] += np.stack([nz(np.c_[t*3, 0*t+i, 0*t+s*3], 1, 3, s=k) for k in range(3)], 1)*.9*np.sin(np.pi*t)[:, None]; q[:, 3] *= 1+.10*nz(np.c_[t*9, 0*t+i, 0*t], 1, 2, s=9)*(q[:, 3] > .3)
            H.K(q[:, :3], q[:, 3], .9 if i else .2, form=2., rillen=0, glatt=False)
            if s < 0 and not zorn and i in (0, 3, 4): e = q[-12:]; H.K(e[:, :3], e[:, 3]+.10, .02, tag=1, glatt=False); H.K(e[:3, :3], e[:3, 3]+.24, .05, tag=1, glatt=False)
        # Rose am Ansatz, Ringe
        a, b = np.array(L[0][0][0]), np.array(L[0][0][1]); d = (b-a)/np.linalg.norm(b-a); Dv = V(d[0], d[1], -d[2])
        for k in range(11): w = k/11*2*np.pi; u = np.cross(d, [0, 0, 1.]); u /= np.linalg.norm(u); v = np.cross(d, u); c_ = a+d*1.2+(u*np.cos(w)+v*np.sin(w))*2.7; H.E(*c_, .75*g.uniform(.7, 1.2), .75, .75*g.uniform(.7, 1.2), .5)
        for t, (tr, rr) in enumerate(((.26, 2.25), (.31, 2.15))) if not s > 0 else ((0, (.20, 2.35)),): Q = spline(np.array(L[0][0], float), 100); m = int(tr*100); e = Q[m+1]-Q[m]; S.ring(H.P(Q[m]), (e[0], e[1], -e[2]), rr/100, .0042, .001, tag=2)
    if not zorn or seite >= 0:                                                                      # der alte Bruch rechts
        pass
    def fu(p): return .0014*nz(p, (30, 30, 30), 3, .55, 5)+.00075*nz(p, 110, 2, s=6)+.0010*np.clip(nz(p, 60, 2, s=8)-.25, 0, 1)*-3
    return Umbau(S, fu)

def krone(zorn=False):
    """Orgelpfeifen: links Bronze mit Jadekuppen, nach rechts hin versteinert. Marken: 2 Bronze, 5 Jade, 3 Sinter, 1 Gold"""
    S = Form(False); H = Satz(S, MS); g = np.random.RandomState(9); W = []
    for i, (a, b, r, v) in enumerate(pfeifen()):
        a, b = np.array(a), np.array(b); d = b-a; L = np.linalg.norm(d); d = d/L; k = g.uniform(.93, 1.04)
        if v < .5:
            if zorn and g.rand() < .3: k *= g.uniform(.35, .7)
            e = a+d*L*k; H.K([a, e-d*1.4], [r, r*.90], 0, tag=2, glatt=False); H.K([e-d*2.4, e-d*1.7, e+d*.3, e+d*1.5], [r*.70, r*.80, r*.62, .12], .1, tag=5)
            for q in (.18, .52, .80): c_ = a+d*L*k*q; S.zyl(H.P(c_), (d[0], d[1], -d[2]), (r+.20)/100, .0042, .0015, .0006, tag=1 if q == .80 else 2)
            S.zyl(H.P(e-d*1.5), (d[0], d[1], -d[2]), (r+.26)/100, .0034, .0012, .0003, tag=1); out = np.array([a[0], 0, a[2]+2.2]); out /= np.linalg.norm(out); c_ = a+d*L*k*.35+out*r; H.E(*c_, .52, 1.1, .52, .2, mode=1, tag=4)
        else:
            n = 9; t = np.linspace(0, 1, n); L *= k*g.uniform(.75, 1.05); q = a+d*(t[:, None]*L)+np.c_[g.normal(0, .16, n), 0*t, g.normal(0, .16, n)]; H.K(q, r*(1.45-.95*t**.8)*(1+.16*np.sin(t*17+i))*np.r_[np.ones(n-1), .35], 1.2, tag=3)
    # Reifen und Stirnkranz
    for y, rr, h in ((2.0, 8.9, 1.05), (4.6, 8.4, .5)):
        t = np.radians(np.linspace(-112, 58, 40)); H.K(np.c_[np.sin(t)*rr*1.05, y+1.2*np.cos(t), -2.2-np.cos(t)*rr*1.02], [h]*40, .1, form=4., flach=.42, tag=2, up=None, n=90)
    for a in np.linspace(-104, 44, 13): w = np.radians(a); H.E(np.sin(w)*9.25*1.05, 2.0+1.2*np.cos(w), -2.2-np.cos(w)*9.25*1.02, .55, .75, .55, .08, tag=5)
    for i in range(46):                                                                              # Sinterknollen rechts
        a = np.radians(g.uniform(35, 125)); r = g.uniform(.5, 1.7); y = g.uniform(-1.5, 9)*g.rand(); H.E(np.sin(a)*(7.7+g.normal(0, .8)), y+.6, -2.2-np.cos(a)*7.6+g.normal(0, .8), r, r*g.uniform(.5, 1.0), r, .9, tag=3)
    for i in range(12): a = np.radians(g.uniform(50, 130)); x, f = np.sin(a)*8.8, -2.2-np.cos(a)*8.6; L = g.uniform(1.5, 4.5); H.K([(x, 1.5, f), (x*1.02, -.5, f), (x*1.02, -.5-L, f)], [.75, .5, .10], .5, tag=3)
    def fu(p): return .0004*nz(p, 60, 3, s=3)+.0022*nz(p, 45, 4, .6, 7)*st(-.02, .05, p[:, 0])
    return Umbau(S, fu, m=lambda p, m: np.where((m == 2) & (nz(p, 30, 3, s=2)+p[:, 0]*9 > .55), 3, m))

def gesicht(zorn=False):
    """Verdorrter Kopf hinter der Maske samt Hals: Haut spannt über Knochen und Sehnen. Marken: 0 Haut, 1 Zahn, 4 Höhle"""
    S = Form(); G = Satz(S, MG); E, K = G.E, G.K
    E(0, 1.2, -1.2, 6.2, 9.0, 8.0); E(0, -3.6, 1.0, 4.4, 5.2, 5.6, 2.); E(0, -7.3, 4.4, 1.7, 1.1, 1.5, 1.4); K([(1.4, -7.4, 4.8), (3.6, -6.0, 2.6), (4.9, -3.6, -.6), (5.2, -.8, -2)], [.85, .75, .8, .7], .7); K([(1.9, -.4, 6.0), (3.6, -.7, 5.0), (5.2, -.2, 2.2), (5.7, .5, -.8)], [.75, .85, .65, .55], .7, form=1.6)
    K([(.4, 2.2, 6.8), (2.0, 2.7, 6.9), (3.9, 2.5, 5.6), (5.1, 1.3, 3.8)], [.7, .85, .75, .5], .7, form=1.7); E(2.55, .95, 7.1, 1.45, 1.15, 2.2, .5, mode=1, tag=4); E(3.7, -3.6, 4.6, 1.3, 2.0, 1.8, 1.0, mode=1)
    K([(0, 1.9, 6.9), (0, .4, 7.5), (0, -.6, 7.7)], [.45, .40, .42], .5); K([(.35, -.9, 7.8), (.62, -1.9, 7.3)], [.42, .36], .22, mode=1, tag=4)                      # Nase eingefallen
    S.auf(); E(0, -4.3, 6.6, 2.7, .95, 3.0, tag=4); S.zu(.003, 1); 
    for i, x in enumerate((.30, .88, 1.42, 1.9)): K([(x, -3.2, 6.3-.28*x*x), (x, -4.35-.1*(i % 2), 6.45-.28*x*x)], [.27, .20], .05, tag=1); K([(x, -5.5, 6.0-.28*x*x), (x, -4.6, 6.15-.28*x*x)], [.25, .19], .05, tag=1)
    for a, b in ((-2.2, 1.0), (-1.1, 1.6), (.0, 1.9)): K([(1.8+b*.4, a, 5.9), (2.9+b*.4, a-2.0, 4.6), (2.7+b*.3, a-4.6, 4.2)], [.20, .30, .2], .35, form=1.5)
    # Hals: Sehnenstränge, Kehlkopf, Schlüsselbeine ahnt man
    S.kurve([(0, 1.62, -.012), (0, 1.55, .012), (0, 1.47, .036)], [.042, .037, .056], .02, sp=False); S.kurve([G.P(4.4, -3.5, -2.5), (.030, 1.575, -.012), (.020, 1.52, -.008), (.012, 1.475, -.016)], [.009, .0085, .008, .007], .010); S.kurve([(.010, 1.60, -.050), (.011, 1.54, -.024), (.012, 1.485, -.012)], [.007, .007, .006], .009); S.kurve([(.042, 1.60, .012), (.046, 1.54, .030), (.075, 1.49, .045)], [.010, .010, .012], .014); S.ell((0, 1.566, -.034), (.008, .012, .010), .012, sp=False)
    for i in range(5): S.ring((0, 1.555-.014*i, -.002+.007*i), (0, 1, .45), .0385+.001*i, .0016, .004, mode=1, sp=False)
    S.ell((0, 1.42, .05), (.12, .06, .085), .03)
    return Umbau(S, lambda p: .0007*nz(p, (70, 130, 70), 3, .6, 3)+.0010*np.abs(nz(p, (38, 70, 38), 3, .55, 4))-.0006)

if __name__ == '__main__':
    import time; D = os.path.join(ROOT, 'cache', 'bilder'); w = sys.argv[1]; h = float(sys.argv[2]) if len(sys.argv) > 2 else .001; zo = 'zorn' in sys.argv; Ps = []; o = 0
    FK = {'maske': [(.32, .46, .36), (.75, .52, .20), (0, 0, 0), (.32, .46, .36), (.03, .03, .03), (.3, .5, .4), (0, 0, 0), (.85, .60, .22)], 'schaedel': [(.62, .56, .44), (.70, .62, .45), (.40, .27, .13), (.5, .4, .3), (.10, .08, .06)], 'geweih': [(.50, .42, .30), (.75, .52, .20), (.40, .27, .13), (.2, .2, .2)], 'krone': [(.4, .3, .2), (.75, .52, .20), (.36, .26, .14), (.62, .60, .52), (.03, .03, .02), (.30, .50, .38)], 'gesicht': [(.40, .37, .31), (.6, .55, .42), (0, 0, 0), (0, 0, 0), (.05, .04, .03)]}
    for n in (['maske', 'schaedel', 'geweih', 'krone', 'gesicht'] if w == 'kopf' else [w]):
        t = time.time(); S = globals()[n](zorn=zo) if n in ('maske', 'geweih', 'krone', 'gesicht') else globals()[n](); P, N, T = netz(S, *KASTEN_KOPF[n], h*(2 if n == 'geweih' else 1)); C = np.array(FK[n], F)[S.marke(P)]; Ps.append((P, N, T+o, C)); o += len(P); print(n, len(T), '%.1f s' % (time.time()-t), flush=True)
    P, N, T, C = [np.concatenate(x) for x in zip(*Ps)]; m = (P.max(0)+P.min(0))/2 if w != 'kopf' else V(0, 1.72, -.05); d = np.ptp(P, 0).max()*2.5 if w != 'kopf' else 1.0
    n = []
    for i, x in enumerate(((0, .02, -1), (.62, .10, -.78), (-1, .05, -.12), (-.5, -.35, -.8))): n.append(D+'/k_%d.png' % i); zeig(P, N, T, n[-1], m+V(*x)*d, m, 24, 700, 800, C, 14)
    blatt(n, D+'/k_%s.png' % w)
