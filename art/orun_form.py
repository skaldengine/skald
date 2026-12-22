"""Orun, Wächter der Quelle: Skelett, Grundmaße und der graue Entwurf (Umriss zuerst).
Vorne = −z, rechts = +x, Maße einer 1,80-m-Figur, im Spiel 2,45-fach. Links ist heil und feierlich, rechts überwuchert.
python art/orun_form.py entwurf [h]   → cache/bilder/entwurf.png"""
from held_form import *
from figure import Rig

class RigO(Rig):
    """Hager, lange Arme, der Kopf hängt nach vorn: die Ruhelage ist schon leicht gebeugt"""
    def __init__(s):
        super().__init__(sh=(.178, 1.470, .040), arm=(.325, .312), hip=.088, head=1.612, chest=1.27, neck=1.520)
        def setze(n, z): i = s.i[n]; q = s.b[i]; s.b[i] = (q[0], q[1], V(q[2][0], q[2][1], z))
        for n, z in (('spine', .014), ('chest', .048), ('neck', .030), ('head', -.030)): setze(n, z)
        s.end |= {'spine': s.p('chest'), 'chest': s.p('neck')-V(0, .02, 0), 'neck': s.p('head'), 'head': s.p('head')+V(0, .2, -.02)}
R = RigO()
o_ = -R.inw                                   # Außenseite des rechten Arms
# Rumpf: Höhe, halbe Breite, halbe Tiefe, Mitte z. Eingefallener Bauch, Buckel
PROF = [(.80, .122, .094, .0), (.90, .134, .100, .0), (.96, .130, .096, .002), (1.05, .110, .080, .008), (1.12, .103, .074, .014), (1.24, .134, .100, .034), (1.34, .152, .114, .046), (1.42, .148, .106, .052), (1.47, .112, .086, .048), (1.52, .058, .060, .030), (1.60, .046, .050, -.004)]
PROF = [tuple(q) for q in spline(PROF, 70)]
MG = V(0, 1.690, -.052)                       # Mitte des Gesichts
MS = V(0, 1.800, -.030)                       # Mitte des Drachenschädels
SB = R.A+V(.002, -.022, 0)                    # Schultermitte

class Satz:
    """Bauen in Zentimetern in einem gedrehten eigenen Rahmen: x rechts, y oben, f nach vorn. sc skaliert"""
    def __init__(s, S, M, D=None, sc=1.): s.S = S; s.M = np.asarray(M, float); s.D = np.eye(3) if D is None else np.asarray(D, float); s.sc = sc; s.basis = None
    def P(s, *q): q = np.asarray(q, float).reshape(-1, 3)*[.01, .01, -.01]*s.sc; r = s.M+q@s.D.T; return r if len(r) > 1 else r[0]
    def E(s, x, y, f, a, b, d, k=0., R=None, **kw): s.S.ell(s.P((x, y, f)), np.array([a, b, d])*s.sc/100, k*s.sc/100, s.D if R is None else s.D@R, **kw)
    def K(s, p, r, k=0., **kw): s.S.kurve(np.array([s.P(q) for q in p]), np.asarray(r, float)*s.sc/100, k*s.sc/100, **kw)
    def Q(s, x, y, f, a, b, d, r=0., k=0., R=None, **kw): s.S.quader(s.P((x, y, f)), np.array([a, b, d])*s.sc/100, r*s.sc/100, k*s.sc/100, s.D if R is None else s.D@R, **kw)
    def haft(s, p, heb=0., z=(0, 0, 0), glatt=0):
        """Punkte strahlenförmig von außen auf die bisherige Fläche legen und um heb anheben"""
        p = np.asarray(p, float); z = np.asarray(z, float); d = p-z; d /= np.linalg.norm(d, axis=1)[:, None]; o = z+d*30; W = np.array([s.P(q) for q in o]); Z = np.array([s.P(q) for q in z[None]]) if len(z.shape) else 0; R_ = (d*[1, 1, -1])@s.D.T; r = (s.basis or s.S).treffer(W.astype(F), (-R_).astype(F), .4*s.sc); t = np.linalg.norm(r-s.P(z), axis=1)*100/s.sc
        for _ in range(glatt): t = np.r_[t[:1], (t[:-2]+2*t[1:-1]+t[2:])/4, t[-1:]]
        return z+d*(t+np.broadcast_to(np.asarray(heb, float), len(p)))[:, None]

