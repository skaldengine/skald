"""Oruns Rüstung: Brustplatte mit Quellringen, die Dachtraufen der linken Schulter, rechts der Wurzelstock, dazu Gürtel, Spangen, Glocken, Wirbelkette.
Einzelansicht: python art/orun_ruestung.py brust|traufen|wurzeln|schnalle|spange|wirbel|glocke [Raster]"""
from orun_werk import *
from orun_kopf import Umbau
from held_ruestung import wolke
MB = V(0, 1.335, 0)                           # Mitte der Quellringe auf der Brust
def huelle(aussen=.020):
    S = Form(False); S.rumpf(PROF, aussen); S.ell((0, 1.325, -.030), (.128, .112, .072+aussen), .05); S.ell((0, 1.36, .115), (.105, .11, .055+aussen), .05); return S
def rand(S, m, nach=0.):
    """Zuschnitt der Platte: Hals, Arme, geschweifte Unterkante. m rückt den Schnitt nach innen"""
    S.auf(); S.ell((0, 1.545, -.045), (.092+m, .118+m, .20+m)); S.zu(.004, 1); [S.kurve([V(s, 1, 1)*(R.A-V(.020, .030, 0)), V(s, 1, 1)*(R.A+R.d*.3)], [.068+m, .125+m], .004, mode=1, glatt=False) for s in (-1, 1)]; S.ebene((0, 1.160+m, 0), (0, -1, 0), .004)
    for x, y, r in ((0, 1.128, .052), (-.105, 1.120, .055), (.105, 1.120, .055)): S.ell((x, y, -.1), (r+m, .055+m, .16), 0, mode=1)
    S.ebene((0, 1.452-m, 0), (0, 1, 0), .004)
def aufgerissen(S, d):
    """Von innen gesprengtes Loch quer über die Brust: gezackter Rand, Risse laufen ins Blech"""
    S.auf(); S.kurve([(-.065, 1.440, -.10), (-.020, 1.390, -.10), (.040, 1.325, -.10), (.090, 1.255, -.09), (.125, 1.185, -.07)], np.array([.022, .064, .086, .076, .040])+d, .01); g = np.random.RandomState(5)
    for a in np.linspace(0, 6.0, 13)+g.uniform(-.15, .15, 13): c = V(.030, 1.330, -.10); e = V(np.cos(a), np.sin(a)*1.05, 0); l = g.uniform(.105, .165); m = c+e*l*.72+g.normal(0, .006, 3); S.kurve([c+e*.05, m, c+e*l+g.normal(0, .010, 3)*[1, 1, 0]], [.024+d, .009+d, .0004], .003)
    S.auf(); S.quader((0, 1.3, .10), (.4, .4, .14)); S.zu(.0, 1); S.zu(.0015, 1)
