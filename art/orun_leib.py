"""Oruns Körper: sehnige Unterarme und Hände mit langen Nägeln, Füße, für die zweite Stufe der offene Brustkorb und der Klauenarm.
Rechts gebaut; die linke Hand ist eine eigene, offene Hand und wird gespiegelt. python art/orun_leib.py hand_r|hand_l|fuss|klaue|rumpf [Raster]"""
from orun_werk import *
from orun_kopf import Umbau, knochenrisse
from held_form import _schuppe
MH = np.stack([R.d, o_, V(0, 0, 1)], 1)
def Ph(x, u, z): return R.W+R.d*x+o_*u+V(0, 0, z)
KN = (float((R.K-R.W)@R.d), float((R.K-R.W)@o_))                       # Drehpunkt der Finger in (längs, außen)
def auf(q, g):
    """Fingerpunkte (längs, außen, z) um den Fingerknochen zurückdrehen: geschlossen erst bei grip = g"""
    a = (g-.35)*1.2; c_, s_ = np.cos(a), np.sin(a); x, u = q[0]-KN[0], q[1]-KN[1]; return (KN[0]+x*c_-u*s_, KN[1]+x*s_+u*c_, q[2])
def haut(seed=1, tief=1.):
    """Runzeln quer zur Achse des Arms, Poren, Altersknoten"""
    def f(p): x = (p-R.W)@R.d; q = np.stack([x*1.0, (p-R.W)@o_*.55, p[:, 2]*.55], 1); return tief*(.00042*np.abs(nz(q, 120, 3, .55, seed))+.00030*nz(p, 210, 2, s=seed+3)+.0006*nz(p, 45, 3, s=seed+5)-.0003)
    return f
def nagel(S, p0, p1, oben, r, L, k=.0006, tag=1, kr=.35, form=2.):
    """Langer Nagel: aus dem letzten Glied heraus, nach unten gebogen, vorn spitz"""
    d = p1-p0; d /= np.linalg.norm(d); n = oben-d*(oben@d); n /= np.linalg.norm(n); t = np.linspace(0, 1, 7); w = np.array([p1-d*r*1.3+n*r*.42+d*L*a+n*(L*.06*np.sin(a*3)-L*kr*a*a) for a in t]); S.kurve(w, np.array([.72, .80, .78, .70, .56, .36, .05])*r, k, tag=tag, flach=.42, up=n, form=form)

def ader(S, W, D, r, weit=.12, k=.0022, heb=.0002, **kw):
    """Strang auf die Haut legen; Punkte, deren Strahl vorbeigeht, fallen weg"""
    D = np.broadcast_to(np.asarray(D, F), W.shape); q = S.treffer(W, D, weit); t = np.linalg.norm(q-W, axis=1); g = t < weit-.002; g &= np.abs(t-np.median(t[g]) if g.any() else 0) < .03
    if g.sum() > 3: q = q[g]-D[g]*heb; S.kurve(q, np.r_[r*.45, np.full(len(q)-2, r), r*.4], k, **kw)