# ---------------------------------------------------------------- Geweih, Krone: Maße in cm um MS
GEWEIH_L = [([(-5.5, 3.5, -4), (-10, 7.5, -8), (-18, 14, -10), (-27, 23, -6), (-32, 34, 1), (-33, 46, 6), (-28.5, 57, 8)], [2.5, 2.2, 1.95, 1.75, 1.5, 1.1, .12]),
            ([(-8, 6, -6.5), (-12, 7.5, 1), (-14.5, 11.5, 8), (-14.5, 18, 12.5)], [1.6, 1.35, 1.0, .10]),
            ([(-16, 12.3, -9.6), (-22, 13.5, -2), (-27, 17.5, 6), (-28.5, 25, 11)], [1.6, 1.35, 1.0, .10]),
            ([(-25, 20.5, -7.2), (-34, 22, -9), (-42, 28, -9), (-45.5, 37, -5)], [1.5, 1.25, .95, .10]),
            ([(-31, 31, -1), (-40, 37, 1), (-44.5, 46, 4), (-44, 55, 5)], [1.35, 1.1, .85, .10]),
            ([(-33.1, 42, 4), (-25.5, 46, 10), (-21.5, 53, 13)], [1.1, .85, .10]),
            ([(-13, 10, -9.4), (-14, 17, -14), (-17, 25, -16.5)], [1.2, .95, .10])]
GEWEIH_R = [([(5.5, 3.5, -4), (11, 6.5, -9), (20, 8.0, -14), (30, 8.5, -16), (39, 13, -14), (45, 21, -9), (45.5, 29, -5)], [2.5, 2.25, 2.0, 1.75, 1.45, 1.05, .12]),
            ([(8.5, 5.4, -7), (14, 5.5, 1), (18.5, 8, 7), (19.5, 13, 10)], [1.6, 1.35, 1.05, .6]),
            ([(18, 7.8, -13), (22, 14, -12), (23, 20.5, -9)], [1.5, 1.3, 1.1]),                     # abgebrochen
            ([(29, 8.4, -16), (33, 15, -21), (34, 23, -23), (31, 30, -22)], [1.45, 1.2, .9, .10]),
            ([(36, 11, -15), (44, 9, -20), (51, 11.5, -21)], [1.25, .95, .10]),
            ([(24, 8.2, -15), (27, 3.5, -9), (31, 1.5, -3), (35.5, 3.5, 1)], [1.3, 1.05, .8, .10])]
def pfeifen():
    """Orgelpfeifen der Krone: (Fuß, Spitze, Radius, wie weit versteinert 0..1) in cm um MS"""
    out = []
    for reihe, (r0, n, h0, rr) in enumerate(((7.6, 13, 1., 1.32), (4.6, 7, 1.16, 1.42))):
        for a in np.linspace(-98, 98, n):
            w = np.radians(a); c_ = max(np.cos(w), 0); H = h0*(9.5+17.5*c_**1.3)*(1+.05*np.sin(a*3.1+reihe)); fx, ff = np.sin(w)*r0, -2.2-np.cos(w)*r0*.98; out.append(((fx, 1.5+1.2*c_, ff), (fx*1.34+.5*np.sin(w), 1.5+H, ff*1.22-2.2-H*.10), rr*(.80+.25*c_), st(12, 62, a)))
    return out

