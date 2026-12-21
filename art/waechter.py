"""Der Frostwächter: Plattenrüstung, Kettenhemd, Hörnerhelm mit Eiskrone, Fellmantel, zerrissener Umhang, Eis im Stahl.
Maße wie eine 1,80-m-Figur, im Spiel 1,8-fach vergrößert. Aufruf: python art/waechter.py [Teile, die neu gebaut werden sollen]"""
import sys
from figure import *

R = Rig(sh=(.262, 1.500, .02), arm=(.315, .290), hip=.125, head=1.600, chest=1.27, neck=1.53)
TR = trunk([(.80, .180, .130, .0), (.92, .192, .135, .0), (1.02, .172, .122, .004), (1.12, .168, .120, .010), (1.26, .208, .146, .018), (1.38, .236, .156, .022), (1.47, .222, .138, .024), (1.52, .150, .105, .022), (1.56, .085, .078, .016), (1.62, .068, .068, .01)])
TOP = ['hips', 'spine', 'chest', 'neck', 'clav', 'arm']
W_ = lambda names, k=.06: (lambda P: R.weights(P, names, k))

def sheet_uv(c, r): return np.repeat(np.linspace(0, 1, c), r+1), np.tile(np.linspace(0, 1, r+1), c)
def cape_pos(u, v, folds=True):
    a = (u-.5)*2; th = a*(1.60-.40*st(0, .5, v)); w = st(0, .35, v); r = .235+.17*w+.10*v; y = 1.505-.05*a**2*(1-w)-1.20*v; x = np.sin(th)*r*1.12; z = np.cos(th)*r*.86+.035+.05*v
    if folds:
        s = noise(np.stack([u*3, v*1.2, 0*u], 1), 1, 2, seed=15); k = st(.02, .5, v)*(.016+.022*v); f = np.cos(u*2*np.pi*7+s*3.5+v)+.35*np.cos(u*2*np.pi*17+s*6); e = noise(np.stack([u*22, v*26, 0*u], 1), 1, 3, seed=16)*.004+noise(np.stack([u*60, v*70, 0*u], 1), 1, 2, seed=8)*.0013
        x = x+np.sin(th)*(f*k+e); z = z+np.cos(th)*(f*k+e)
    return np.stack([x, y, z], 1).astype(F)
CC, CR = 7, 6; R.sheet('cape', 'chest', cape_pos(*sheet_uv(CC, CR), False).reshape(CC, CR+1, 3))
SC, SR = 12, 3
def ring(th, v): r = .205+.075*v; return np.stack([np.sin(th)*r*1.02, 1.0-.40*v, -np.cos(th)*r*.80], 1).astype(F)
R.sheet('skirt', 'hips', ring(np.repeat(np.arange(SC)/SC*2*np.pi, SR+1), np.tile(np.linspace(0, 1, SR+1), SC)).reshape(SC, SR+1, 3))
def tab_pos(u, v, folds=True):
    x = (u-.5)*(.215+.05*v); y = 1.005-.62*v; z = -(.176+.055*st(0, .6, v)+.02*v)+x*x*1.1
    if folds: z = z+np.cos(u*2*np.pi*3.2+noise(np.stack([u*2, v*2, 0*u], 1), 1, 2)*2)*.010*st(.05, .5, v)+noise(np.stack([u*20, v*50, 0*u], 1), 1, 3, seed=4)*.0025
    return np.stack([x, y, z], 1).astype(F)
R.sheet('tab', 'hips', tab_pos(*sheet_uv(3, 4), False).reshape(3, 5, 3))

def arm(p, prof): return limb(p, R.A-R.d*.02, R.W, prof)
def wear(p): return noise(p, 13, 3, seed=31)*.0022+noise(p, 55, 2, seed=32)*.0007
def dents(p): return .004*np.clip(noise(p, 21, 1, seed=33)-.45, 0, 1)+.0016*st(.965, 1, 1-np.abs(noise(p, V(9, 38, 11), 1, seed=34)))
def frost(P, N, C, a=.5): C[:, 3] = a*st(.52, .80, noise(P, 8, 4, .6, seed=40)*.5+.5+.18*N[:, 1])