def _arm(S, unten=.0, dick=1.):
    """Oberarm bis Handgelenk: Haut über Knochen und Sehnen"""
    A, E, W = R.A, R.E, R.W; q = lambda h: E+(W-E)*h; v = V(0, 0, -1); X = lambda h, w, r: q(h)+(o_*np.cos(np.radians(w))+v*np.sin(np.radians(w)))*r
    S.kurve([A+R.d*.03, A+R.d*.12, A+R.d*.22, E], np.array([.040, .036, .030, .027])*dick, .01, glatt=False); S.kurve([A+R.d*.08+v*.014, A+R.d*.16+v*.021, A+R.d*.27+v*.012], np.array([.014, .021, .010])*dick, .018); S.kurve([A+R.d*.06-v*.012, A+R.d*.17-v*.016, E-v*.010+o_*.008], np.array([.016, .018, .009])*dick, .016)
    S.ell(E+o_*.012-v*.006, (.019, .021, .019), .016); S.ell(E-o_*.012-v*.016, (.012,)*3, .014)                                     # Ellbogenhöcker
    S.kurve([q(0), q(.18), q(.42), q(.72), q(1)], np.array([.027, .031, .026, .0195, .0185])*dick, .012)
    for w, r0, r1, a, b, rr in ((20, .020, .016, .02, .62, .0125), (68, .021, .014, .0, .55, .0135), (115, .019, .013, .05, .60, .0115), (-35, .020, .014, .05, .66, .0110), (-95, .018, .013, .04, .7, .0105), (180, .017, .012, .05, .75, .0095)): S.kurve([X(a, w, r0*.8), X(a+.14, w, r0), X((a+b)/2, w-4, (r0+r1)/2), X(b, w-8, r1*.85), X(.96, w-10, .0125)], [rr*.6, rr, rr*.85, rr*.42, .0026], .0075)
    for w, r in ((168, .0190), (192, .0192), (178, .0180)): S.kurve([X(.55, w, .017), X(.8, w, r-.002), X(1.02, w*.98, r-.002)], [.003, .0030, .0026], .003)      # Beugesehnen
    S.ell(X(.975, -70, .0145), (.0105,)*3, .010); S.ell(X(.96, 80, .014), (.0095,)*3, .010)
    g = np.random.RandomState(5)                                                                                              # Adern
    for w0, dw, a, b in ((40, 70, .12, .98), (100, -55, .3, .97), (-10, 60, .4, .97), (150, 25, .2, .9), (70, -30, .05, .7)):
        t = np.linspace(a, b, 14); w = w0+dw*(t-a)/(b-a)+14*np.sin(t*17+w0); P_ = np.array([X(h, x, .06) for h, x in zip(t, w)]); Z_ = np.array([q(h) for h in t]); D = Z_-P_; D /= np.linalg.norm(D, axis=1)[:, None]; ader(S, P_, D, .00185*g.uniform(.8, 1.2), .058)
def _handruecken(S, offen):
    FZ = (-.0325, -.0112, .0100, .0300); S.kurve([Ph(-.02, 0, 0), Ph(.012, .001, 0)], [.0185, .0195], .012); S.quader(Ph(.044, .0005, -.001), (.042, .0092, .0345), .0088, .014, MH)
    for i, z in enumerate(FZ): S.kurve([Ph(.004, .004, z*.42), Ph(.04, .0085, z*.80), Ph(.0805, .0105, z)], [.0068, .0062, .0078], .0075); S.ell(Ph(.0815, .0135, z), (.0088, .0084, .0086), .0075)
    for i, z in enumerate(FZ): S.kurve([Ph(-.012, .0165, z*.20), Ph(.022, .0185, z*.55), Ph(.058, .0185, z*.90), Ph(.079, .0215, z)], [.0021, .0023, .0021, .0014], .0032)
    S.ell(Ph(.020, -.007, .020), (.024, .010, .014), .012); S.ell(Ph(.024, -.008, -.020), (.026, .0125, .016), .012, MH)
    for a, b in ((-.026, .014), (.004, -.010), (.022, .006)): t = np.linspace(0, 1, 9); w = np.array([Ph(-.01+.082*x, .08, a+b*np.sin(x*4.5+a*90)+.004*np.sin(x*13)) for x in t]); ader(S, w, -o_, .0017)
    return FZ

