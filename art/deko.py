"""Was die Welt von Weltenflug füllt: Klippen, Eisfall, Windmühle, Dorftor, Drachenmasten, Lichterketten, Boot, Schlitten, Fischgestell, Tiere.
python art/deko.py [Name …]"""
from dorf import *
from dorf import tl, bx, maser, fuge, varia, lauf, ab, X, glaslaterne
N9 = lambda p: np.full(len(p), 9., F)

# ---------------------------------------------------------------- Fels und Eis
def klippe(s, L, H, T_):
    """Felswand mit Schichten, Klüften und Absätzen. Steht auf y = 0, Vorderseite +z"""
    r = np.random.RandomState(s); E = []
    for _ in range(26):
        a = r.uniform(-1.25, 1.25); n = V(np.sin(a), r.uniform(-.30, .42), np.cos(a)); E.append((n/np.linalg.norm(n), r.uniform(.60, 1.05)))
    kl = [(r.uniform(-.8, .8)*L, r.uniform(-.35, .35), r.uniform(.05, .16)) for _ in range(9)]
    def grob(p):
        q = p+np.stack([noise(p, .33, 3, seed=s), .4*noise(p, .4, 2, seed=s+1), noise(p, .33, 3, seed=s+2)], 1)*.75; x, y, z = X(q); d = np.sqrt((x/L)**2+(z/T_)**2+(np.maximum(y, 0)/H)**2+1e-6)-1; d = d*min(T_, H)*.85
        c = (q-V(0, H*.35, 0))/V(L, H*.72, T_)
        for n, o in E: d = smax(d, ((c@n)-o)*min(L, T_)*.9, .10)
        return d, q
    def f(p):
        d, q = grob(p); x, y, z = X(q); t = y/.95+.30*np.sin(y*.9+s)+.45*noise(p, .4, 3, seed=s+4)+.16*x; j = np.floor(t); u = t-j; k = hsh(j, s)
        d = d-.17*(k-.5)-.06*st(0, .30, u)*st(1., .86, u)+.055*np.exp(-(np.minimum(u, 1-u)/.03)**2)                       # Schichten, dazwischen ausgewittert
        b = x/(.9+.7*k)+k*7+.35*noise(p, .9, 2, seed=s+6); i = np.floor(b); v = b-i; d = d-.20*(hsh(i, j, s)-.5)+.07*np.exp(-(np.minimum(v, 1-v)/.05)**2)   # Blöcke
        for c, sl, w in kl: d = d+.55*np.exp(-((x-c-sl*y+.25*noise(p, .8, 3, seed=s+7))/w)**2)
        return np.maximum(d+.13*noise(p, 1.5, 4, .55, seed=s+8)+.05*ab(noise(p, 4.3, 3, .6, seed=s+9))+.014*noise(p, 15, 3, seed=s+3), -.8-y)*.72
    def col(P, N, C): C[:, 1] = .97*st(.50, .80, N[:, 1]+.22*noise(P, 1.3, 3, seed=s)); C[:, 2] = .5+.5*noise(P, .7, 4, seed=s+5)
    return [ganz(tl(f, (-L-1.2, -.8, -T_-1.2), (L+1.2, H+1.2, T_+1.2), .042, 'klippe', col))]
def eisfall():
    """Gefrorener Wasserfall, 9 m hoch, lehnt an der Wand (Rückseite −z)"""
    r = np.random.RandomState(5); K = []
    for i in range(46):
        x = r.normal()*1.35; o = 8.6+r.uniform(-.5, .5); l = r.uniform(2.2, 9.4) if i > 14 else 9.4; K.append((x, r.uniform(-.25, .45)+.25*np.exp(-x*x), o, l, r.uniform(.10, .30)))
    def f(p):
        x, y, z = X(p); d = N9(p); vor = .9*st(8.8, 5.5, y)+.9*st(4.4, 1.2, y)
        for a, b, o, l, q in K: h = np.clip((o-y)/l, 0, 1); w = q*(1.1-.85*h**1.6)+.02; d = smin(d, np.maximum(np.hypot(x-a-.10*np.sin(y*.9+a*4), z-b-vor)-w, np.maximum(y-o-.1, o-l-y)*.7), .16)
        for yy, zz, w in ((.05, 2.3, 2.2), (4.25, 1.15, 1.6)): d = smin(d, ell(p, (0, yy, zz), (w, .45, .9)), .5)
        a = np.arctan2(z-vor, x); return (d+.035*np.sin(y*9+3*noise(p, 1.4, 3))*.8+.05*noise(p, 2.4, 3, seed=3)+.008*noise(p, 16, 2)+.02*np.sin(x*16+2*noise(p, 1, 2)))*.8
    return [tl(f, (-4, -.4, -.8), (4, 9.4, 3.6), .036, 'eisfall', lambda P, N, C: C.__setitem__((slice(None), 1), .9*st(.55, .85, N[:, 1])))]

