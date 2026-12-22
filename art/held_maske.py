"""Gesichter des Helden: die Affenmaske und die Tierköpfe auf Schulter, Knie und Gürtel. Maße in Zentimetern: x rechts, y oben, f nach vorn."""
from held_form import *

M0 = 1.665
def c(x, y, f): return V(x/100, M0+y/100, -f/100)
def cs(*p): return np.array([c(*q) for q in p])

def werkzeug(S, M):
    """Kurzformen in Zentimetern um den Nullpunkt M"""
    P = lambda x, y, f: V(M[0]+x/100, M[1]+y/100, M[2]-f/100)
    def E(x, y, f, a, b, d, k=0., R=None, **kw): S.ell(P(x, y, f), (a/100, b/100, d/100), k/100, R, **kw)
    def K(p, r, k=0., **kw): S.kurve(np.array([P(*q) for q in p]), np.asarray(r)/100, k/100, **kw)
    def haft(p, heb=0., z=(0, -.5, 0), glatt=0):
        """Punkte strahlenförmig von außen auf die bisherige Fläche legen, dann um heb anheben"""
        p = np.asarray(p, float); z = np.asarray(z, float); d = p-z; d /= np.linalg.norm(d, axis=1)[:, None]; o = z+d*22; w = np.array([P(*q) for q in o]); r = (haft.basis or S).treffer(w, -d*V(1, 1, -1), .3); q = (r-V(*M))*V(100, 100, -100); t = np.linalg.norm(q-z, axis=1)
        for _ in range(glatt): t = np.r_[t[:1], (t[:-2]+2*t[1:-1]+t[2:])/4, t[-1:]]
        q = z+d*t[:, None]; return q+d*np.broadcast_to(np.asarray(heb, float), len(p))[:, None]
    haft.basis = None; return P, E, K, haft

def maehne(S, K, haft, rand, lagen, seed, n=17, r=.62, lang=5.6, tag=3, z=(0, -.5, 0), abfall=.62, neigung=1., bart=1., bis=90):
    """Lockenkranz: rand(a) = Punkt am Gesichtsrand für den Winkel a (−90 unten … 90 oben), flache Locken laufen strahlenförmig nach außen und rollen sich am Ende"""
    g = np.random.RandomState(seed); haft.basis = S.stand()
    for lage in range(lagen-1, -1, -1):
        for i in range(n):
            a = -90+180*(i+.5*(lage % 2)+g.uniform(-.12, .12))/(n-.5)
            if a > bis: continue
            b = rand(a); d = np.array([np.cos(np.radians(a)), np.sin(np.radians(a))]); q = np.array([-d[1], d[0]])*(1 if a > -30 else -1)*neigung
            L = lang*g.uniform(.75, 1.2)*(1-.10*lage); k = np.linspace(0, 1, 9); w = np.sin(k*np.pi*1.15)*-.10*L+k**2.2*L*g.uniform(.35, .62); s = -.35+1.45*lage+k*L*.80; W = np.c_[b[0]+d[0]*s+q[0]*w, b[1]+d[1]*s+q[1]*w]; W[:, 0] = np.maximum(W[:, 0], .03*i)
            R = r*np.array([.45, .85, 1., 1., .92, .76, .54, .30, .04])*g.uniform(.85, 1.2); H = haft(np.c_[W, b[2]-abfall*s-.075*s*s], .10+.24*(lagen-1-lage)+.30*np.sin(np.pi*k)+k**2*g.uniform(-.1, .75), z, 3); m = bart*st(-22, -58, a); H = H*(1-m)+m*np.c_[W[:, 0]*(1-.25*k), b[1]-.2-k*L*1.05-.9*lage*.5, b[2]-.5*lage+.35+1.1*np.sin(k*2.6)*L*.16-.9*k*k]
            K(H, R, .05, form=1.45, flach=.62, rillen=2, tief=.00055, tag=tag, phase=g.rand()*6)
    haft.basis = None