def brust(zorn=False):
    """Marken: 2 Bronze, 1 Gold, 4 innen, 5 Jade, 6 Grünspan"""
    S = huelle(); B = S.stand(); w = lambda q, h=0.: B.von_vorn(np.asarray(q, float)/100+[0, MB[1]])+V(0, 0, -1)*np.broadcast_to(np.asarray(h, F), len(q))[:, None]/100; g = np.random.RandomState(4); kr = lambda r, a0=0, a1=360, n=44, e=1.: np.c_[np.cos(np.radians(np.linspace(a0, a1, n)))*r, np.sin(np.radians(np.linspace(a0, a1, n)))*r*e]
    # Quelle: Jadetropfen, Goldring, auslaufende Wellen; jede Welle verebbt an anderer Stelle
    S.kurve(w(kr(2.15)), .0040, .0008, tag=1, n=90, up=(.2, 0, -1)); S.ell(w([[0, 0]], .10)[0], (.0165, .0165, .0085), .0006, tag=5)
    for i, r in enumerate((3.3, 4.7, 6.3, 8.1, 10.2, 12.6)):
        for k in range(2): a0 = g.uniform(0, 60)+180*k; q = kr(r, a0, a0+g.uniform(120, 172), 40, .96); S.kurve(w(q, .02), np.r_[.0006, np.full(38, .0030-.00022*i), .0006], .0022, form=1.7, up=(.2, 0, -1), n=100, tag=2)
    for i, r in enumerate((4.0, 5.5, 7.2, 9.1, 11.4)): S.kurve(w(kr(r)), .002, amp=.0011, breit=.0022, n=110)
    # Bachlauf nach unten, Wellenschnecken am Saum und unter den Schlüsselbeinen
    for x0, a in ((-.9, .8), (0, 1.), (.9, .7)): t = np.linspace(0, 1, 14); S.kurve(w(np.c_[x0+.55*np.sin(t*7+x0*2)*a, -2.4-t*12.6], .03), np.r_[.0008, np.full(12, .0022), .0010], .0012, form=1.5, up=(0, 0, -1), tag=1)
    for q, gr, s, d in (((3.6, -12.6), 1.35, 1, .1), ((6.9, -13.2), 1.2, 1, .2), ((9.8, -12.4), 1.1, 1, .35), ((12.4, -10.6), .95, 1, .6), ((5.2, -9.9), .9, 1, .1), ((8.4, -10.0), .85, 1, .2), ((6.6, 8.6), 1.05, -1, .2), ((9.6, 8.2), .95, -1, -.2), ((3.9, 7.9), .8, -1, .3), ((11.9, 5.4), .85, -1, -.9), ((8.0, 5.7), .7, -1, 0)):
        for m in (-1, 1): n0 = len(S.o); wolke(S, lambda a, h=0., m=m: w(np.asarray(a)*[m, 1], h), q, .30*gr+.05, gr, s, d); S.o[n0:] = [o[:4]+((2,) if i % 2 else (1,))+o[5:] for i, o in enumerate(S.o[n0:])]
    # Rücken: Grat aus Wirbelplatten, zwei Bögen
    H = lambda q: B.treffer(np.c_[np.asarray(q, float)/100+[0, MB[1]], np.full(len(q), .5)], (0, 0, -1), 1.)
    for i in range(8): p = H([[0, 9.5-3.1*i]])[0]; S.quader(p+V(0, 0, .002), (.017-.0008*i, .0125, .006), .004, .003, rot('x', 12), tag=2); S.ell(p+V(0, 0, .009), (.004,)*3, .001, tag=1)
    for s in (-1, 1): [S.kurve(H([(2.6*s, 9-j*3), (6*s, 7.2-j*3.2), (10*s, 6.8-j*3.4), (13.6*s, 7.4-j*3.4)]), [.0034, .0040, .0036, .0010], .002, form=1.6, up=(0, 0, 1), tag=2) for j in range(6)]
    rand(S, 0); S.auf(); [S.quader((.18*s, 1.2, .030), (.06, .3, .003)) for s in (-1, 1)]; S.zu(.002, 1); S.rauh(.0005, 30, 3, 7); S.schale(.0055, .001)
    if zorn: aufgerissen(S, 0)
    # Goldener Randwulst
    N = Form(False); N.auf(); T = huelle(.0235); N.o += T.o; N.schale(.0085, .002); 
    if zorn: aufgerissen(N, .010)
    rand(N, -.0008); N.auf(); T = huelle(.03); N.o += T.o; rand(N, .0075); N.zu(.0012, 1); N.zu(.001, 0); S.o += [(o[0], o[1], o[2], o[3], 1, o[5], o[6]) for o in N.o]
    class Rost:
        """Rechts frisst sich der Grünspan durch: Narben, Löcher, ausgefressener Saum"""
        def f(s, p): n = nz(p, 24, 4, .58, 5); r = st(-.06, .14, p[:, 0]+.05*nz(p, 9, 2, s=8)); return r, r*(.0020*nz(p, 60, 4, .6, 9)+.0011*np.abs(nz(p, 130, 3, s=2)))+.0004*nz(p, 40, 3, s=1), (n-.62+.34*r)*.03*(r > .05)-(r <= .05)*1.
        def __call__(s, p):
            p = np.asarray(p, F); d = S(p); n = np.nonzero(np.abs(d) < .012)[0]
            if len(n): r, a, G = s.f(p[n]); d[n] = np.maximum(d[n]+a, G)
            return d
        def marke(s, p): m = S.marke(p); r, a, G = s.f(p); return np.where((m == 2) & (r+.55*nz(p, 26, 4, .6, 3) > .62), 6, np.where((m == 1) & (r+.5*nz(p, 26, 3, s=4) > .85), 6, np.where(m == 0, 2, m)))
    return Rost()