def hand_r():
    """Rechte Hand, um den Schaft geschlossen. Marken: 0 Haut, 1 Nagel"""
    S = Form(False); _arm(S); FZ = _handruecken(S, False); G = .85; S.auf()
    for i, z in enumerate(FZ):
        s = (.98, 1.05, 1.0, .86)[i]; r = .0074*s; a = .0238+.0022*(i in (1, 2)); Q = [(.0815, .0115, z), (.088+a*1.10, -.016+a*.55, z*1.04), (.088+a*.80, -.020-a*.92, z*1.02), (.088-a*.45, -.020-a*1.12, z*.98)]; Q = [np.array(Ph(*auf(q, G))) for q in Q]; S.kurve(Q, [r*1.12, r*1.02, r*.92, r*.76], .0006, glatt=False)
        for q, f in zip(Q[1:3], (1.16, 1.08)): S.ell(q, (r*f,)*3, .005)
        for q in Q[1:3]: m = (Q[0]+Q[3])/2; d = q-m; d /= np.linalg.norm(d); [S.kurve([q+d*r*1.05-V(0, 0, r*.7)+np.cross(d, V(0, 0, 1))*x, q+d*r*1.25+np.cross(d, V(0, 0, 1))*x, q+d*r*1.05+V(0, 0, r*.7)+np.cross(d, V(0, 0, 1))*x], .0006, amp=-.0007*-1, breit=.0007) for x in (-.0032, 0, .0032)]
        nagel(S, Q[2], Q[3], (Q[3]-np.array(Ph(*auf((.088, -.020, z), G)))), r*.80, .024*s, kr=-.18)
    S.zu(.0045)
    T = [Ph(.006, -.004, -.024), Ph(.040, -.016, -.046), Ph(.068, -.034, -.048), Ph(.092, -.046, -.033)]; S.kurve(T, [.0125, .0098, .0088, .0070], .009, glatt=False); S.ell(T[1], (.0112,)*3, .005); S.ell(T[2], (.0102,)*3, .004); nagel(S, T[2], T[3], -o_-V(0, 0, .4), .0068, .022, kr=.1)
    return Umbau(S, haut(1))
def hand_l():
    """Offene linke Hand (rechts gebaut, wird gespiegelt): Finger lang, leicht gekrallt, Nägel wie Dornen"""
    S = Form(False); _arm(S); FZ = _handruecken(S, True); S.auf()
    for i, z in enumerate(FZ):
        s = (.95, 1.06, 1.02, .84)[i]; r = .0074*s; w = np.radians(np.array([(14, 34, 52), (9, 34, 56), (12, 40, 62), (18, 46, 66)][i])); L = np.array([.047, .033, .025])*s*1.12; q = np.array([.0815, .0115]); Q = [np.array(Ph(*q, z))]; sp = (-.15, -.03, .07, .20)[i]
        for a, l in zip(np.cumsum(np.r_[w[0], np.diff(w)]), L): q = q+l*np.array([np.cos(a), -np.sin(a)]); Q.append(np.array(Ph(q[0], q[1], z+sp*(q[0]-.08))))
        S.kurve(Q, [r*1.12, r*1.0, r*.90, r*.74], .0006, glatt=False)
        for q, f in zip(Q[1:3], (1.17, 1.10)): S.ell(q, (r*f,)*3, .005)
        nagel(S, Q[2], Q[3], o_*.8+R.d*.6, r*.80, .032*s, kr=.30)
    S.zu(.0045)
    T = [Ph(.006, -.004, -.024), Ph(.036, -.014, -.052), Ph(.066, -.026, -.068), Ph(.090, -.037, -.074)]; S.kurve(T, [.0125, .0098, .0088, .0068], .009, glatt=False); S.ell(T[1], (.0112,)*3, .005); S.ell(T[2], (.0102,)*3, .004); nagel(S, T[2], T[3], o_*.5-V(0, 0, 1), .0066, .026, kr=.25)
    return Umbau(S, haut(9))