def maske():
    """Grimmiges Affengesicht aus Bronze. Marken: 0 Bronze, 1 Zahn, 2 Zahnfleisch, 3 Haarlocken, 4 Innenseite, 5 Wulstrand"""
    S = Form(); M = V(0, M0, 0); P, E, K, haft = werkzeug(S, M)
    # Grundform: Schädel, vorgewölbte Schnauze mit langer Oberlippe, Wangenbeine
    E(0, .8, -.6, 8.7, 11.0, 10.0); E(0, -4.9, 6.2, 5.9, 4.7, 7.0, 2.6); E(0, -3.0, 9.4, 4.3, 2.5, 4.2, 1.8); E(0, -8.3, 8.4, 3.4, 2.0, 3.2, 1.8)
    E(5.0, -.55, 7.6, 2.5, 1.25, 2.4, 1.2, rot('z', 24)); E(4.9, -6.0, 5.6, 2.4, 3.4, 3.2, 2.0)
    # Augenhöhlen: tief, schräg, dicht beieinander
    E(3.0, 1.10, 11.8, 2.55, 1.55, 3.9, .8, rot('z', 17), mode=1); E(2.0, .3, 11.8, 1.3, .9, 2.6, .8, rot('z', 40), mode=1)
    # Brauenbogen: überhängender Wulst, über der Nase tief gezogen
    K([(0, 2.25, 9.9), (1.5, 2.30, 11.0), (3.3, 3.25, 10.7), (5.2, 4.35, 8.8), (6.8, 5.2, 6.2)], [1.0, 1.25, 1.2, 1.0, .6], .8, form=1.7); E(0, 5.6, 7.6, 4.6, 2.6, 2.0, 2.0)
    # Nase: flacher Sattel, breite geblähte Flügel
    K([(0, 2.7, 9.9), (0, 1.0, 10.4), (0, -.3, 12.0)], [.62, .55, .85], .7, form=1.6); E(0, -.75, 12.75, 1.25, .85, 1.0, .6); E(1.75, -.85, 12.15, 1.15, .92, 1.25, .45, rot('z', -24))
    E(1.15, -1.35, 13.4, .62, .42, 1.2, .25, rot('z', 28), mode=1, tag=4)
    # Wangenfalten um die Schnauze, kantig geschnitten
    K([(2.5, .1, 11.2), (3.9, -.6, 10.8), (5.3, -2.3, 9.5), (6.0, -4.5, 7.9), (5.6, -7.0, 7.3), (4.3, -9.0, 7.8)], [.30, .62, .75, .72, .60, .2], .55, form=1.35)
    K([(4.9, .35, 9.4), (6.3, -.7, 8.0), (7.2, -2.7, 6.2), (7.1, -5.2, 5.2), (6.1, -7.8, 5.4)], [.2, .50, .58, .55, .2], .5, form=1.35)
    # Maul: aufgerissen, Winkel hochgezogen
    S.auf()
    for i, (x, y, a, b, w) in enumerate([(0, -5.75, 2.4, 1.62, 0), (2.4, -5.35, 2.0, 1.55, 13), (4.1, -4.65, 1.35, 1.20, 32)]): E(x, y, 11.0, a, b, 5.6, .5 if i else 0, rot('z', w), tag=4)
    S.zu(.35/100, mode=1); E(0, -5.6, 5.8, 4.5, 2.9, 5.2, tag=4)
    R = lambda t, f=0.: ((4.15+f)*np.sin(t), 7.3+(4.55+f)*np.cos(t)); q = np.linspace(0, 1.25, 8); X = np.array([R(t) for t in q])
    K(np.c_[X[:, 0], -4.05+.06*X[:, 0]**2, X[:, 1]-.30], [.62]*8, .25, tag=2); K(np.c_[X[:, 0], -7.35+.09*X[:, 0]**2, X[:, 1]-.40], [.62]*8, .25, tag=2)
    for t, w, h in ((.115, .47, .78), (.33, .42, .74), (.86, .46, .66), (1.10, .44, .56)): x, f = R(t); S.quader(P(x, -4.85+.055*x*x, f+.02), (w/100, h/100, .0032), .0022, .0006, rot('y', np.degrees(-t))@rot('x', -6), tag=1)
    for t, w, h in ((.10, .38, .66), (.29, .38, .66), (.48, .36, .60), (.98, .44, .56), (1.17, .40, .50)): x, f = R(t); S.quader(P(x, -6.45+.085*x*x, f-.15), (w/100, h/100, .0032), .0022, .0006, rot('y', np.degrees(-t))@rot('x', 5), tag=1)
    x, f = R(.56, .30); K([(x, -3.9, f-.1), (x+.16, -5.2, f+.62), (x+.12, -6.2, f+.85), (x-.02, -7.05, f+.75)], [.70, .72, .50, .05], .06, tag=1)
    x, f = R(.77, .35); K([(x+.10, -6.95, f-.30), (x+.30, -6.2, f+.30), (x+.50, -5.0, f+.36), (x+.52, -3.8, f)], [.64, .62, .42, .05], .06, tag=1)
    # Lippen: scharf aufgerollt, über den Fangzähnen hochgezogen
    K([(0, -4.05, 14.0), (1.1, -3.85, 13.85), (2.3, -3.35, 13.1), (3.5, -3.45, 11.8), (4.7, -3.55, 10.0), (5.6, -3.9, 8.4)], [.40, .44, .52, .48, .44, .40], .32, form=1.5)
    K([(0, -7.55, 13.0), (1.3, -7.5, 12.8), (2.7, -7.15, 11.8), (4.1, -6.3, 10.2), (5.2, -5.2, 8.8), (5.65, -4.1, 8.3)], [.50, .52, .55, .50, .44, .40], .32, form=1.5)
    # Geschnitzte Falten: Nasenrücken, Oberlippe, Stirn
    for y, w in ((2.15, 1.25), (1.45, 1.30), (.75, 1.30), (.05, 1.4)): K(haft([(0, y-.35, 11), (w*.5, y-.10, 11), (w, y+.42, 10.5)], .02), [.22, .25, .04], .16, form=1.35)
    for a, b in ((.55, 1.0), (1.35, 2.3), (2.25, 3.4), (3.2, 4.4)): K(haft([(a, -1.85-.12*a, 13), (a*.5+b*.5, -2.5-.05*a, 12.5), (b, -3.05+.04*a, 12)], .02), [.05, .24, .08], .18, form=1.4)
    for i, y in enumerate((5.0, 6.0, 6.9)): K(haft([(0, y-.95+.1*i, 9), (1.3, y-.40, 9), (2.8, y+.35, 8), (4.3, y+.60, 6.6), (5.5, y+.25, 5.4)], .02), [.34, .38, .34, .25, .05], .22, form=1.3)
    K(haft([(.55, 2.3, 10.5), (.50, 3.3, 10), (.85, 4.3, 9.5)], .05), [.22, .34, .05], .16, form=1.35)
    for a in (0, 1): K(haft([(5.0+a*.5, -.9-a*.8, 9), (5.9+a*.4, -1.9-a*.8, 8), (6.3+a*.3, -3.0-a*.8, 7)], .02), [.05, .22, .05], .15, form=1.3)
    # Augenlider und Sehschlitz
    K([(1.45, .15, 9.35), (2.1, .95, 9.55), (3.2, 1.62, 9.4), (4.4, 1.95, 8.75), (5.05, 1.9, 8.1), (4.5, 1.10, 8.7), (3.4, .45, 9.3), (2.3, .05, 9.55), (1.45, .15, 9.35)], [.32]*9, .22, n=60, form=1.6)
    S.auf(); E(2.55, .78, 9.5, 1.08, .47, 4.0, tag=4, R=rot('z', 24)); E(3.55, 1.22, 9.2, 1.10, .46, 4.0, .35, tag=4, R=rot('z', 17)); S.zu(.10/100, mode=1)
    haft.basis = S.stand()
    # Brauen: Flammenlocken, nach außen oben geschwungen
    for j, (x0, y0, L, w, r) in enumerate([(.9, 2.9, 2.5, 66, .60), (1.9, 3.2, 3.2, 54, .68), (3.0, 3.7, 3.7, 47, .70), (4.1, 4.2, 4.0, 42, .66), (5.1, 4.6, 4.1, 38, .60)]):
        t = np.linspace(0, 1, 6); a = np.radians(w+(28*t**2-10*t)*1.7); x = x0+np.cumsum(np.r_[0, np.cos(a[1:])*L/5]); y = y0+np.cumsum(np.r_[0, np.sin(a[1:])*L/5]); K(haft(np.c_[x, y, 11.5-.17*x**2], .15+.65*np.sin(np.pi*t), glatt=6), r*np.array([.55, 1., 1., .8, .5, .06]), .10, form=1.45, flach=.75, rillen=2, tief=.0005, tag=3)
    K([(.65, 2.05, 11.4), (2.0, 2.45, 12.3), (3.7, 3.45, 11.7), (5.4, 4.5, 10.0), (7.0, 5.7, 7.6), (8.1, 7.2, 5.6)], [.30, .62, .72, .66, .48, .06], .12, form=1.45, flach=.75, rillen=2, tief=.0005, tag=3)
    haft.basis = None
    # Herzförmiger Gesichtsrand, dahinter Mähne in drei Lagen
    pts = np.array([(-90, 0, -10.2, 9.2), (-70, 2.6, -9.9, 8.2), (-48, 5.1, -8.3, 6.8), (-25, 6.9, -5.4, 5.6), (-5, 7.5, -2.2, 5.8), (15, 7.3, 1.2, 6.2), (32, 7.4, 4.4, 5.6), (48, 6.2, 6.9, 5.4), (64, 4.0, 7.9, 6.0), (78, 1.7, 7.2, 7.2), (90, 0, 6.4, 7.9)]); rand = lambda a: np.array([np.interp(a, pts[:, 0], pts[:, k]) for k in (1, 2, 3)])
    K(haft([rand(a) for a in np.linspace(-90, 90, 25)], .16, glatt=2), [.44]*25, .22, form=1.4, tag=5, n=110); maehne(S, K, haft, rand, 4, 3, bis=30)
    # Alte Hiebnarbe über Braue und Wange, nur rechts
    haft.basis = None; K(haft([(-6.6, 4.6, 8), (-5.6, 2.2, 8.5), (-5.3, -.4, 9), (-4.6, -2.6, 9.5)]), [.1]*4, sp=False, amp=.0016, breit=.0011)
    # Schmiedespuren
    S.rauh(.00040, 55, 3, 2); S.rauh(.00004, 210, 2, 5)
    S.schale(.0042, .001); S.ebene((0, 1.66, -.006), (0, .10, 1), .002)
    return S