# ---------------------------------------------------------------- linke Schulter (rechts gebaut, wird gespiegelt)
TR = [(.066, 1.562, .165, .072, .100), (.098, 1.534, .200, .088, .122), (.132, 1.498, .215, .100, .140)]     # Ansatz x, y, Länge, halbe Breite innen und außen
def dach(j, a, t):
    """Punkt auf der Dachfläche j: a quer −1..1, t vom First 0 bis zur Traufe 1. Die Traufe schwingt auf, die Ecken höher"""
    x0, y0, L, w0, w1 = TR[j]; a, t = np.broadcast_arrays(np.asarray(a, float), np.maximum(np.asarray(t, float), 0)); up = np.clip((t-.45)/.55, 0, 1)**2
    return np.stack([x0+L*t*(1+.06*np.abs(a)**3), y0-.020*t-.095*t*t+.066*up+.034*np.abs(a)**3*t**1.6-.046*a*a*(1-t), .038+a*(w0+(w1-w0)*t)], -1)
def dach_n(j, a, t): e = 1e-3; n = np.cross(dach(j, a+e, t)-dach(j, a-e, t), dach(j, a, t+e)-dach(j, a, t-e)); n /= np.linalg.norm(n, axis=-1)[..., None]; return n*np.sign(n[..., 1:2]+1e-9)
def traufen():
    """Drei geschobene Tempeldächer mit Ziegelreihen. Marken: 2 Bronze, 1 Gold, 5 Jade"""
    S = Form(False); g = np.random.RandomState(6); t = np.linspace(0, 1, 9)
    for j in range(3):
        n = 11+j*2; A = np.linspace(-.94, .94, n); br = (TR[j][3]+TR[j][4])/n
        for a in np.linspace(-.97, .97, n+4): P = dach(j, a, t)-dach_n(j, a, t)*.0030; S.kurve(P, br*np.linspace(.56, .82, 9), .002, up=dach_n(j, a, .5), flach=.17, form=2.4, tag=2, glatt=False)
        for a in A:
            tt = np.linspace(.03, 1.0, 9); P = dach(j, a, tt)+dach_n(j, a, tt)*(.0022+g.normal(0, .0004)); r = br*.25; S.kurve(P, [r*.9]+[r]*8, .0008, tag=2)
            for q in np.arange(.14, .97, .125): p, m = dach(j, a, q), dach_n(j, a, q); d = dach(j, a, q+.01)-p; S.ring(p+m*.0022, d, r*.98, .0011, .0006, tag=2)
            p = dach(j, a, 1.005); d = dach(j, a, 1.0)-dach(j, a, .97); d /= np.linalg.norm(d); p = p+dach_n(j, a, 1.)*.0022; S.zyl(p, d, r*1.35, .0030, .0010, .0004, tag=1); S.ell(p+d*.0030, (r*.6,)*3, .0008, tag=1)
        for a in (A[1:]+A[:-1])/2: p = dach(j, a, .995); m = dach_n(j, a, 1.); S.ell(p-m*.0065, (.0030, .0085, br*.27), .0015, tag=1)
        # First und Gratbalken mit aufgebogenen Enden
        a = np.linspace(-1, 1, 15); S.kurve(dach(j, a, .02)+dach_n(j, a, .02)*.004, .0085, .002, tag=2, form=2.8); S.kurve(dach(j, a, .02)+dach_n(j, a, .02)*.0125, .0038, .001, tag=1)
        for s in (-1, 1):
            q = dach(j, s*1., np.linspace(0, 1, 9))+V(0, .0035, 0); d = q[-1]-q[-2]; d /= np.linalg.norm(d); z = q[-1]; Q = np.r_[q, [z+d*.010+V(0, .004, s*.002), z+d*.018+V(0, .013, s*.003), z+d*.017+V(0, .023, s*.003), z+d*.009+V(0, .028, s*.002)]]; S.kurve(Q, np.r_[np.full(9, .0068), .0064, .0056, .0040, .0010], .0015, tag=1, form=2.6, n=60); S.ell(z+d*.010+V(0, .010, s*.010), (.0065,)*3, .001, tag=5); S.ring(z+d*.006-V(0, .010, 0), (0, 0, 1), .0062, .0014, .0008, tag=1)
        S.ell(dach(j, 0, .06)+V(-.005, .020, 0), (.012, .013, .012), .002, tag=5) if j == 0 else None
    # Tragende Schale darunter
    S.auf(); S.ell(SB+V(-.004, -.012, .0), (.094, .068, .096), tag=2); S.auf(); S.ell(SB+V(-.004, -.008, 0), (.089, .063, .091)); S.zu(0, 1); S.ebene(SB-V(0, .045, 0), (.2, -1, 0), .003); S.zu(.002)
    c = SB+V(-.004, -.012, 0)                                                          # Kuppel: Reifen, Rippen, Jadeknauf
    for q, d, m in ((.50, .0030, 1), (.72, .0022, 2), (.90, .0028, 1)): S.ring(c+V(0, .068*q, 0), (0, 1, 0), .095*np.sqrt(1-q*q), d, .0012, tag=m)
    for a in np.linspace(0, 2*np.pi, 15)[:-1]: q = np.radians(np.linspace(28, 66, 6)); S.kurve(c+np.stack([.095*np.cos(q)*np.cos(a), .069*np.sin(q), .096*np.cos(q)*np.sin(a)], 1), [.0030, .0034, .0032, .0030, .0026, .0020], .0012, tag=2)
    S.ell(c+V(0, .070, 0), (.017, .010, .017), .002, tag=5); S.ring(c+V(0, .068, 0), (0, 1, 0), .0185, .0026, .001, tag=1)
    S.rauh(.0007, 26, 3, 3); S.rauh(.0003, 90, 2, 4); return Umbau(S, lambda p: .0006*np.clip(nz(p, 70, 3, s=9)-.2, 0, 1), m=lambda p, m: np.where((m == 2) & (nz(p, 18, 4, .6, 3) > .30), 6, m))