def entwurf():
    """Alles als einfache Massen, nur für Umriss und Verhältnisse. Marken = Farben der Vorschau"""
    S = Form(False)
    # Körper, Arme, Hände
    S.rumpf(PROF, .012, tag=2)
    for s in (-1, 1):
        x = V(s, 1, 1); f = V(0, 0, -1)
        S.kurve([R.A*x, R.E*x, R.W*x], [.046, .037, .022], .01, tag=3, glatt=False); S.ell((R.W+R.d*.06)*x, (.032, .05, .045), .01, tag=3); [S.kurve([(R.W+R.d*.085+V(0, 0, z))*x, (R.W+R.d*.15+V(0, 0, z*1.1)-o_*.02)*x], [.009, .006], .004, tag=3) for z in (-.03, -.01, .01, .03)]
        S.kurve([R.H*x, R.N*x, R.F*x], [.075, .050, .032], .01, tag=3, glatt=False); S.kurve([R.F*x, R.T*x+V(0, 0, -.06)], [.03, .02], .02, tag=3)
    S.kurve([(0, 1.45, .05), (0, 1.55, .02), (0, 1.62, -.03)], [.075, .050, .046], .03, tag=3)
    # Kopf, Maske, Schädel
    G = Satz(S, MG); G.E(0, .6, -.5, 7.0, 10.0, 8.6, tag=1); G.E(0, -4.6, 2.2, 5.0, 5.4, 6.0, 2., tag=1)
    D = rot('x', -9); H = Satz(S, MS, D); H.E(0, 1.5, -2, 6.4, 4.6, 7.4, 1, tag=5); H.K([(0, 2, 3), (0, 1.6, 12), (0, .6, 21), (0, -.4, 24)], [5.2, 3.6, 2.7, 2.2], 1.5, tag=5); H.K([(3.6, -.5, 6), (6.8, -.8, 0), (6, -.5, -6)], [1.2, 1.1, .9], .6, tag=5); H.K([(-3.6, -.5, 6), (-6.8, -.8, 0), (-6, -.5, -6)], [1.2, 1.1, .9], .6, tag=5)
    for L in (GEWEIH_L, GEWEIH_R):
        for p, r in L: Satz(S, MS).K(p, r, .8, tag=5)
    for a, b, r, v in pfeifen(): Satz(S, MS).K([a, b], [r, r*.85], .1, tag=6, glatt=False)
    # Haar und Bart
    S.kurve([(0, 1.60, -.12), (0, 1.50, -.165), (0, 1.34, -.175), (0, 1.12, -.165), (.01, .96, -.17)], [.045, .058, .055, .038, .008], .02, tag=4, flach=.55, up=(0, 0, -1)); S.kurve([(0, 1.72, .07), (0, 1.55, .15), (0, 1.35, .19), (0, 1.05, .20), (-.02, .85, .21)], [.07, .09, .10, .075, .02], .02, tag=4, flach=.45, up=(0, 0, 1))
    # linke Schulter: aufgebogene Dachtraufen; rechts: Wurzelstock mit abgebrochenen Ästen
    B = SB*V(-1, 1, 1); S.ell(B+V(0, .005, 0), (.10, .10, .098), .01, tag=6)
    for p, r in (([(-.07, 1.565, .035), (-.17, 1.605, .035), (-.27, 1.620, .03), (-.345, 1.665, .02), (-.378, 1.735, .01)], [.07, .098, .092, .058, .004]), ([(-.12, 1.535, .035), (-.23, 1.560, .035), (-.33, 1.555, .03), (-.41, 1.590, .02), (-.448, 1.650, .01)], [.07, .108, .098, .060, .004]), ([(-.15, 1.49, .035), (-.26, 1.500, .035), (-.35, 1.475, .03), (-.43, 1.490, .02), (-.476, 1.540, .01)], [.07, .108, .096, .056, .004])): S.kurve(p, r, .003, tag=6, flach=.13, up=(-.3, 1, 0), form=2.)
    S.ell(SB+V(.02, .035, .0), (.115, .098, .115), .03, tag=7); S.ell(V(.08, 1.545, .06), (.09, .06, .10), .03, tag=7)
    for p, r in (([(.17, 1.52, .03), (.24, 1.62, .05), (.27, 1.73, .03), (.335, 1.80, .02)], [.050, .036, .026, .012]), ([(.24, 1.52, .0), (.34, 1.60, -.02), (.40, 1.69, .0), (.415, 1.77, .03)], [.042, .030, .020, .010]), ([(.27, 1.62, .04), (.23, 1.72, .10), (.22, 1.80, .13)], [.024, .018, .010]), ([(.26, 1.47, .0), (.37, 1.49, .02), (.46, 1.55, .0), (.52, 1.55, .02)], [.040, .030, .018, .006]), ([(.12, 1.54, .10), (.16, 1.66, .16), (.13, 1.74, .19)], [.034, .024, .012]), (list((R.A+R.d*t+o_*(.045+.01*np.sin(t*40))+V(0, 0, .02*np.cos(t*30)) for t in (0, .1, .2, .3, .42, .55))), [.05, .045, .038, .034, .026, .010])): S.kurve(p, r, .02, tag=7)
    # Brust, Gürtel, Tasche
    S.rumpf([q for q in PROF if 1.17 < q[0] < 1.46], .030, tag=6, k=.01); S.rumpf([q for q in PROF if .93 < q[0] < 1.12], .034, tag=6, k=.01)
    # Roben: Untergewand, Obergewand mit Schleppe, Umhangbahnen
    S.kurve([(0, 1.0, .0), (0, .75, .01), (0, .40, .035), (0, .06, .07)], [.145, .20, .27, .33], .02, tag=0, flach=.86, up=(0, 0, 1), glatt=False); S.kurve([(0, .6, .16), (0, .3, .27), (0, .05, .42)], [.18, .25, .30], .06, tag=0, flach=.5, up=(0, 0, 1))
    for i, x in enumerate(np.linspace(-.30, .30, 6)): S.kurve([(x*.7, 1.47, .13), (x*.95, 1.2, .20), (x*1.15, .8, .27+.02*(i % 2)), (x*1.35, .22+.12*((i*7) % 3), .38)], [.045, .055, .058, .012], .01, tag=0, flach=.18, up=(x, 0, 1))
    for s in (-1, 1): x = V(s, 1, 1); q = (R.E+R.d*.06)*x; S.kurve([q, q+V(s*.0, -.16, .03), q+V(-s*.02, -.38, .05)], [.06, .085, .02], .01, tag=0, flach=.35, up=(0, 0, 1))
    S.ebene((0, .004, 0), (0, -1, 0)); return S