def helm():
    """Helmglocke mit Spangen, Stirnreif, Flammenkamm, Schläfenflügeln und Rand für den Nackenschutz. Marken: 0 Eisen, 1 Bronze, 4 innen"""
    S = Form(); M = V(0, M0, 0); P, E, K, haft = werkzeug(S, M); z = (0, 1.5, -1.0)
    def zone(y0, y1, auf, tag, neig=.0, k=.06):
        """Reif: Streifen der aufgeblasenen Glocke zwischen zwei geneigten Ebenen"""
        S.auf(); E(0, 1.2, -1.0, 9.7+auf, 12.7+auf, 11.4+auf, tag=tag); S.ebene(P(0, y1, 0), (0, 1, -neig), .0012); S.ebene(P(0, y0, 0), (0, -1, neig), .0012); S.zu(k/100)
    E(0, 1.2, -1.0, 9.7, 12.7, 11.4); E(0, 9.0, -1.0, 4.6, 6.4, 5.4, 4.0); w = lambda a, y: (np.sin(np.radians(a))*22, y, np.cos(np.radians(a))*22)
    # Treibarbeit: jedes Segment leicht gewölbt, dazwischen Spangen mit Nieten
    for a in (22, 68, 112, 158): S.ell(P(*(np.array([np.sin(np.radians(a))*5.2, 4.2, np.cos(np.radians(a))*6.1-1.0]))), (.050, .078, .055), .012)
    mer = lambda a, y0, y1, n=14: [(np.sin(np.radians(a))*22*np.cos(t), 1.5+22*np.sin(t), np.cos(np.radians(a))*22*np.cos(t)-1) for t in np.linspace(np.arctan2(y0-1.5, 9), y1, n)]
    for a in (0, 45, 90, 135, 180): K(haft(mer(a, -3 if a > 60 else 3, 1.45), .03, z), [.62]*14, .10, form=2.6, flach=.42, tag=1)
    for a in (45, 90, 135, 180):
        for q in haft(mer(a, -2.2, 1.25, 7), .24, z)[1:]: S.ell(P(*q), (.0030,)*3, .0004, tag=1)
    # Stirnreif und unterer Rand
    zone(4.3, 6.6, .22, 1, .25); zone(-4.9, -3.0, .20, 1, .06); zone(-5.25, -4.7, .42, 1, .06)
    for a in np.arange(8, 180, 13): q = haft([w(a, -3.95-.0*a)], .20, z)[0]; S.ell(P(*q), (.0028,)*3, .0003, tag=1)
    # Ranken auf den Seitenflächen: Wolkenschnecken aus flachen Bändern
    def ranke(a0, y0, sp, L=3.4, r=.46, dreh=1):
        q = np.r_[spirale((0, 0), L*.42, .30, -150*dreh, 1.3*dreh, 26)[::-1], [[-L*.52, -L*.42], [-L*1.05, -L*.38], [-L*1.5, .05]]]; q[:, 0] *= sp; A = np.radians(a0)+q[:, 0]/10.5; K(haft(np.c_[np.sin(A)*22, y0+q[:, 1]*1.0, np.cos(A)*22-1], .02, z), np.r_[np.full(20, r), np.linspace(r, .05, 9)], .08, form=1.5, tag=1)
    haft.basis = S.stand()
    for a, y, s in ((66, 3.2, 1), (113, 3.0, -1), (68, 7.6, 1), (112, 7.6, -1), (158, 2.6, 1), (157, 7.4, -1)): ranke(a, y, s, 4.4 if y < 5 else 3.2)
    haft.basis = None
    # Stirnkante: breiter Wulstrand entlang des Ausschnitts, vorn eine Wolkenplakette
    def kante(a, auf=0.):
        t = np.linspace(-.6, 1.5, 400); y = 1.2+12.7*np.sin(t); x = np.sin(np.radians(a))*9.7*np.cos(t); f = -1+np.cos(np.radians(a))*11.4*np.cos(t); g = np.maximum((y-5.0)*.8+(f-8.6)*.6, (f-2.2)-.18*y)  if False else np.where(((y-5.0)*.8+(f-8.6)*.6 < 0) & ((f-2.2)-.18*y > 0), -1, 1); i = np.where(g < 0)[0]; i = min(i[-1]+1, 399) if len(i) else None
        return None if i is None else (x[i], y[i], f[i])
    R_ = [k_ for k_ in (kante(a) for a in np.linspace(0, 76, 24)) if k_ is not None]; X = haft(np.array(R_)*1.6-np.array(z)*.6, .05, z, glatt=3); K(X+[0, .55, 0], [.95]*len(X), .08, form=2.6, flach=.36, tag=1); K(X-[0, .10, -.05], [.36]*len(X), .08, tag=1); K(X+[0, 1.35, -.10], [.26]*len(X), .08, tag=1)
    L_ = np.r_[0, np.cumsum(np.linalg.norm(np.diff(X, axis=0), axis=1))]
    for s_ in np.arange(1.4, L_[-1], 1.25): S.ell(P(*(np.array([np.interp(s_, L_, X[:, k]) for k in range(3)])+[0, .62, .32])), (.0036, .0036, .0030), .0004, tag=1)
    for sx, r0, a0, w in ((1.55, 1.25, 180, 1.35), (.0, 0, 0, 0)):
        if r0: q = spirale((0, 0), r0, .2, a0, w*-1, 24); K(np.c_[sx+q[:, 0], 6.9+q[:, 1], np.full(24, 10.6)-.12*(sx+q[:, 0])**2-.33*q[:, 1]], np.linspace(.42, .22, 24), .1, form=1.5, tag=1, up=(0, .3, -1))
    K([(0, 5.6, 11.4), (0, 7.2, 11.2), (0, 9.2, 10.2), (0, 11.0, 8.9)], [.8, .95, .7, .2], .15, form=1.4, tag=1, sp=False, up=(0, .3, -1))
    # Flammenkamm vom Scheitel nach hinten: breite, dünne Zungen, die einander überlappen
    for i, t in enumerate(np.linspace(.98, 2.42, 8)):
        y, f = 1.2+13.4*np.sin(t), -1.0+11.4*np.cos(t); d = np.array([0, np.sin(t), np.cos(t)]); b = np.array([0, np.cos(t), -np.sin(t)]); h = 2.2+3.6*np.sin(np.pi*(.18+.72*i/7)); k = np.linspace(0, 1, 9)[:, None]; q = np.array([0, y, f])-d*.8+d*np.sin(k*1.75)*h+b*(k**1.5*1.15*h-.25*np.sin(k*np.pi)*h); q[:, 0] = .12*(i % 2-.5)
        K(q, np.array([1.5, 1.75, 1.75, 1.6, 1.3, .95, .60, .28, .04])*(.55+.10*h), .10, form=1.5, flach=.34, rillen=3, tief=.0006, tag=1, up=(1, 0, 0), sp=False, n=40)
    K([(0, 1.2+13.6*np.sin(t), -1.0+11.7*np.cos(t)) for t in np.linspace(.80, 2.75, 20)], [.70]*20, .12, form=2.4, tag=1, sp=False)
    q = np.r_[spirale((0, 0), 1.55, .2, 90, -1.4, 26)[::-1]]; K(np.c_[np.zeros(26), 12.3+q[:, 1], 8.0+q[:, 0]], np.linspace(.30, .62, 26), .1, form=1.5, tag=1, sp=False, up=(1, 0, 0))
    # Schläfenflügel: aufgebogene Wolkenflügel über den Ohren
    for lage, (L, y0, r) in enumerate(((8.4, 1.4, 1.35), (7.0, -.3, 1.2), (5.4, -1.8, 1.0))):
        k = np.linspace(0, 1, 9); q = np.c_[9.4+.4*lage*0+.5+2.6*k**1.6, y0+L*.72*k**1.35, 1.4-lage*.3-L*.62*k]; K(q, r*np.array([.55, .9, 1.05, 1.05, .95, .78, .55, .3, .05]), .10, form=1.5, flach=.55, rillen=2, tief=.0005, tag=1, up=(1, -.25, .15))
    q = np.r_[spirale((0, 0), 1.75, .2, 200, 1.6, 26)]; K(np.c_[10.0+.12*np.hypot(q[:, 0], q[:, 1])*0, .2+q[:, 1], 2.0+q[:, 0]], np.linspace(.42, .24, 26), .10, form=1.5, tag=1, up=(1, 0, 0)); S.ell(P(10.1, .2, 2.0), (.005, .0045, .0045), .0006, tag=1)
    # Federtülle am Hinterkopf
    S.zyl(P(0, 11.6, -7.6), (0, .72, .62), .0135, .017, .002, .003, tag=1, sp=False); S.ring(P(0, 12.9, -8.7), (0, .72, .62), .0140, .0030, .0008, tag=1, sp=False); S.ring(P(0, 10.6, -6.7), (0, .72, .62), .0150, .0034, .0008, tag=1, sp=False)
    S.rauh(.00035, 38, 3, 9); S.rauh(.00004, 210, 2, 5)
    # Hohl, vorn frei für die Maske
    E(0, 1.0, -1.0, 9.3, 12.3, 11.0, .1, mode=1, tag=4, sp=False); S.ebene(P(0, -5.35, 0), (0, -1, .06), .001)
    S.auf(); S.ebene(P(0, 5.0, 8.6), (0, .80, .60), 0, 0); S.ebene(P(0, 0, 2.2), (0, -.18, 1), 0, 2); S.zu(.0015, mode=1)
    return S