# ---------------------------------------------------------------- rechte Seite: Wurzeln
def grund():
    """Fläche, auf der die Wurzeln kriechen"""
    S = huelle(.024); S.kurve([(0, 1.44, .04), (0, 1.62, -.005)], [.075, .050], .04); [S.kurve([R.A*V(s, 1, 1), R.E*V(s, 1, 1), R.W*V(s, 1, 1)], [.064, .044, .029], .03, glatt=False) for s in (1,)]; S.rumpf([q for q in PROF if q[0] < 1.16], .036, k=.03); return S
def kriechen(S0, p, d, L, r0, seed, tief=.30, zug=.10, wirr=.55, schritt=.009):
    """Viele Wurzeln auf einmal über die Fläche wachsen lassen: Startpunkte p, Richtungen d, Längen L, Dicken r0"""
    p = np.asarray(p, F).copy(); d = np.asarray(d, F).copy(); m = int(max(L)/schritt); g = np.random.RandomState(seed); W = []; ph = g.uniform(0, 100, (len(p), 1))
    for k in range(m):
        r = r0*(1-.90*np.minimum(k*schritt/L, 1)**1.3); e = np.eye(3, dtype=F)*.002; n = np.stack([S0(p+a)-S0(p-a) for a in e], 1); n /= np.linalg.norm(n, axis=1)[:, None].clip(1e-6); p = p-n*(S0(p)-r*tief)[:, None]; W.append(np.c_[p, r])
        q = np.c_[p*13+ph, ]; w = np.stack([nz(q+a*31., 1, 2, s=seed+a) for a in range(3)], 1); d = d+w*wirr*.55+V(0, -1, 0)*zug; d -= n*(d*n).sum(1)[:, None]; d /= np.linalg.norm(d, axis=1)[:, None].clip(1e-6); p = p+d*schritt
    W = np.stack(W, 1); return [W[i, :max(int(L[i]/schritt), 4)] for i in range(len(p))]