# ---------------------------------------------------------------- Windmühle
def muehle():
    """Bockmühle auf Steinsockel. Achse bei (0, 8.6, 2.35), Flügel sind ein eigenes Modell"""
    def fuss(p): x, y, z = X(p); r = np.hypot(x, z); R = 2.75-.16*y; d = np.maximum(r-R, np.maximum(y-3.0, -.8-y)); d, _ = quader(d, np.arctan2(z, x)*2.6, y, 5, .72, .40, .045); d = np.minimum(d, np.maximum(ab(r-2.42)-.24, ab(y-3.05)-.10)); d = np.maximum(d, -np.maximum(np.maximum(ab(x)-.55, y-2.0), 1.5-z)); return rau(d, p, 9, .022)
    hw = lambda y: 1.95-.095*(y-3)
    def rumpf(p):
        x, y, z = X(p); w = hw(y); m = np.maximum(ab(x), ab(z)); u = np.where(ab(x) > ab(z), z, x); k = hsh(np.floor(u/.21), np.sign(x), np.sign(z)); d = np.maximum(m-w-.022*k+.03*fuge(u, .21, .008), np.maximum(3.05-y, y-8.0))
        for sx in (-1, 1):
            for sz in (-1, 1): d = np.minimum(d, np.maximum(np.maximum(ab(x-sx*w), ab(z-sz*w))-.11, np.maximum(3.0-y, y-8.05)))
        for yy in (3.15, 5.5, 7.95): d = np.minimum(d, np.maximum(ab(m-w-.02)-.09, ab(y-yy)-.10))
        for fx, fy in ((0, 4.6), (-.75, 6.6), (.75, 6.6)): q = np.maximum(ab(x-fx)-.34, ab(y-fy)-.42); d = np.maximum(d, -np.maximum(q, ab(z-w)-.16)); d = np.minimum(d, np.maximum(np.maximum(np.maximum(ab(x-fx)-.44, ab(y-fy)-.52), -q), ab(z-w)-.13)); d = np.minimum(d, np.maximum(np.maximum(np.minimum(ab(x-fx), ab(y-fy))-.02, q), ab(z-w+.05)-.02))
        d = np.minimum(d, np.maximum(np.hypot(x, y-8.6)-.19, ab(z-1.1)-1.3)); d = np.minimum(d, np.maximum(np.maximum(ab(x)-.58, ab(y-1.0)-1.02), ab(z-2.42)-.05)+.02*fuge(x+.07, .19))
        return d+maser(p, 1, 4, .007)
    n = lambda p: (ab(p[:, 0])*.80+(p[:, 1]-10.55)*.60, ab(p[:, 0])*.60-(p[:, 1]-10.55)*.80)
    def dach(p): z = p[:, 2]; a, t = n(p); j = np.floor(t/.24); u = z/.17+.5*(j % 2); i = np.floor(u); return np.maximum(np.maximum(a-.04-.03*(t/.24-j)-.014*hsh(i, j)+.022*np.exp(-(np.minimum(u-i, 1-u+i)*.17/.007)**2), -a-.05)*.8, np.maximum(ab(z)-2.35-.04*hsh(j, 3), t-3.05))
    def giebel(p): x, y, z = X(p); a, t = n(p); return np.maximum(np.maximum(ab(ab(z)-1.62)-.05+.02*fuge(x, .2), a+.02), 7.9-y)+maser(p, 1, 6)
    def schn(p): z = p[:, 2]; a, t = n(p); return np.maximum(smax(a-.24-.10*noise(p, .8, 4, seed=2), smax(ab(z)-2.45, t-3.12, .2), .2), .05-a)*.8
    glas = lambda p: np.minimum.reduce([box(p, (fx, fy, hw(fy)-.08), (.36, .44, .030)) for fx, fy in ((0, 4.6), (-.75, 6.6), (.75, 6.6))])
    return [tl(fuss, (-3.1, -.8, -3.1), (3.1, 3.3, 3.1), .022, 'burgstein', schnee()), tl(rumpf, (-2.3, -.1, -2.3), (2.3, 9, 2.7), .016, 'balken', varia()), tl(giebel, (-2.4, 7.8, -1.8), (2.4, 10.7, 1.8), .016, 'balken', varia()), tl(dach, (-2.7, 7.9, -2.6), (2.7, 10.8, 2.6), .017, 'schindel', varia()),
            tl(schn, (-2.9, 7.9, -2.8), (2.9, 11.2, 2.8), .035, 'schneedecke'), tl(glas, (-1.3, 4, 1.2), (1.3, 7.2, 2.2), .018, 'fenster')]