if __name__ == '__main__':
    import time; t = time.time(); h = float(sys.argv[1]) if len(sys.argv) > 1 else .0009; H = helm(); P2, N2, T2 = netz(H, (-.15, 1.58, -.14), (.15, 1.90, .19), h); G2 = H.marke(P2); print('Helm', len(T2), time.time()-t); S = maske(); P, N, T = netz(S, (-.125, 1.50, -.165), (.125, 1.80, 0.01), h); print(len(P), len(T), time.time()-t); G = S.marke(P); C = np.r_[FARBE[G], FARBE[np.where(G2 == 1, 0, np.where(G2 == 0, 4, 2))]]; T = np.r_[T, T2+len(P)]; P = np.r_[P, P2]; N = np.r_[N, N2]; D = os.path.join(ROOT, 'cache', 'bilder')
    zeig(P, N, T, D+'/m_vorn.png', (0, 1.67, -.95), (0, 1.69, 0), 22, farbe=C); zeig(P, N, T, D+'/m_drei.png', (-.62, 1.74, -.72), (0, 1.69, -.0), 22, farbe=C); print(time.time()-t)
    zeig(P, N, T, D+'/m_hint.png', (-.80, 1.80, .55), (0, 1.69, .02), 22, farbe=C); blatt([D+'/m_vorn.png', D+'/m_drei.png', D+'/m_hint.png'], D+'/m.png')