def fuss():
    """Rechtes Bein mit Fuß, nackt, ausgezehrt: beim Ausfallschritt tritt es aus dem Gewand. Marken: 0 Haut, 1 Nagel"""
    S = Form(False); a_ = R.N-R.H; q_ = lambda t, x=0., z=0.: R.H+a_*t+V(x, 0, z); S.kurve([q_(.02), q_(.30), q_(.62), q_(.86), q_(1.)], [.062, .056, .042, .035, .034], .01, glatt=True)
    for x, z, r0 in ((.004, -.040, .020), (-.022, -.030, .017), (.030, -.026, .017), (-.020, .030, .018), (.022, .032, .018)): S.kurve([q_(.12, x, z), q_(.45, x*.95, z*.95), q_(.75, x*.75, z*.75), q_(.96, x*.60, z*.55)], [r0*.7, r0, r0*.72, r0*.35], .010)      # Muskelstränge am Schenkel
    S.kurve([q_(.93, 0, -.026), q_(1.06, 0, -.028)], [.010, .008], .012); S.kurve([q_(.80, -.020, .026), q_(1.10, -.022, .030)], [.006, .005], .008); S.kurve([q_(.80, .021, .026), q_(1.10, .022, .030)], [.006, .005], .008)
    x0 = R.F[0]; Z = lambda x, y, z: V(x0+x-(z+.02)*-.10, y, z)
    S.ell(R.N+V(0, 0, -.018), (.022, .030, .018), .024); S.kurve([R.N, R.N+(R.F-R.N)*.3+V(0, 0, .014), R.N+(R.F-R.N)*.7+V(0, 0, .004), Z(0, .10, .022)], [.032, .036, .024, .021], .014); S.kurve([R.N+V(-.004, -.03, -.022), R.N+(R.F-R.N)*.5+V(-.004, 0, -.018), Z(-.004, .11, .004)], [.010, .010, .008], .012, form=1.6)
    S.kurve([Z(0, .16, .042), Z(0, .10, .052), Z(0, .055, .058)], [.0065, .007, .012], .012); S.ell(Z(-.024, .088, .020), (.0085, .010, .010), .018); S.ell(Z(.024, .078, .024), (.0085, .010, .010), .018)
    S.ell(Z(0, .026, .050), (.024, .026, .028), .012); S.ell(Z(0, .052, -.012), (.026, .032, .048), .03); S.quader(Z(-.002, .017, -.078), (.036, .0125, .045), .012, .03)
    for i, x in enumerate((-.027, -.0115, .002, .0150, .0270)):
        ze = (-.158, -.156, -.146, -.134, -.118)[i]; r = (.0098, .0070, .0066, .0064, .0064)[i]; zk = ze+(.050, .046, .042, .038, .034)[i]; S.kurve([Z(x*.55, .052, -.015), Z(x*.85, .036, -.060), Z(x, .022, zk)], [.0075, .0068, r], .009); S.kurve([Z(x*.5, .070, -.004), Z(x*.8, .0475, -.050), Z(x, .031, zk+.004)], [.0022, .0024, .0014], .004)
        Q = [Z(x, .021, zk), Z(x*1.03, .0255, zk-(.024 if i else .020)), Z(x*1.05, .0125, ze)]; S.kurve(Q, [r*1.08, r*.98, r*.92], .0025, glatt=False); S.ell(Q[1], (r*1.18,)*3, .004); nagel(S, Q[1], Q[2], V(0, 1, .2), r*1.05, .015 if i else .019, kr=.30)
    S.ebene((0, .0015, 0), (0, -1, 0), .003); S.ebene(R.H-V(0, .06, 0), (0, 1, 0), .002)
    return Umbau(S, lambda p: .0005*np.abs(nz(p, (55, 120, 55), 3, .55, 3))+.0003*nz(p, 210, 2, s=4)+.0006*nz(p, 40, 3, s=6)-.0003)
def rippen(S, tag=0, r=(.0050, .0062, .0058, .0050), k=.006, off=.0, offen=None):
    """Rippenbögen auf der Rumpffläche: hinten hoch, vorn tief. offen(th, y) → 0..1 lässt sie weg"""
    p = np.array(PROF)
    def f(th, y, o): a, b, z = [np.interp(y, p[:, 0], p[:, q])+(o if q < 3 else 0) for q in (1, 2, 3)]; s, c_ = np.sin(th), np.cos(th); kk = (np.abs(s)**2.3+np.abs(c_)**2.3)**(-1/2.3); return np.stack([s*kk*a, y, -c_*kk*b+z], -1)
    for i in range(9):
        for s in (-1, 1):
            t = np.linspace(0, 1, 26); y0 = 1.445-.0265*i; th = np.pi*(1-t*.93)*1.; y = y0-.055*np.sin(np.clip(t*1.15, 0, 1)*np.pi*.5)-.012*i*t+.030*st(.72, 1, t)*(i > 3); th = np.maximum(th, .10+.05*max(i-4, 0)); q = f(th*s, y, off)
            if offen is not None: yield i, s, q, th*s, y; continue
            S.kurve(q, np.interp(t, np.linspace(0, 1, 4), r), k, tag=tag)