def fluegel():
    """Vier Flügel mit halb gerefftem Tuch, Achse z, Mitte (0,0,0)"""
    A = [rot('z', 90*i+8) for i in range(4)]
    def holz(p):
        d = np.maximum(np.hypot(p[:, 0], p[:, 1])-.30, ab(p[:, 2])-.24)
        for M in A:
            q = p@M; x, y, z = X(q); d = np.minimum(d, np.maximum(np.maximum(ab(x), ab(z))-.105+.010*y, np.maximum(-y, y-5.9))); s = np.maximum(.95-y, y-5.75)
            for xx in (.52, 1.05): d = np.minimum(d, np.maximum(np.maximum(ab(x-xx)-.026, ab(z-.10*xx)-.022), s))
            d = np.minimum(d, np.maximum(np.maximum(ab(np.mod(y, .40)-.20)-.024, ab(z-.10*x)-.02), np.maximum(s, np.maximum(-.06-x, x-1.09))))
        return d+maser(p, 1, 3, .005)
    P = [tl(holz, (-6.1, -6.1, -.3), (6.1, 6.1, .3), .017, 'altes_holz', varia())]
    for i, M in enumerate(A):
        r = np.random.RandomState(i); a = r.uniform(0, 9, 3); b = r.uniform(.62, .95)
        def pos(u, v): y = 1.05+4.6*v*b; return np.stack([.06+1.02*u, y, .045+.10*u+.10*np.sin(u*np.pi)*(.4+np.sin(v*7+a[0])**2)+.02*np.sin(u*19+a[1])], 1)@M.T
        Q, N, T, uv, u, v = cloth(pos, 120, 420, .006, (1.0, 4.6), i, lambda u: .93+.05*np.sin(u*17+a[2])); C = np.tile(V(1, 0, .5, 0), (len(Q), 1)); C[:, 2] = .5+.4*noise(Q, 1.5, 3); P.append(skraw.Part('segel', Q, N, T, uv, C))
    return P