@part('f', 'f_chain')
def kette():
    def f(p):
        q = mirror(p); d = smin(TR(p, .004), arm(q, [(0, .092), (.3, .080), (.5, .066), (1, .050)]), .07); d = smax(smax(d, .92-p[:, 1], .01), (q-R.W)@R.d, .01); l = smin(limb(q, R.H+V(0, .02, 0), R.N, [(0, .112), (.4, .100), (1, .072)]), limb(q, R.N, R.F, [(0, .072), (.3, .070), (1, .055)]), .03); return smin(d, l, .03)+noise(p, V(7, 22, 7), 2, seed=2)*.004
    return solid(f, (-.72, .12, -.18), (.72, 1.64, .20), .0032, W_(TOP+['fore', 'leg', 'shin'], .08))

@part('f', 'f_chain')
def schurz():
    pos = lambda u, v: ring(u*2*np.pi, v)*(1+V(1, 0, 1)*(np.cos(u*2*np.pi*13+noise(np.stack([u*9, v*2, 0*u], 1), 1, 2)*2)*.05*v)[:, None])
    P, N, T, uv, u, v = cloth(pos, 560, 160, .007, (1.6, .40), 1, lambda u: .97+.03*np.sign(np.sin(u*2*np.pi*36))); J, W = R.sheet_weights('skirt', u % 1., v, True); J, W = R.blend(R.weights(P, ['hips'], .1), (J, W), st(.0, .25, v)); C = np.stack([.5+.5*st(0, .9, v), .35*st(.9, 1, v), .5+0*u, 0*u], 1); return skraw.Part(None, P, N, T, uv, C, J, W)

@part('f', 'f_iron')
def harnisch():
    def f(p):
        q = mirror(p); x, y, z = p[:, 0], p[:, 1], p[:, 2]; ax = q[:, 0]; front = st(.02, -.06, z)
        s = smin(TR(p, .028), ell(q, (.095, 1.375, -.075), (.115, .100, .105)), .06)-front*.022*np.exp(-(ax/.030)**2)*st(1.12, 1.3, y)+wear(p)+dents(p)
        # Rippen, Zierlinien und Runenband
        for k in (.060, .118): s = s-.0032*np.exp(-((ax-k-.16*(y-1.12)*(y > 1.12))/.0055)**2)*st(1.08, 1.12, y)*st(1.46, 1.40, y)
        s = groove(s, y-1.455-.05*ax, .0035, .0035); s = groove(s, y-1.428-.05*ax, .0035, .0035); a = np.arctan2(x, -z); s = s+.0022*((np.abs(((a*22) % 1)-.5) < .13) | (np.abs(((a*22+y*31) % 1)-.5) < .09))*(np.abs(y-1.4415-.05*ax) < .009)
        reg = smax(1.085-.05*np.exp(-(ax/.06)**2)*(z < 0)-y, y-1.500, .015); reg = smax(reg, -cone(q, R.A-V(.02, 0, 0), R.A+R.d*.3, .090, .115), .015); reg = smax(reg, -ell(p, (0, 1.56, -.01), (.112, .085, .125)), .012); reg = smax(reg, -(ball(p, (0, 1.315, -.200), .047)), .006); d = plate(s, reg, .006, .006, .009)
        # Bauchreifen
        for i in range(4):
            yy = 1.085-.052*i; e = TR(p, .024+.008*i+.10*(yy-y))+wear(p); d = np.minimum(d, plate(e, smax(smax(yy-.040-y, y-yy-.018, .004), -(ell(p, (0, .90, -.2), (.03, .02, .05))), .004), .0045, .0035, .006)); a2 = np.abs(((a*9/np.pi+.5) % 1)-.5)*.1
        # Kragen
        d = np.minimum(d, plate(cone(p, (0, 1.50, .02), (0, 1.60, .005), .135, .098)+wear(p), smax(1.505-y, y-1.590+.10*np.clip(-z, 0, 1), .01), .005, .005, .007)); return d
    def f2(p):
        d = f(p); q = mirror(p); c = V(0, 1.315, -.195); L = p-c; r = np.sqrt(L[:, 0]**2+L[:, 1]**2); return np.minimum(d, plate(TR(p, .046), np.abs(r-.056)-.011-.006*np.cos(np.arctan2(L[:, 1], L[:, 0])*8), .008, .003, .005)+(p[:, 2] > 0)*.5)
    return solid(f2, (-.33, .87, -.27), (.33, 1.64, .24), .0024, W_(['hips', 'spine', 'chest', 'neck'], .05), col=lambda P, N, C: frost(P, N, C, .55))