RISS_M = V(.030, 1.315, -.075)                # Mitte der aufgerissenen Brust
def rumpf_z():
    """Zweite Stufe: hagerer Oberkörper, Brust aufgerissen, darin glimmt es. Marken: 0 Haut, 1 Rippe, 2 Fleisch, 3 Glut, 4 Riss"""
    S = Form(False); S.rumpf(PROF, -.007); g = np.random.RandomState(3)
    for s in (-1, 1): x = V(s, 1, 1); S.kurve([R.A*x-V(.03*s, 0, 0), R.A*x+R.d*x*.05], [.060, .046], .05, glatt=False); S.kurve([V(.014*s, 1.462, -.030), V(.07*s, 1.476, -.036), V(.13*s, 1.497, -.004), V(.172*s, 1.502, .030)], [.0085, .0068, .0066, .0085], .012); S.kurve([V(.05*s, 1.46, .13), V(.085*s, 1.40, .155), V(.075*s, 1.31, .150)], [.012, .016, .008], .018); S.kurve([V(.05*s, 1.445, .135), V(.12*s, 1.475, .110), V(.172*s, 1.497, .055)], [.008, .009, .010], .014); S.kurve([V(.045*s, 1.435, -.058), V(.10*s, 1.42, -.056), V(.160*s, 1.45, -.012)], [.008, .012, .014], .034); S.kurve([V(.03*s, 1.02, .085), V(.035*s, 1.14, .080), V(.045*s, 1.28, .135)], [.018, .016, .010], .02); S.kurve([V(.10*s, 1.02, -.030), V(.055*s, .95, -.075)], [.010, .008], .016)
    for i in range(17): y = 1.50-.032*i; z = np.interp(y, [q[0] for q in PROF], [q[2]+q[3] for q in PROF]); S.ell((0, y, z-.004), (.0095, .0095, .013), .012)
    [S.kurve(q, np.array([.0040, .0058, .0054, .0036])*g.uniform(.85, 1.12), .010) for i, s, q, th, y in rippen(S, off=-.0088, offen=1)]
    S.kurve([(0, 1.45, -.048), (0, 1.36, -.066), (0, 1.27, -.066)], [.010, .012, .006], .018); [S.kurve([V(s*.028, y, -.09), V(s*.031, y-.05, -.09)], .002, amp=-.0025, breit=.010) for s in (-1, 1) for y in (1.17, 1.11, 1.05)]; S.ell((0, 1.10, -.075), (.05, .06, .02), .03, mode=1)
    # Riss: von der linken Brust quer über das Brustbein zur rechten Flanke, Lappen stehen auf
    U = [(-.030, 1.415, -.10), (.004, 1.375, -.11), (.034, 1.325, -.11), (.062, 1.275, -.10), (.092, 1.225, -.085)]
    S.kurve(U, [.012, .040, .056, .050, .012], .012, amp=.006, breit=.022); S.auf(); S.kurve(U, [.004, .034, .050, .043, .004], .01, tag=2); [S.kurve([RISS_M+V(np.cos(a)*.03, np.sin(a)*.03, -.02), RISS_M+V(np.cos(a)*l, np.sin(a)*l*1.1, -.02+.02*np.cos(a)**2)], [.018, .001], .006, tag=2) for a, l in ((.2, .085), (1.1, .105), (2.4, .115), (2.9, .07), (3.9, .085), (4.6, .115), (5.5, .10))]; S.ell(RISS_M+V(0, 0, .035), (.052, .066, .060), .012, tag=2); [S.ell(RISS_M+V(np.cos(a)*.050, np.sin(a)*.066, .018+.012*np.cos(a)**2), (r, r*q, .05), .004, tag=2) for a, r, q in ((.1, .017, 1.6), (.8, .024, .8), (1.5, .013, 1.7), (2.2, .022, 1.), (2.9, .014, 1.8), (3.6, .024, .7), (4.4, .016, 1.6), (5.1, .021, .9), (5.7, .012, 1.5))]; S.zu(.0025, 1)
    # Rippen darin, zwei gebrochen
    for i, s, q, th, y in rippen(S, off=-.012, offen=1):
        if i in (0, 8): continue
        if s > 0 and i in (3, 5): m = np.abs(th) > (.75 if i == 3 else 1.0); q = q[m]; r_ = [.0048, .0062, .0058, .0030]
        else: r_ = [.0045, .0060, .0056, .0056]
        S.kurve(q, r_, .001, tag=1, flach=.8, up=None if False else (0, 0, -1))
    S.kurve([(0, 1.43, -.052), (.002, 1.37, -.060)], [.011, .0095], .002, tag=1, glatt=False)
    # Kern: verwachsener Jadeklumpen mit Strängen
    for i in range(16): d = g.normal(0, 1, 3)*V(1, 1.5, .7); S.ell(RISS_M+V(0, 0, .042)+d*.011, tuple(g.uniform(.006, .014, 3)), .007, tag=3)
    for i in range(30):
        a = i/30*6.28*1.0+g.uniform(-.15, .15); p = RISS_M+V(0, 0, .042)+g.normal(0, .009, 3); e = RISS_M+V(np.cos(a)*.074, np.sin(a)*.096, .040+g.uniform(-.012, .025)); t = np.linspace(0, 1, 9)[:, None]; w = p*(1-t)+e*t+np.stack([nz(np.c_[t*3, 0*t+i, 0*t], 1, 3, s=k) for k in range(3)], 1)*.034*np.sin(np.pi*t); S.kurve(w, np.interp(np.linspace(0, 1, 9), [0, .5, 1], [.0052, .0022, .0036])*g.uniform(.6, 1.25), .0035, tag=3)
    S.ebene((0, .92, 0), (0, -1, 0)); S.ebene((0, 1.52, 0), (0, 1, 0)); S.auf(); S.ell((0, 1.24, .05), (.4, .285, .4)); S.zu(0, 2)
    U_ = Umbau(S, lambda p: .0007*np.abs(nz(p, (55, 110, 55), 3, .55, 2))+.0003*nz(p, 210, 2, s=3)-.0002); return Riss(U_, RISS_M, .16, seed=2)