# ---------------------------------------------------------------- Drachenkopf, geschnitzt
def drachenkopf(p, s=1.):
    """Blick nach +z, Halsansatz bei (0,0,0), rund 0.7 m hoch"""
    p = p/s; q = np.stack([ab(p[:, 0]), p[:, 1], p[:, 2]], 1); x, y, z = X(q)
    d = poly(q, [(0, -.1, 0), (0, .18, -.03), (0, .36, .03), (0, .47, .15)], [.15, .135, .12, .12]); d = d+.012*ab(np.sin((y+.4*z)*30))*st(.45, .1, z+.3*y-.05)
    k = smin(ell(q, (0, .50, .20), (.115, .10, .16)), ell(q, (0, .485, .42), (.080, .062, .17)), .06); k = smin(k, ell(q, (.045, .53, .555), (.040, .038, .045)), .03); u = ell(q, (0, .375, .36), (.066, .032, .19), rot('x', 14)); d = smin(d, k, .06); d = smin(d, u, .035)
    d = np.minimum(d, ell(q, (.080, .555, .27), (.028, .030, .034))); d = smin(d, cone(q, (.05, .60, .30), (.12, .62, .17), .026, .020), .02); d = np.maximum(d, -ell(q, (.045, .545, .60), (.013, .011, .02)))
    for i in range(6): d = np.minimum(d, cone(q, (.058-.004*i, .448, .56-.055*i), (.058-.004*i, .405-.02*(i == 0), .555-.055*i), .012, .002))
    for i in range(4): d = np.minimum(d, cone(q, (.045, .40, .50-.06*i), (.045, .44, .50-.06*i), .010, .002))
    d = smin(d, poly(q, [(.07, .58, .12), (.12, .72, -.02), (.11, .84, -.20), (.15, .93, -.30)], [.034, .028, .018, .005]), .02); d = smin(d, cone(q, (.115, .80, -.12), (.19, .87, -.10), .016, .004), .01)
    for i in range(6): a = i/5; d = np.minimum(d, cone(q, (0, .56-.55*a, .02-.10*a+.03), (0, .66-.55*a, -.16-.10*a), .040, .004))
    for i in range(5): d = smin(d, cone(q, (.10, .47-.05*i, .08-.02*i), (.21, .50-.07*i, -.10-.02*i), .030, .003), .02)
    return (d+.0025*noise(p, 45, 2))*s
def mast():
    """Hoher Mast mit Drachenkopf und langem Wimpel"""
    H = 6.2
    def f(p): x, y, z = X(p); a = np.arctan2(z, x); d = np.maximum(np.hypot(x, z)-.13+.008*y+.012*ab(np.sin(a*4+y*5))*st(1.2, 1.4, y)*st(3.4, 3.2, y), np.maximum(-.6-y, y-H)); d = np.minimum(d, np.maximum(ab(np.hypot(x, z)-.13)-.035, ab(np.mod(y-1.1, 2.4)-.1)-.05)); d = np.minimum(d, seg(p, (0, H-1.0, 0), (1.5, H-.55, 0))[0]-.04); return np.minimum(d+maser(p, 1, 3, .005), drachenkopf(p-V(0, H-.02, 0), 1.25))
    gold = lambda p: np.maximum(np.hypot(p[:, 0], p[:, 2])-.165, ab(np.mod(p[:, 1]-1.1, 2.4)-.1)-.028)
    a = 2.1
    def pos(u, v): return np.stack([.12+1.3*u, H-.98+.44*u-2.9*v, .05+.10*np.sin(u*8+v*5+a)*(.3+v)+.25*v*v*np.sin(u*3+1)], 1)
    P, N, T, uv, u, v = cloth(pos, 260, 520, .005, (1.3, 2.9), 3, lambda u: .80+.18*ab(u-.5)*2+.02*np.sin(u*60)); C = np.tile(V(1, 0, .5, 0), (len(P), 1)); C[:, 3] = .30*v*v; C[:, 1] = .35*st(.3, .8, noise(P, 3, 4)+.3*(1-v))
    return [tl(f, (-.7, -.6, -.7), (1.7, H+1.3, 1.1), .0085, 'schnitzholz', varia()), tl(gold, (-.2, 1.0, -.2), (.2, 6.1, .2), .009, 'gold'), skraw.Part('fahne', P, N, T, uv, C)]