@part('f', 'f_glut')
def kern(): return solid(lambda p: ell(p, (0, 1.315, -.176), (.046, .046, .026))+noise(p, 40, 2)*.004-.004*np.abs(noise(p, 90, 1)), (-.07, 1.25, -.22), (.07, 1.38, -.13), .0014, W_(['spine', 'chest'], .05))

@part('f', 'f_iron')
def schultern():
    def f(p):
        q = mirror(p); big = np.where(p[:, 0] > 0, 1.0, .93)[:]; q2 = (q-R.A)/big[:, None]+R.A; h = (q2-R.A)@R.d; d = None; up = V(.8, .6, 0)
        for i in range(5):
            c = R.A+R.d*(-.012+.046*i)+V(.010, 0, 0); r = .158-.012*i; s = ell(q2, c, (r, r*.94, r*1.02), None)+wear(p)+dents(p); reg = smax(smax(-(h+.115-.050*i) if i else -(h+.17), h-.022-.050*i-.012*np.cos(np.arctan2(q2[:, 2], (q2-R.A)@up)*2), .006), R.A[0]-.090-q2[:, 0], .012); k = plate(s, reg, .0055, .0055, .008); d = k if d is None else np.minimum(d, k)
        # Wulst und Dornen
        a = np.arctan2(q2[:, 2], (q2-R.A)@up); d = smin(d, torus(q2, R.A+V(-.035, .055, 0), .150, .010, look((.55, .83, 0)))+.004*np.cos(a*30), .006)
        for zz, L in ((-.075, .085), (0, .12), (.075, .085)): c = R.A+V(.075, .125-abs(zz)*.25, zz); d = smin(d, cone(q2, c, c+V(.62, .78, zz*4)*L, .020, .0015), .012)
        return d*big
    return solid(f, (-.62, 1.20, -.20), (.62, 1.80, .24), .0025, W_(['clav', 'arm'], .05), env=lambda p: TR(p, .03), col=lambda P, N, C: frost(P, N, C, .7))

@part('f', 'f_iron')
def arme():
    a, b = R.E+R.d*.035, R.W+R.d*.012; L = np.linalg.norm(b-a)
    def f(p):
        q = mirror(p); h = (q-a)@R.d; o = -((q-a)@R.inw); th = np.arctan2(q[:, 2], o); s = limb(q, a, b, [(0, .082), (.35, .080), (.8, .062), (1, .074)])+wear(p)+dents(p); s = s-.0028*np.exp(-(np.abs(np.abs(th)-.75)/.10)**2); d = plate(s, smax(-h, h-L, .01), .0055, .0055, .008)
        for t in (.08, .72): d = np.minimum(d, plate(s-.004, np.abs(h-L*t)-.011, .004, .002, .004))
        # Ellbogen: Kachel mit Fächer
        e = q-R.E; k = ell(q, R.E-R.inw*.004, (.086, .080, .090), None)+wear(p); d = np.minimum(d, plate(k, smax(np.abs(e@R.d)-.052, (e@R.inw)-.030, .01), .0055, .005, .007)); d = np.minimum(d, box(e, -R.inw*.060+V(0, 0, 0), (.060, .010, .062), .008, np.stack([R.d, -R.inw, V(0, 0, 1)], 1))+.004*np.cos(np.arctan2(e[:, 2], e@R.d)*9)*0); d = smin(d, cone(q, R.E-R.inw*.070, R.E-R.inw*.135+R.d*-.02, .020, .0015), .012)
        # Oberarm
        u = (q-R.A)@R.d; d = np.minimum(d, plate(limb(q, R.A, R.E, [(0, .100), (1, .082)])+wear(p), smax(.155-u, u-.268, .006), .005, .0045, .006)); return d
    return solid(f, (-.74, .88, -.12), (.74, 1.42, .15), .0022, W_(['arm', 'fore', 'hand'], .035), col=lambda P, N, C: frost(P, N, C, .55))