def drei(P, N, T, C, datei, ab=(16.3, 4.1, 1.7), hoehe=(1.15, 1.15, 1.35), fov=(9, 34, 46), richt=(0, 0, -1), B=640, H=900):
    """Blick aus drei Entfernungen (in Figurmaßen: 40 m, 10 m, 4 m im Spiel)"""
    n = []
    for i, (a, y, f) in enumerate(zip(ab, hoehe, fov)): d = V(*richt); d = d/np.linalg.norm(d); n.append(datei+'_%d.png' % i); zeig(P, N, T, n[-1], tuple(V(0, .75, 0)+d*a), (0, y, 0), f, B, H, C, 8)
    blatt(n, datei+'.png')
def rundum(P, N, T, C, datei, a=5.2, y=1.2, fov=26, B=560, H=940, w=(0, 45, 90, 180, -45), ao=8, mitte=(0, 0), licht=(-.55, .75, -.6)):
    n = []
    for i, x in enumerate(w): d = V(np.sin(np.radians(x)), 0, -np.cos(np.radians(x))); n.append(datei+'_%d.png' % i); m = V(mitte[0], y, mitte[1]); zeig(P, N, T, n[-1], tuple(m+d*a+V(0, .1*a*.3, 0)), tuple(m), fov, B, H, C, ao, licht)
    blatt(n, datei+'.png')

if __name__ == '__main__':
    import time; D = os.path.join(ROOT, 'cache', 'bilder'); t = time.time(); h = float(sys.argv[2]) if len(sys.argv) > 2 else .005; S = entwurf(); P, N, T = netz(S, (-.62, 0, -.42), (.62, 2.5, .82), h, .0002); print(len(T), time.time()-t)
    FB = np.array([(.10, .12, .11), (.35, .50, .40), (.18, .17, .15), (.40, .40, .38), (.62, .60, .55), (.62, .56, .44), (.36, .26, .13), (.22, .18, .13)], F); C = FB[S.marke(P)]
    rundum(P, N, T, C, D+'/e_rund'); drei(P, N, T, np.full_like(C, .015), D+'/e_fern'); print(time.time()-t)