def wurzelwege(zorn=False):
    S0 = grund(); g = np.random.RandomState(21); O = SB+V(-.010, .055, .0); P, D, L, r = [], [], [], []
    ziele = [(-1, -.25, -.55, .34, .020), (-.8, -.7, -.7, .40, .022), (-.35, -1, -.6, .44, .021), (.1, -1, -.5, .46, .023), (.55, -.9, -.4, .52, .024), (.7, -.8, .1, .58, .026), (.6, -.8, .5, .50, .021), (.1, -1, .6, .46, .022), (-.4, -.8, .7, .44, .020), (-.9, -.3, .6, .36, .019), (-1, .3, .1, .24, .017), (-1, .1, -.3, .30, .016), (.3, -1, -.7, .36, .015), (.8, -.6, -.4, .40, .015), (-.7, -.9, .4, .40, .015), (-.2, -1, -.8, .52, .014), (.45, -1, .3, .40, .014), (-.6, -.5, -.9, .46, .013)]
    for x, y, z, l, q in ziele: d = V(x, y, z); d = d/np.linalg.norm(d); P.append(O+d*.055+V(0, .02, 0)); D.append(d); L.append(l*g.uniform(.85, 1.15)); r.append(q*.80)
    H = kriechen(S0, P, D, np.array(L), np.array(r), 3); out = list(H)
    for tiefe, (anz, fl, fr) in enumerate(((3, .55, .62), (2, .55, .60))):
        P, D, L, r = [], [], [], []
        for w in (H if tiefe == 0 else N):
            for _ in range(anz): i = int(g.uniform(.15, .75)*len(w)); i = min(i, len(w)-2); t = w[i+1, :3]-w[i, :3]; t /= np.linalg.norm(t)+1e-9; s = g.normal(0, 1, 3); d = t+.9*(s-t*(s@t))/np.linalg.norm(s); P.append(w[i, :3]); D.append(d/np.linalg.norm(d)); L.append(max(len(w)*.009*fl*g.uniform(.5, 1.2), .05)); r.append(w[i, 3]*fr)
        N = kriechen(S0, P, D, np.array(L), np.array(r), 5+tiefe, .25, .12, .8); out += N
    return out