@part('f', 'f_iron')
def faeuste():
    def f(p):
        q = mirror(p); q = R.W+(q-R.W)/1.22; return hand(R, q, 1.12, True)*1.22+noise(p, 50, 2)*.0008
    return solid(f, (-.80, .74, -.12), (.80, 1.02, .13), .0017, W_(['hand', 'fingers'], .03), col=lambda P, N, C: frost(P, N, C, .3))

@part('f', 'f_iron')
def beine():
    def f(p):
        q = mirror(p); x, y, z = q[:, 0], q[:, 1], q[:, 2]; w = wear(p)+dents(p); s = limb(q, R.H, R.N, [(0, .128), (.4, .118), (1, .090)])+w; s = s-.004*np.exp(-((x-R.H[0])/.016)**2)*(z < 0); reg = smax(smax(y-.855+.9*np.clip(R.H[0]-x, 0, 1), .560-y, .01), z-.060, .01); d = plate(s, reg, .0055, .005, .007)
        k = ell(q, R.N+V(0, .01, -.012), (.086, .086, .098))+w; d = np.minimum(d, plate(k, smax(np.abs(y-R.N[1]-.01)-.058, z-.035, .01), .006, .0055, .008)); d = smin(d, cone(q, R.N+V(0, .015, -.105), R.N+V(0, .040, -.165), .022, .0015), .014); fan = box(q, R.N+V(.088, .01, .01), (.008, .052, .050), .007); d = np.minimum(d, fan)
        g = limb(q, V(R.N[0], .44, 0), R.F, [(0, .090), (.35, .090), (.85, .066), (1, .074)])+w; g = g-.006*np.exp(-((x-R.F[0])/.012)**2)*(z < 0); d = np.minimum(d, plate(g, smax(.105-y, y-.445, .01), .0055, .0055, .008))
        for yy in (.16, .40): d = np.minimum(d, plate(g-.004, np.abs(y-yy)-.011, .004, .002, .004))
        # Hüftplatten
        t = TR(p, .062+.22*np.clip(.98-y, 0, 1))+w; a = np.arctan2(x, -z);
        for i in range(3): d = np.minimum(d, plate(t-.004*i, smax(smax(np.abs(a-1.05)-.50+.04*i, y-(.985-.055*i), .01), (.905-.060*i)-y+.03*np.abs(a-1.05), .01), .005, .005, .007))
        # Schuhe aus Reifen
        fx = x-R.F[0]+(z+.02)*.12; Q = np.stack([fx, y, z], 1); ft = smin(smin(ell(Q, (0, .070, .035), (.060, .068, .070)), ell(Q, (0, .052, -.09), (.062, .052, .10)), .05), cone(Q, (0, .035, -.14), (.004, .026, -.235), .040, .010), .035); ft = ft+w-.003*np.abs(np.sin(z*62))*(z < .02); return np.minimum(d, smax(ft, .004-y, .006))
    def col(P, N, C): frost(P, N, C, .5); C[:, 1] = st(.12, .0, P[:, 1]+noise(P, 25, 3, seed=2)*.06)
    return solid(f, (-.34, -.004, -.28), (.34, 1.0, .20), .0026, W_(['hips', 'leg', 'shin', 'foot', 'toe'], .035), col=col)