def tor():
    """Dorftor über der Straße, Durchfahrt 5 m, entlang x"""
    def f(p):
        x, y, z = X(p); q = ab(x); d = N9(p)
        for zz in (-.75, .75): d = np.minimum(d, np.maximum(np.hypot(q-2.95+.03*np.sin(y*1.3), z-zz)-.20+.006*y, np.maximum(-.8-y, y-4.9)))
        for yy, h in ((4.35, .17), (3.55, .11)): d = np.minimum(d, np.maximum(np.maximum(ab(y-yy-.05*np.cos(x*.6))-h, ab(ab(z)-.75)-.12), q-3.9))
        d = np.minimum(d, seg(np.stack([q, y, ab(z)], 1), (2.9, 2.4, .75), (1.3, 3.5, .75))[0]-.085); d = np.minimum(d, np.maximum(np.maximum(ab(np.mod(x+.6, 1.2)-.6)-.075, ab(z)-1.15), ab(y-4.60)-.08)); d = np.minimum(d, np.maximum(np.maximum(q-2.95, ab(z)-.05), ab(y-3.95)-.22)+.02*fuge(x, .24))
        for sx in (-1, 1): d = np.minimum(d, drachenkopf((p-V(sx*3.85, 4.2, .75))@rot('y', sx*62), 1.15))
        return d+maser(p, 0, 3, .006)
    n = lambda p: (ab(p[:, 2])*.62+(p[:, 1]-5.95)*.785, ab(p[:, 2])*.785-(p[:, 1]-5.95)*.62)
    def dach(p): x = p[:, 0]; a, t = n(p); j = np.floor(t/.22); u = x/.16+.5*(j % 2); i = np.floor(u); return np.maximum(np.maximum(a-.03-.028*(t/.22-j)-.012*hsh(i, j)+.02*np.exp(-(np.minimum(u-i, 1-u+i)*.16/.006)**2), -a-.05)*.8, np.maximum(ab(x)-4.15, t-2.05))
    schn = lambda p: np.maximum(smax(n(p)[0]-.26-.10*noise(p, .9, 4, seed=5), smax(ab(p[:, 0])-4.25, n(p)[1]-2.12, .18), .18), .04-n(p)[0])*.8
    return [tl(f, (-4.9, -.8, -1.4), (4.9, 5.5, 1.9), .015, 'schnitzholz', varia()), tl(dach, (-4.3, 4.4, -1.8), (4.3, 6.2, 1.8), .015, 'schindel', varia()), tl(schn, (-4.5, 4.4, -2.0), (4.5, 6.6, 2.0), .030, 'schneedecke')]+glaslaterne((-1.5, 2.95, 0), 1.35)+glaslaterne((1.5, 2.95, 0), 1.35)
def lichter(s, L=11., n=9):
    """Lichterkette entlang x, Enden bei (±L/2, 0, 0), hängt durch"""
    r = np.random.RandomState(s); sag = .75; Y = lambda x: -sag*(1-(2*x/L)**2); T_ = [((i+.5)/n-.5)*L for i in range(n)]; Rr = [r.uniform(.105, .15) for _ in T_]
    x = np.linspace(-L/2, L/2, 160); q, m, T, uv = tube(np.stack([x, Y(x), 0*x], 1).astype(F), np.full(160, .011), 8); P = [skraw.Part('grip', q, m, T, uv, np.tile(V(1, 0, .5, 0), (len(q), 1)))]
    def papier(p):
        d = N9(p)
        for c, R_ in zip(T_, Rr): q = p-V(c, Y(c)-.12-R_*.95, 0); d = np.minimum(d, ell(q, (0, 0, 0), (R_, R_*.92, R_))-.0045*ab(np.sin(q[:, 1]/R_*13)))
        return np.maximum(d, -.012-d)
    def kappe(p):
        d = N9(p)
        for c, R_ in zip(T_, Rr):
            q = p-V(c, Y(c)-.12-R_*.95, 0); rr = np.hypot(q[:, 0], q[:, 2])
            for yy in (.88, -.90): d = np.minimum(d, np.maximum(rr-R_*.42, ab(q[:, 1]-yy*R_)-.012))
            d = np.minimum(d, np.maximum(rr-.005, np.maximum(R_*.9-q[:, 1], q[:, 1]-R_*.95-.12))); d = np.minimum(d, np.maximum(rr-.016+.004*np.sin(q[:, 1]*300), ab(q[:, 1]+R_*1.35)-R_*.45))
        return d
    lo, hi = (-L/2, -1.5, -.2), (L/2, .1, .2)
    def gl(P_, N, C): c = np.array(T_)[np.argmin(ab(P_[:, 0:1]-np.array(T_)[None]), 1)]; C[:, 0] = 1; C[:, 1] = 0; C[:, 2] = np.clip(.95-.35*ab(P_[:, 1]-Y(c)+.24)/.13+.10*hsh(c), .3, 1)
    return P+[tl(papier, lo, hi, .0075, 'lampion', gl), tl(kappe, lo, hi, .0070, 'altes_holz')]