def wurzeln(zorn=False):
    """Wurzelstock und kriechende Wurzeln. Marken: 0 Holz, 3 Sinter, 8 Stein, 9 Moos, 7 Bruchholz"""
    S = Form(False); g = np.random.RandomState(8); O = SB+V(.004, .030, .0)
    S.ell(O, (.082, .070, .086), .02); S.ell(O+V(-.07, .040, .02), (.060, .042, .060), .03); S.ell(O+V(.055, -.03, 0), (.055, .062, .070), .03)
    for w in wurzelwege(zorn): S.kurve(w[:, :3], w[:, 3], .0055, glatt=False)
    # Knorrige Äste: je drei bis vier verdrehte Stränge, gegabelt, an den Enden abgebrochen und gesplittert
    AST = [([(-.01, .02, .03), (.030, .085, .055), (.012, .150, .040), (.050, .205, .010), (.036, .262, -.012)], [.040, .031, .025, .019, .012]), ([(.022, .118, .046), (.075, .150, .080), (.080, .200, .110), (.112, .232, .120)], [.018, .014, .010, .006]), ([(.05, .0, -.02), (.115, .040, -.050), (.150, .086, -.030), (.212, .110, -.035), (.235, .168, -.010)], [.038, .028, .022, .016, .010]), ([(.150, .086, -.030), (.170, .125, -.075), (.215, .150, -.098)], [.015, .011, .006]),
           ([(-.05, .03, .04), (-.050, .085, .100), (-.088, .125, .118), (-.092, .180, .135)], [.028, .021, .015, .008]), ([(.055, -.02, .03), (.120, -.015, .065), (.172, .022, .055), (.215, .010, .080), (.262, .040, .092)], [.030, .022, .017, .012, .006]), ([(.172, .022, .055), (.205, .060, .040), (.250, .078, .050)], [.012, .009, .005]), ([(.02, .05, -.05), (.040, .105, -.095), (.018, .140, -.120)], [.022, .015, .008])]
    for nr, (p, r) in enumerate(AST):
        n = 34; q = spline(np.c_[O+np.array(p), r], n); t = np.linspace(0, 1, n); q[:, :3] += np.stack([nz(np.c_[t*4.5, 0*t+nr*7.3, 0*t], 1, 3, s=k+4) for k in range(3)], 1)*.020*np.sin(np.pi*t)[:, None]; T_ = np.gradient(q[:, :3], axis=0); T_ /= np.linalg.norm(T_, axis=1)[:, None]; u = np.cross(T_, V(.3, .2, .9)); u /= np.linalg.norm(u, axis=1)[:, None]; v = np.cross(T_, u); m_ = 4 if r[0] > .025 else 3
        for k in range(m_): a = k/m_*6.28+t*(4.2 if nr % 2 else -3.6)+.5*nz(np.c_[t*4, 0*t+k, 0*t+nr], 1, 2, s=3); S.kurve(q[:, :3]+(u*np.cos(a)[:, None]+v*np.sin(a)[:, None])*q[:, 3:]*.55, q[:, 3]*(.58+.20*nz(np.c_[t*6, 0*t+k*3, 0*t+nr], 1, 2, s=9)), .004, glatt=False)
        d, e = T_[-1], q[-1, :3]; rr = q[-1, 3]
        for k in range(6): a = k/6*6.28+g.uniform(-.3, .3); c = e+(u[-1]*np.cos(a)+v[-1]*np.sin(a))*rr*.6; h = g.uniform(.008, .034)*(rr/.012)**.5; S.kurve([c-d*.012, c+d*h*.5, c+d*h+g.normal(0, .002, 3)], [rr*.46, rr*.30, .0005], .002, tag=7, form=1.5)
        for i in (8, 15, 22): a = g.uniform(0, 6.28); d = (u[i]*np.cos(a)+v[i]*np.sin(a))*.8+T_[i]*.5; c = q[i, :3]; S.kurve([c, c+d*q[i, 3]*1.5, c+d*q[i, 3]*g.uniform(1.9, 3.4)], [q[i, 3]*.55, q[i, 3]*.38, q[i, 3]*.18], .006, glatt=False)
    # Bachkiesel, von den Wurzeln umschlossen
    T = S.stand()
    for x, y, z, r in ((.030, .035, -.062, .030), (.075, .000, -.050, .020), (-.070, .030, -.050, .017), (.045, -.045, -.085, .015), (-.02, .045, .085, .026), (.085, -.02, .065, .018), (-.02, -.09, -.095, .013)): c = O+V(x, y, z); e = V(x, y+.02, z); e /= np.linalg.norm(e); c = T.treffer((c+e*.10)[None].astype(F), (-e)[None].astype(F), .3)[0]; S.ell(c-e*r*.42, (r*g.uniform(.9, 1.4), r*g.uniform(.55, .7), r*g.uniform(.9, 1.2)), .004, rot('y', g.uniform(0, 180))@rot('z', g.uniform(-30, 30)), tag=8)
    # Sinter: Kruste am Oberarm, Zapfen
    for i in range(20): t = g.uniform(.03, .30); a = g.uniform(-2.4, 2.4); D = o_*np.cos(a)+V(0, 0, -1)*np.sin(a); r = g.uniform(.008, .020); S.ell(R.A+R.d*t+D*(.054-.05*t), (r, r*1.3, r), .022, tag=3)
    for i in range(15): t = g.uniform(.05, .34); a = g.uniform(-1, 1); p = R.A+R.d*t+R.inw*(.040-.03*t)*1.1+V(0, 0, .035*a); l = g.uniform(.022, .085)*(1-.5*abs(a)); S.kurve([p+V(0, .015, 0), p-V(0, l*.35, 0), p-V(0, l, 0)], [.011, .0055, .0013], .008, tag=3)
    def fu(p):
        q = p+.020*np.stack([nz(p, 9, 2, s=k) for k in range(3)], 1); rinde = np.abs(nz(q, (95, 26, 95), 4, .6, 5)); m = S.marke(p); h = m == 0; return np.where(h | (m == 7), .0032*rinde-.0010+.0015*nz(p, 28, 2, s=2)-.0035*moos(p)*h, np.where(m == 3, .0022*nz(p, 60, 4, .6, 7), .0006*nz(p, 50, 3, s=6)))
    def moos(p): return st(.02, .34, nz(p, 15, 4, .58, 12)+.10+.9*(p[:, 1]-1.42)*1.2)
    def m(p, k): e = V(0, .004, 0); o = (S(p+e)-S(p-e))/.008; return np.where((k == 0) & (moos(p) > .5) & (o > -.10+.45*nz(p, 30, 2, s=3)), 9, k)
    return Umbau(S, fu, .012, m)

# ---------------------------------------------------------------- Kleinteile
def gurt_f(th, y, off):
    y = np.broadcast_to(y, np.shape(th)); p = np.array(PROF); a, b, z = [np.interp(y, p[:, 0], p[:, k])+(off if k < 3 else 0) for k in (1, 2, 3)]; s, c_ = np.sin(th), np.cos(th); k = (np.abs(s)**2.3+np.abs(c_)**2.3)**(-1/2.3); return np.stack([s*k*a, y, -c_*k*b+z], -1)