HC = V(0, 1.700, -.004)
@part('f', 'f_iron')
def helm():
    def f(p):
        q = mirror(p); x, y, z = p[:, 0], p[:, 1], p[:, 2]; ax = q[:, 0]; s = smin(ell(p, HC, (.102, .128, .122)), ell(p, HC+V(0, -.075, -.045), (.078, .095, .080)), .05); s = s-.012*np.exp(-(ax/.010)**2)*(z < .02)*st(1.60, 1.66, y)-.009*np.exp(-(ax/.012)**2)*(z >= .02); s = s+wear(p)*.7+dents(p)
        s = s-.006*np.exp(-((y-1.728-.12*ax)/.009)**2)*st(.05, -.02, z); n = np.maximum(1.585-y+.35*np.clip(ax-.02, 0, 1)*(z < 0), -99); d = plate(s, n, .007, .005, .008)
        eye = box(q-V(.043, 1.704, -.10), (0, 0, 0), (.029, .0085, .06), .006, rot('z', 13)); d = smax(d, -eye, .004); d = smax(d, -box(p, (0, 1.625, -.13), (.0045, .052, .05), .003), .003)
        for i in range(4): d = np.maximum(d, -cone(q, (.026+.012*i, 1.655-.013*i, -.2), (.026+.012*i, 1.655-.013*i, 0), .0040, .0040))
        for i in range(7): t = (i-3)/3; d = np.minimum(d, ell(p, HC+V(np.sin(t*1.5)*.110, .050+.01*np.cos(t*2), -np.cos(t*1.5)*.120), (.007, .007, .007)))
        return d
    return solid(f, (-.14, 1.55, -.19), (.14, 1.86, .15), .0017, W_(['head']), col=lambda P, N, C: frost(P, N, C, .6))
@part('f', 'f_dunkel')
def gesicht(): return solid(lambda p: ell(p, HC+V(0, -.02, .0), (.085, .110, .100)), (-.1, 1.55, -.12), (.1, 1.80, .12), .004, W_(['head']))
@part('f', 'f_glut')
def augen(): return solid(lambda p: ell(mirror(p), (.042, 1.704, -.100), (.021, .0062, .010), rot('z', 13)), (-.08, 1.68, -.13), (.08, 1.73, -.07), .0008, W_(['head']))
@part('f', 'f_horn')
def hoerner():
    t = np.linspace(0, 1, 15); a = t*2.7; P = np.stack([.085+.235*np.sin(a*.62)+.02*t, 1.745+.30*t**1.5+.055*np.sin(a*1.7), .015+.17*np.sin(a*.95)-.20*t**2.2], 1).astype(F); r = .038*(1-t)**.75+.0015
    def f(p):
        q = mirror(p); d = None
        for i in range(14):
            e, h = seg(q, P[i], P[i+1]); u = (i+h)/14; k = e-(r[i]+(r[i+1]-r[i])*h)*(1+.055*np.sin(u*95+noise(p, 30, 1)*1.5)*(1-u)); d = k if d is None else smin(d, k, .006)
        return d+noise(p, V(30, 30, 30), 3)*.0012
    return solid(f, (-.40, 1.66, -.28), (.40, 2.14, .24), .0022, W_(['head']))
@part('f', 'f_ice')
def krone():
    r = np.random.RandomState(12); L = [(HC+V(np.sin(a)*.088, .070+.022*np.cos(a), -np.cos(a)*.100), V(np.sin(a)*.42, 1., -np.cos(a)*.40)+r.normal(0, .10, 3), .075+.095*np.exp(-(a/.8)**2)*r.uniform(.8, 1.2), r.uniform(.010, .015), r.uniform(0, 6)) for a in np.linspace(-2.0, 2.0, 15)]
    return solid(lambda p: uni(*[crystal(p, *k) for k in L])+noise(p, 60, 2)*.0008, (-.2, 1.72, -.26), (.2, 2.0, .20), .0014, W_(['head']))