# ---------------------------------------------------------------- Kleinkram
def boot():
    """Ruderboot, im Eis festgefroren, voller Schnee. Bug zeigt nach +x"""
    def huelle(p, dick=0.): x, y, z = X(p); t = np.clip(x/2.3, -1, 1); w = .74*np.sqrt(np.maximum(1-ab(t)**2.6, 1e-4)); kiel = -.28+.30*ab(t)**3; h = .42+.26*ab(t)**2.4; v = np.clip((y-kiel)/(h-kiel), 0, 1); return np.maximum(np.maximum((ab(z)-w*v**.42)*.75, kiel-y), ab(x)-2.3)-dick, h, v
    def f(p):
        x, y, z = X(p); d, h, v = huelle(p); i, _, _ = huelle(p-V(0, .05, 0)); j = v*6; g = d-.016*(1-(j-np.floor(j))); g = np.maximum(np.maximum(g, -(i+.055)), y-h)
        g = np.minimum(g, np.maximum(np.maximum(ab(d+.02)-.05, ab(y-h)-.035), ab(x)-2.33)); s = np.mod(x+.25, .5)-.25; g = np.minimum(g, np.maximum(np.maximum(ab(d+.075)-.03, ab(s)-.03), y-h+.05))
        for xx in (-1.2, .1, 1.25): g = np.minimum(g, np.maximum(np.maximum(ab(x-xx)-.14, ab(y-.24)-.025), d+.03))
        g = np.minimum(g, np.maximum(np.maximum(ab(z)-.045, ab(x-2.32)-.07), np.maximum(-.2-y, y-1.02))); g = np.minimum(g, seg(p, (-1.4, .52, .30), (1.7, .60, -.35))[0]-.026); g = np.minimum(g, np.maximum(np.maximum(ab((p-V(1.7, .60, -.35))@V(-.2, 0, .98))-.09, ab(y-.61)-.012), ab(x-1.95)-.35))
        return g+maser(p, 0, 8, .004)
    def sn(p): d, h, v = huelle(p); return smax(d+.09, p[:, 1]-.12-.12*noise(p, 1.6, 3)-.16*ab(p[:, 0]/2.3)**2, .06)
    return [tl(f, (-2.5, -.4, -.95), (2.6, 1.1, .95), .0085, 'altes_holz', varia()), tl(sn, (-2.2, -.3, -.8), (2.2, .6, .8), .020, 'schneedecke')]
def schlitten():
    r = np.random.RandomState(3)
    def f(p):
        x, y, z = X(p); d = N9(p); q = np.stack([x, y, ab(z)], 1); d = np.minimum(d, poly(q, [(-1.1, .04, .38), (.9, .04, .38), (1.25, .16, .38), (1.38, .38, .36), (1.28, .50, .34)], .030))
        for xx in (-.85, -.1, .65): d = np.minimum(d, cone(q, (xx, .05, .38), (xx, .34, .33), .026, .026)); d = np.minimum(d, box(p, (xx, .33, 0), (.035, .028, .42), .008))
        d = np.minimum(d, np.maximum(np.maximum(ab(y-.375)-.016, ab(z)-.40), ab(x+.10)-1.0)+.010*fuge(z, .135, .005)); d = np.minimum(d, seg(p, (1.28, .50, -.34), (1.28, .50, .34))[0]-.022); return d+maser(p, 0, 5, .003)
    S = [((-.62, .60, -.10), (.34, .25, .30), 8), ((.02, .58, .10), (.33, .23, .27), -14), ((-.30, .88, .02), (.32, .22, .28), 24), ((.52, .55, -.05), (.20, .19, .25), 5)]
    def sack(p):
        d = N9(p)
        for c, h, a in S: q = (p-V(*c))@rot('y', a); e = box(q, (0, 0, 0), h, .13)+.022*noise(q, 4.2, 3, seed=int(a)+30)+.010*ab(noise(q, V(3, 11, 11), 2, seed=2)); d = smin(d, e, .02)
        return d
    seil = lambda p: np.maximum(ab(sack(p)-.006)-.011, np.minimum(ab(np.mod(p[:, 0]+.21, .42)-.21), ab(p[:, 2]-.05-.3*p[:, 0]))-.012)
    zug = [(1.33, .42, -.3), (1.9, .22, -.1), (2.5, .03, .12), (3.1, .015, .4)]
    return [tl(f, (-1.2, 0, -.5), (1.5, .6, .5), .0070, 'altes_holz', varia()), tl(sack, (-1.1, .3, -.55), (.85, 1.25, .55), .0085, 'sack', schnee(.5, .85, .8)), tl(lambda p: np.minimum(seil(p), poly(p, zug, .012)), (-1.1, 0, -.6), (3.2, 1.3, .6), .0062, 'grip')]