class Riss:
    """Glühende Sprünge in Haut oder Blech: feines Netz aus Bruchlinien, zum Ort M hin dichter. Marke 4"""
    def __init__(s, S, M, weit, seed=0, f=17., breit=.05, tief=.0022, haut=(0,), m=4): s.S = S; s.M = np.atleast_2d(M); s.w = weit; s.seed = seed; s.f = f; s.b = breit; s.t = tief; s.h = haut; s.m = m
    def k(s, p):
        q = p+.012*np.stack([nz(p, 22, 3, s=s.seed+a) for a in range(3)], 1); a, b, c = zellen(q, s.f, s.seed); d = np.min([np.linalg.norm(p-m, axis=1) for m in s.M], 0); nah = np.exp(-(d/s.w)**2); br = s.b*(.35+1.1*nah); v = st(.62, .30, d/s.w-.5*nz(p, 9, 2, s=s.seed+7)-.25); return st(br, br*.25, b-a+.9*(1-v))
    def __call__(s, p):
        p = np.asarray(p, F); d = s.S(p); n = np.nonzero(np.abs(d) < .01)[0]
        if len(n): d[n] += s.t*s.k(p[n])*np.isin(s.S.marke(p[n]), s.h)
        return d
    def marke(s, p): m = s.S.marke(p); return np.where(np.isin(m, s.h) & (s.k(np.asarray(p, F)) > .12), s.m, m)
    def glimmen(s, p): return st(.10, .85, s.k(np.asarray(p, F)))