@part('f', 'f_ice')
def eis():
    # Eis bricht aus Schulter, Rücken, Unterarm und Knien
    r = np.random.RandomState(5); L = []
    def tuft(c, d, n, lo, hi, rad, sp):
        for i in range(n): k = r.normal(0, 1, 3)*sp; L.append((np.asarray(c)+k*.10, np.asarray(d)+k*1.1, r.uniform(lo, hi), r.uniform(.6, 1.2)*rad, r.uniform(0, 6)))
    tuft((-.335, 1.60, .02), (-.55, 1, .05), 13, .10, .30, .026, .36); tuft((.300, 1.62, .06), (.35, 1, .3), 5, .05, .13, .018, .3); tuft((-.06, 1.46, .185), (-.2, .75, 1), 10, .08, .22, .024, .5); tuft(R.E*V(-1, 1, 1)+V(-.05, -.02, .02), (-1, .25, .3), 7, .06, .16, .017, .32); tuft(R.N+V(.03, -.02, -.085), (.3, .4, -1), 4, .04, .09, .013, .3); tuft((-.16, 1.02, -.10), (-.7, .2, -.6), 4, .04, .09, .014, .3)
    f = lambda p: uni(*[crystal(p, *k) for k in L])+noise(p, 45, 2)*.0012; return solid(f, (-.72, .40, -.26), (.55, 1.98, .52), .0026, W_(['hips', 'spine', 'chest', 'clav', 'arm', 'fore', 'leg', 'shin'], .02))

@part('f', 'f_fur')
def mantel():
    c = lambda p: smin(torus(p, (0, 1.545, .040), .195, .042, rot('x', 12), (1.18, .92)), ell(mirror(p), (.215, 1.560, .055), (.095, .045, .110)), .06); P, N, T = mesh(c, (-.40, 1.40, -.28), (.40, 1.70, .36), .006); r = np.random.RandomState(1)
    p, n = scatter(P, N, T, 34000, 2, lambda q: (q[:, 1] > 1.53)*1.+.35); out = p-V(0, 1.545, .04); out[:, 1] *= .35; out /= ln(out)[:, None]; D = n*.38+out*.70+V(0, -.50, 0)+r.normal(0, .18, p.shape).astype(F); k = ~((p[:, 2] < -.05) & (np.abs(p[:, 0]) < .12)); p, n, D = p[k], n[k], D[k]
    P, N, T, uv, C, root = fur(p, n, D, .088, .0044, 3); J, W = R.weights(p, ['chest', 'clav'], .08); C[:, 1] = (np.random.RandomState(4).rand(len(p))[root] > .55)*C[:, 3]*.9; C[:, 3] = 0; return skraw.Part(None, P, N, T, uv, C, J[root], W[root])
@part('f', 'f_cloth')
def umhang():
    cut = [(r_, w_, d_) for r_, w_, d_ in zip(np.random.RandomState(8).rand(16), np.random.RandomState(9).uniform(.005, .02, 16), np.random.RandomState(10).uniform(.05, .28, 16))]
    hem = lambda u: .93+.07*noise(np.stack([u*13, 0*u, 0*u], 1), 1, 4, .65, seed=2)-sum(d_*np.exp(-((u-r_)/w_)**2) for r_, w_, d_ in cut); P, N, T, uv, u, v = cloth(cape_pos, 520, 560, .008, (1.6, 1.2), 3, lambda u: np.clip(hem(u), .3, 1)); J, W = R.sheet_weights('cape', u, v); C = np.stack([.4+.6*st(.0, .25, v), st(.66, 1.0, v+noise(P, 24, 3)*.12)*.95, .5+.45*noise(P, 6, 3, seed=2), 0*u], 1); return skraw.Part(None, P, N, T, uv, C, J, W)
@part('f', 'f_cloth')
def tuch():
    hem = lambda u: .93-.10*np.abs(u-.5)*2+.07*noise(np.stack([u*9, 0*u, 0*u], 1), 1, 4, .65, seed=5); P, N, T, uv, u, v = cloth(tab_pos, 200, 380, .007, (.25, .62), 3, hem); J, W = R.sheet_weights('tab', u, v); J, W = R.blend(R.weights(P, ['hips'], .1), (J, W), st(0, .12, v)); C = np.stack([.5+.5*st(0, .3, v), st(.72, 1.0, v+noise(P, 24, 3)*.12)*.9, .5+.4*noise(P, 7, 3), 0*u], 1); return skraw.Part(None, P, N, T, uv, C, J, W)

if __name__ == '__main__': t = time.time(); build('f', 'waechter', R, sys.argv[1:]); print('%.0f s' % (time.time()-t))