def fischgestell():
    r = np.random.RandomState(9); K = [(-1.55+3.1*i/16+r.uniform(-.03, .03), zz, yy, r.uniform(.17, .25), r.uniform(-14, 14)) for zz, yy in ((-.28, 1.78), (.28, 1.78), (0, 2.16)) for i in range(17)]
    def holz(p):
        q = np.stack([ab(p[:, 0]), p[:, 1], ab(p[:, 2])], 1); d = cone(q, (1.78, -.3, .72), (1.70, 2.35, -.12), .045, .035)
        for zz, yy in ((-.28, 1.80), (.28, 1.80), (0, 2.18)): d = np.minimum(d, seg(p, (-1.95, yy, zz), (1.95, yy+.02, zz))[0]-.026)
        d = np.minimum(d, seg(q, (1.74, 1.0, 0), (1.74, 1.0, .5))[0]-.026); return d+maser(p, 0, 7, .004)
    def fisch(p):
        d = N9(p)
        for x0, zz, yy, l, a in K:
            m = (ab(p[:, 0]-x0) < .2) & (ab(p[:, 2]-zz) < .2)
            if not m.any(): continue
            q = (p[m]-V(x0, yy-.10, zz))@rot('y', a); x, y, z = X(q); t = -y/l; b = np.sqrt(np.maximum(1-((t-.75)/.95)**2, 0)); k = np.maximum(np.maximum(np.sqrt((x/(.055*b+.004))**2+(z/(.026*b+.003))**2)-1, 0)*.02+np.where(np.sqrt((x/(.055*b+.004))**2+(z/(.026*b+.003))**2) < 1, -.01, 0), np.maximum(-t, t-1.7)*l)
            fl = np.maximum(np.maximum(ab(z)-.004, ab(x)-.012-.05*st(1.55, 2.0, t)), np.maximum(1.5-t, t-2.0)*l); s = np.maximum(np.hypot(x, z)-.004, np.maximum(y-.10, -y)); d[m] = np.minimum(d[m], np.minimum.reduce([k, fl, s]))
        return d
    return [tl(holz, (-2.0, -.3, -.8), (2.0, 2.45, .8), .0085, 'altes_holz', varia()), tl(fisch, (-1.8, 1.0, -.5), (1.8, 2.25, .5), .0055, 'fisch', varia())]
def stumpf():
    """Hackklotz mit Axt, drumherum Scheite"""
    f = lambda p: smax(np.hypot(p[:, 0], p[:, 2])-.27-.03*np.sin(np.arctan2(p[:, 2], p[:, 0])*7)-.10*st(.18, -.1, p[:, 1]), np.maximum(p[:, 1]-.46-.03*p[:, 0], -.3-p[:, 1]), .02)+.010*noise(p, V(24, 3, 24), 3)
    stiel = lambda p: poly(p, [(.02, .56, 0), (-.25, .78, .03), (-.55, .93, .05)], [.017, .015, .020])+maser(p, 0, 2, .002)
    def kopf(p): q = (p-V(.06, .54, 0))@rot('z', 38); x, y, z = X(q); return np.maximum(np.maximum(ab(y+.03)-.06-.55*np.maximum(x-.0, 0)*.4, ab(x-.03)-.11), (ab(z)-.024+.20*np.maximum(x, 0))*.9)
    r = np.random.RandomState(4); K = [(V(np.cos(a)*q, .06+.02*(i % 3), np.sin(a)*q), rot('y', r.uniform(0, 180)), r.uniform(.05, .085)) for i, (a, q) in enumerate(zip(r.uniform(0, 6.28, 11), r.uniform(.45, 1.0, 11)))]
    def scheit(p):
        d = N9(p)
        for c, M, w in K: q = (p-c)@M; x, y, z = X(q); d = np.minimum(d, np.maximum(np.maximum(np.hypot(y, z)-w, (y*.8+z*.6)-w*.3), ab(x)-.22))
        return d+maser(p, 0, 3, .005)
    return [tl(f, (-.5, -.3, -.5), (.5, .55, .5), .0075, 'blockholz', schnee()), tl(stiel, (-.65, .45, -.1), (.1, 1.0, .12), .0040, 'altes_holz'), tl(kopf, (-.15, .35, -.05), (.25, .7, .05), .0035, 'altes_eisen'), tl(scheit, (-1.3, -.05, -1.3), (1.3, .25, 1.3), .0070, 'balken', varia())]