def schnalle():
    """Gürtelscheibe: durchbrochener Jadering in Bronze, zwei Fische des Quellwassers. Marken 2 Bronze, 1 Gold, 5 Jade"""
    S = Form(False); r = lambda R_, n=40: np.c_[np.cos(np.linspace(0, 2*np.pi, n))*R_, np.sin(np.linspace(0, 2*np.pi, n))*R_, np.zeros(n)]
    S.zyl((0, 0, 0), (0, 0, 1), .046, .0045, .0015, tag=2); S.ring((0, 0, .003), (0, 0, 1), .046, .0055, .001, tag=1); S.ring((0, 0, .0035), (0, 0, 1), .028, .0105, .0006, tag=5, sq=(1, 1)); S.ell((0, 0, .0045), (.0105, .0105, .0065), .0004, tag=1); S.ring((0, 0, .0045), (0, 0, 1), .0135, .0018, .0004, tag=1)
    for i in range(18): a = i/18*2*np.pi; S.ell((np.cos(a)*.0395, np.sin(a)*.0395, .0055), (.0026,)*3, .0003, tag=1); S.kurve([(np.cos(a+b)*(.022+.013*b), np.sin(a+b)*(.022+.013*b), .013) for b in np.linspace(0, .9, 6)], .001, amp=.0010, breit=.0011)
    for s in (-1, 1): S.kurve([(s*.044, .012, 0), (s*.058, .018, .0), (s*.068, .008, .0), (s*.064, -.006, 0), (s*.054, -.004, 0)], [.0075, .0065, .0055, .0045, .0015], .003, tag=2, form=1.7); S.kurve([(s*.044, -.012, 0), (s*.056, -.020, .0), (s*.066, -.022, .0)], [.006, .0048, .001], .003, tag=2, form=1.7)
    S.rauh(.0004, 60, 3, 3); return S
def spange():
    """Unterarmschiene links: Bronzemanschette mit Jadebändern und Wellen"""
    S = Form(False); q = lambda h: R.E+(R.W-R.E)*h; v = V(0, 0, -1); X = lambda h, w, r: q(h)+(o_*np.cos(w)+v*np.sin(w))*r
    S.kurve([q(.22), q(.5), q(.86)], [.0455, .0385, .0290], glatt=False, tag=2)
    for h, r, k in ((.235, .0465, 1), (.845, .0305, 1), (.29, .0440, 5), (.79, .0315, 5), (.335, .0445, 1), (.75, .0335, 1)): S.kurve([X(h, w, r-.001) for w in np.linspace(0, 2*np.pi, 26)], .0040 if k == 1 else .0052, .0006, tag=k, n=60)
    for i in range(3):
        for j in range(5): w0 = j*2*np.pi/5+i*.6; h0 = .43+.105*i; r = .0402-.0095*(h0-.43)/.3; s = spirale((0, 0), .36, .05, 90, 1.4, 16)[::-1]; S.kurve([X(h0+a*.13, w0+b, r) for a, b in np.r_[s, [[.25, .55], [.0, .95]]]], [.0010]+[.0021]*16+[.0006], .0006, tag=1, form=1.6)
    S.auf(); S.kurve([q(.1), q(.5), q(1.)], [.0445, .0355, .0225], glatt=False, tag=4); S.zu(.0008, 1); S.ebene(q(.225), -R.d, .001); S.ebene(q(.86), R.d, .001); S.rauh(.0005, 40, 3, 2); return Umbau(S, lambda p: .0003*nz(p, 120, 2), m=lambda p, m: np.where((m == 2) & (nz(p, 24, 4, .6, 3) > .28), 6, m))
def reif(P, d, r, t): S = Form(False); S.ring(P, d, r, t, tag=2); return S
def wirbel():
    """Wirbel als Gebetsperle, Loch entlang x"""
    S = Form(False); S.zyl((0, 0, 0), (1, 0, 0), .0125, .0085, .002, 0); S.ell((0, 0, 0), (.0060, .0145, .0145), .004); S.ell((.0095, 0, 0), (.0025, .0085, .0085), .001, mode=1); S.ell((-.0095, 0, 0), (.0025, .0085, .0085), .001, mode=1)
    S.kurve([(0, .006, .0), (-.001, .019, .002), (-.004, .029, .004)], [.0090, .0062, .0026], .005, form=1.7, flach=.6, up=(1, 0, 0)); [S.kurve([(0, .004, .008*s), (-.001, .009, .018*s), (-.004, .010, .026*s)], [.0050, .0036, .0028], .005, form=1.8) for s in (-1, 1)]; S.zyl((0, 0, 0), (1, 0, 0), .0028, .05, 0, .001, mode=1); S.zyl((0, .0118, 0), (1, 0, 0), .0024, .05, 0, .001, mode=1); S.rauh(.0008, 90, 3, 2); S.rauh(.0006, 240, 2, 3); return S