def klaue():
    """Rechter Drachenarm der zweiten Stufe: Schuppen, Dornen am Ellbogen, lange Krallen. Marken: 0 Schuppe, 1 Kralle, 2 Haut innen, 4 Riss"""
    S = Form(False); A, E, W = R.A, R.E, R.W; q = lambda h: E+(W-E)*h; v = V(0, 0, -1); X = lambda h, w, r: q(h)+(o_*np.cos(np.radians(w))+v*np.sin(np.radians(w)))*r
    S.kurve([A+R.d*.0, A+R.d*.10, A+R.d*.22, E], [.058, .054, .044, .042], .01, glatt=False); S.kurve([A+R.d*.04+v*.022, A+R.d*.15+v*.030, A+R.d*.27+v*.018], [.024, .032, .016], .025); S.kurve([A+R.d*.03-v*.018, A+R.d*.17-v*.026, E-v*.014+o_*.010], [.026, .028, .015], .022); S.ell(A+V(.004, .006, 0), (.062, .058, .060), .03)
    S.kurve([q(0), q(.2), q(.45), q(.75), q(1)], [.042, .053, .047, .034, .031], .018)
    for w, r0, b, rr in ((25, .030, .66, .021), (75, .030, .55, .020), (125, .028, .6, .018), (-40, .029, .7, .018), (-100, .027, .75, .017), (180, .026, .75, .015)): S.kurve([X(0, w, r0*.8), X(.18, w, r0), X(b*.6, w-5, r0*.85), X(b, w-8, .020), X(.97, w-10, .019)], [rr*.6, rr, rr*.85, rr*.42, .005], .010)
    B = S.stand()
    # Dornenkamm an der Außenseite, Sporne am Ellbogen
    for h, L in ((.02, .115), (.16, .085), (.30, .070), (.44, .056), (.58, .044), (.71, .032)): p = q(h)+o_*.034; d = o_*.75-R.d*.62; S.kurve([p-o_*.01, p+d*L*.45, p+d*L*.8-R.d*L*.12, p+d*L-R.d*L*.30], np.array([.0165, .0115, .006, .0006])*(L/.09)**.6, .010, tag=1, form=1.6, up=R.d)
    for h, L in ((.10, .05), (.17, .06), (.24, .055)): p = A+R.d*h+o_*.045; d = o_*.8-R.d*.55; S.kurve([p-o_*.01, p+d*L*.55, p+d*L-R.d*L*.25], [.013, .008, .0006], .010, tag=1, form=1.6, up=R.d)
    # Hand: breiter Handrücken, vier Finger und Daumen um den Schaft
    S.quader(Ph(.040, .004, 0), (.048, .015, .040), .012, .02, MH); G = .85; FZ = (-.0360, -.0120, .0125, .0355); S.auf()
    for i, z in enumerate(FZ):
        s = (1.0, 1.08, 1.04, .92)[i]; r = .0122*s; S.kurve([Ph(-.01, .010, z*.4), Ph(.04, .016, z*.8), Ph(.082, .019, z)], [.010, .0095, .0125], .010); Q = [(.084, .016, z), (.121, -.006, z*1.05), (.116, -.052, z*1.02), (.076, -.062, z)]; Q = [np.array(Ph(*auf(a, G))) for a in Q]; S.kurve(Q, [r*1.12, r*1.02, r*.95, r*.80], .001, glatt=False)
        for a, b, f in zip(Q[:3], Q[1:], (1., .95, .85)): [S.kurve([(a+(b-a)*t)+(o_ if False else 0), (a+(b-a)*(t+.10))], [r*f*1.20, r*f*1.02], .0008, glatt=False) for t in (.08, .30, .52, .74)]
        for a in Q[1:3]: S.ell(a, (r*1.16,)*3, .004)
        n_ = Q[3]-Q[2]; n_ /= np.linalg.norm(n_); d_ = Q[2]-Q[1]; d_ /= np.linalg.norm(d_); S.kurve([Q[3]-n_*.012, Q[3]+n_*.018-d_*.002, Q[3]+n_*.040-d_*.012, Q[3]+n_*.052-d_*.030], np.array([.0098, .0090, .0058, .0004])*s, .0012, tag=1, form=1.7, up=-d_)
    S.zu(.006); T = [Ph(.004, -.004, -.030), Ph(.040, -.020, -.060), Ph(.080, -.046, -.060), Ph(.108, -.060, -.036)]; S.kurve(T, [.018, .0150, .0130, .0105], .010, glatt=False); S.ell(T[1], (.0165,)*3, .005); S.ell(T[2], (.0150,)*3, .004); n_ = T[3]-T[2]; n_ /= np.linalg.norm(n_); S.kurve([T[3]-n_*.01, T[3]+n_*.02-o_*.004, T[3]+n_*.038-o_*.018, T[3]+n_*.045-o_*.032], [.0095, .0085, .0055, .0004], .001, tag=1, form=1.7, up=o_)
    ax = lambda p, c0, d: (p-c0)-((p-c0)@d)[:, None]*d
    def schup(p):
        h1 = (p-A)@R.d; r = ax(p, A, R.d); w = np.arctan2(r@v, r@o_); hf = st(.70, .50, (h1-np.linalg.norm(E-A))/np.linalg.norm(W-E)*0+(h1-.55)/.1*.0+st(.60, .70, h1)); g = .0125+.004*st(.1, .3, h1)-.006*st(.42, .66, h1); sc = _schup(np.stack([h1/.0125, w*.050/.0125], 1).astype(np.float64)); innen = st(-.25, -.75, np.cos(w)); return (-.0034*sc*(1-.8*innen)+.0009*np.abs(nz(p, 60, 3, s=2))*innen)*(1-st(.622, .660, h1))+(-.0021*_schup(np.stack([p@R.d/.0088, (p[:, 2])/.0088], 1).astype(np.float64)))*st(.622, .660, h1)*st(-.012, .006, (p-W)@o_)+.0009*nz(p, 42, 4, .6, s=9)
    U_ = Umbau(S, schup, .010, m=lambda p, m: np.where((m == 0) & (np.cos(np.arctan2(ax(p, A, R.d)@v, ax(p, A, R.d)@o_)) < -.55) & ((p-A)@R.d < .62), 2, m)); return Riss(U_, [A+V(-.02, .03, -.02), E], .15, seed=6, haut=(0, 2), tief=.0035)