def schaf(s):
    r = np.random.RandomState(s); frisst = s % 2; ko = V(0, .34, .60) if frisst else V(0, .92, .52)
    kern = lambda q: smin(ell(q, (0, .63, -.05), (.29, .30, .47)), ell(q, (0, .70, .28), (.17, .19, .22)), .12)
    def wolle(p):
        q = np.stack([p[:, 0], p[:, 1], p[:, 2]], 1); d = smin(kern(q), cone(q, (0, .78, .30), tuple(ko+V(0, .03, -.13)), .15, .10), .08); d = smin(d, ell(q, tuple(ko+V(0, .09, -.06)), (.075, .06, .08)), .05); d = smin(d, ell(q, (0, .60, -.50), (.05, .12, .05)), .05)
        return d-.022*ab(np.sin(p[:, 0]*46+3*noise(p, 9, 2, seed=s))*np.sin(p[:, 1]*46+3*noise(p, 9, 2, seed=s+1))*np.sin(p[:, 2]*46+3*noise(p, 9, 2, seed=s+2)))**.6-.012*noise(p, 14, 3, seed=s)
    M = rot('x', 48 if frisst else 14)
    def haut(p):
        q = np.stack([ab(p[:, 0]), p[:, 1], p[:, 2]], 1); k = (q-ko)@M; d = smin(ell(k, (0, 0, .02), (.068, .078, .12)), ell(k, (0, -.022, .13), (.045, .046, .075)), .04); d = smin(d, ell(k, (.105, .035, -.04), (.062, .018, .030)), .02); d = np.maximum(d, -ell(k, (.018, -.012, .20), (.008, .006, .015)))
        for z0, b in ((.26, 0), (-.34, -.04)): d = np.minimum(d, poly(q, [(.13, .50, z0), (.13, .28, z0+b), (.13, .06, z0+.01)], [.052, .026, .022])); d = np.minimum(d, ell(q, (.13, .03, z0+.025), (.032, .035, .045)))
        return d+.0015*noise(p, 40, 2)
    auge = lambda p: ball((np.stack([ab(p[:, 0]), p[:, 1], p[:, 2]], 1)-ko)@M, (.058, .022, .062), .013)
    return [tl(wolle, (-.42, .2, -.7), (.42, 1.15, .75), .0085, 'wolle', schnee(.55, .95, .45)), tl(haut, (-.25, -.02, -.5), (.25, 1.15, .95), .0050, 'schafhaut'), tl(auge, (-.1, .2, .4), (.1, 1.1, .8), .0040, 'schafauge')]

J = dict(klippe0=lambda: klippe(3, 4.6, 6.5, 2.6), klippe1=lambda: klippe(14, 3.4, 8.5, 2.7), klippe2=lambda: klippe(27, 5.4, 4.6, 3.0), eisfall=eisfall, muehle=muehle, fluegel=fluegel, mast=mast, holztor=tor, lichter0=lambda: lichter(1), lichter1=lambda: lichter(5, 14., 11), boot=boot, schlitten=schlitten, fischgestell=fischgestell, stumpf=stumpf, schaf0=lambda: schaf(2), schaf1=lambda: schaf(5))
def job(n): t = time.time(); p = J[n](); skraw.write(os.path.join(OUT, n+'.skraw'), p); return n, time.time()-t, sum(len(x.tris) for x in p)
if __name__ == '__main__': lauf(J, job)