def glocke():
    """Kleine Bronzeglocke, Öse bei y = 0, hängt nach unten"""
    S = Form(False); S.auf(); S.kurve([(0, -.010, 0), (0, -.016, 0), (0, -.030, 0), (0, -.040, 0), (0, -.046, 0)], [.006, .0125, .0145, .0170, .0205], glatt=True); S.ebene((0, -.0465, 0), (0, -1, 0), .001); S.auf(); S.kurve([(0, -.018, 0), (0, -.030, 0), (0, -.060, 0)], [.0095, .0122, .0215]); S.zu(.0004, 1); S.zu()
    S.ring((0, -.004, 0), (0, 0, 1), .0042, .0014, .001); [S.ring((0, y, 0), (0, 1, 0), r, .0009, .0004) for y, r in ((-.022, .0136), (-.0385, .0168), (-.0445, .0200))]; [S.ell((np.cos(a)*.0142, -.028, np.sin(a)*.0142), (.0018,)*3, .0003) for a in np.linspace(0, 6.28, 9)[:-1]]; S.kurve([(0, -.012, 0), (0, -.050, 0)], .0011, glatt=False); S.ell((0, -.051, 0), (.0042,)*3, .0008); S.rauh(.0005, 80, 3, 2); return S
def scheibe():
    """Jadering an der Schnur, Ring in der xy-Ebene, hängt an y = 0"""
    S = Form(False); S.zyl((0, -.018, 0), (0, 0, 1), .0175, .0028, .0016); S.zyl((0, -.018, 0), (0, 0, 1), .0060, .02, 0, .0012, mode=1); [S.ring((0, -.018, s*.0029), (0, 0, 1), .0118, .0006, .0004, mode=1) for s in (-1, 1)]; S.ell((.0165, -.027, 0), (.0035, .003, .01), .001, mode=1); S.rauh(.0004, 90, 3); return S
KASTEN_R = {'brust': ((-.22, 1.12, -.20), (.22, 1.50, .24)), 'traufen': ((.03, 1.36, -.16), (.40, 1.66, .24)), 'wurzeln': ((-.22, .93, -.24), (.62, 1.86, .28)), 'schnalle': ((-.075, -.055, -.012), (.075, .055, .02)), 'spange': ((.30, .95, -.07), (.55, 1.24, .13)), 'wirbel': ((-.014, -.02, -.032), (.014, .036, .032)), 'glocke': ((-.024, -.058, -.024), (.024, .004, .024)), 'scheibe': ((-.02, -.038, -.006), (.02, .002, .006))}
FM = {0: (.24, .19, .14), 1: (.75, .52, .20), 2: (.34, .23, .12), 3: (.60, .57, .48), 4: (.04, .04, .03), 5: (.32, .52, .40), 6: (.22, .36, .29), 7: (.42, .32, .20), 8: (.38, .38, .36), 9: (.16, .24, .07)}
if __name__ == '__main__':
    import time; D = os.path.join(ROOT, 'cache', 'bilder'); w = sys.argv[1]; h = float(sys.argv[2]) if len(sys.argv) > 2 else .001; t = time.time(); S = globals()[w](); P, N, T = netz(S, *KASTEN_R[w], h); print(w, len(T), '%.1f s' % (time.time()-t)); C = np.array([FM[i] for i in range(10)], F)[S.marke(P)]; m = (P.max(0)+P.min(0))/2; d = np.ptp(P, 0).max()*2.4; n = []
    for i, x in enumerate(((0, .05, -1), (.75, .35, -.65), (1, .1, .1), (.3, .25, 1))): n.append(D+'/k_%d.png' % i); zeig(P, N, T, n[-1], m+V(*x)*d, m, 27, 700, 700, C, 14)
    blatt(n, D+'/k_%s.png' % w)