@nb.njit(parallel=True, fastmath=True)
def _schup(q):
    r = np.empty(len(q), np.float32)
    for i in nb.prange(len(q)): r[i] = _schuppe(q[i, 0], q[i, 1])
    return r
KASTEN_L = {'hand_r': ((.18, .79, -.075), (.68, 1.50, .11)), 'hand_l': ((.18, .74, -.11), (.74, 1.50, .11)), 'fuss': ((.02, 0, -.185), (.19, .88, .10)), 'klaue': ((.09, .66, -.16), (.80, 1.62, .18)), 'rumpf_z': ((-.26, .90, -.14), (.26, 1.56, .22))}

if __name__ == '__main__':
    import time; D = os.path.join(ROOT, 'cache', 'bilder'); w = sys.argv[1]; h = float(sys.argv[2]) if len(sys.argv) > 2 else .001; t = time.time(); S = globals()[w](); P, N, T = netz(S, *KASTEN_L[w], h); print(len(T), time.time()-t); C = np.array([(.40, .39, .35), (.42, .34, .22), (.25, .5, .35), (.1, .1, .1), (.5, .8, .6), (.3, .3, .3)], F)[S.marke(P)]
    m = R.W+R.d*.05 if w[:4] == 'hand' else (P.max(0)+P.min(0))/2 if w != 'klaue' else R.W+R.d*.02; m = V(R.F[0], .06, -.04) if w == 'fuss' and len(sys.argv) < 4 else m; d = .62 if w != 'rumpf_z' else 1.7
    if w == 'klaue': d = 1.2
    n = []
    for i, x in enumerate(((.75, .25, -.75), (1, .35, .35), (-.55, .1, -.85), (.1, -.2, -1))): n.append(D+'/k_%d.png' % i); zeig(P, N, T, n[-1], m+V(*x)*d, m, 26, 700, 800, C, 14)
    blatt(n, D+'/k_%s.png' % w)
