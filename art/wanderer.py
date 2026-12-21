"""Der Wanderer: Kapuze, Umhang, Lederwams, Fellkragen. Aufruf: python art/wanderer.py [Teile, die neu gebaut werden sollen]"""
import sys
from figure import *

R = Rig()
TR = trunk([(.80, .150, .112, .0), (.90, .163, .118, .0), (.96, .160, .115, .0), (1.05, .142, .101, .004), (1.12, .136, .098, .008), (1.24, .154, .112, .014), (1.34, .170, .118, .018), (1.41, .168, .108, .020), (1.46, .120, .088, .022), (1.50, .070, .066, .022), (1.56, .056, .058, .014)])
TOP = ['hips', 'spine', 'chest', 'neck', 'clav', 'arm']

# Umhang: Winkel um den Körper, hinten = 0
def cape_pos(u, v, folds=True):
    a = (u-.5)*2; th = a*(1.92-.62*st(0, .5, v)); w = st(0, .30, v); r = .188+.215*w+.095*v; y = 1.462-.055*np.abs(a)**2*(1-w)-1.13*v
    x = np.sin(th)*r*(1.12-.10*w); z = np.cos(th)*r*(.88+.05*w)+.030+.055*v
    if folds:
        s = noise(np.stack([u*3, v*1.2, 0*u], 1), 1, 2, seed=5); k = st(.02, .5, v)*(.014+.020*v); f = np.cos(u*2*np.pi*8.5+s*3.2+v*1.3)+.35*np.cos(u*2*np.pi*19+s*6); e = noise(np.stack([u*22, v*26, 0*u], 1), 1, 3, seed=6)*.0035+noise(np.stack([u*60, v*70, 0*u], 1), 1, 2, seed=8)*.0012
        x = x+np.sin(th)*(f*k+e); z = z+np.cos(th)*(f*k+e)
    return np.stack([x, y, z], 1).astype(F)
CC, CR = 7, 6
g = cape_pos(np.repeat(np.linspace(0, 1, CC), CR+1), np.tile(np.linspace(0, 1, CR+1), CC), False).reshape(CC, CR+1, 3); R.sheet('cape', 'chest', g)
SC, SR = 10, 3
def skirt_ring(th, v): r = .172+.085*v; return np.stack([np.sin(th)*r*1.02, 1.0-.44*v, -np.cos(th)*r*.84], 1).astype(F)
g = skirt_ring(np.repeat(np.arange(SC)/SC*2*np.pi, SR+1), np.tile(np.linspace(0, 1, SR+1), SC)).reshape(SC, SR+1, 3); R.sheet('skirt', 'hips', g)

def arm_d(p, prof): return limb(p, R.A-R.d*.02, R.W+R.d*.0, prof)
def folds(p, c, ax, f, amp, k=.09):
    """Stoffstauchung um ein Gelenk"""
    q = p-c; h = q@ax; return amp*np.exp(-(h/k)**2)*np.sin(h*f+noise(p, 14, 2, seed=2)*5)
def body(p):
    q = mirror(p); return smin(TR(p, .006), arm_d(q, [(0, .066), (.35, .056), (.55, .050), (1, .036)]), .06)
def all_(p):
    q = mirror(p); return uni(body(p), cone(q, R.H, R.N, .09, .062), cone(q, R.N, R.F, .062, .05))
W_ = lambda names, k=.07: (lambda P: R.weights(P, names, k))

@part('w', 'w_tunic')
def hemd():
    def f(p):
        q = mirror(p); a = arm_d(q, [(0, .070), (.3, .061), (.5, .057), (.62, .058), (.86, .050), (1, .040)]); a = a+folds(q, R.E, R.d, 95, .0045, .11)+folds(q, R.A+R.d*.07, R.d, 80, .003, .07); t = TR(p, .010)+noise(p, V(5, 26, 5), 2, seed=9)*.004
        d = smin(t, a, .055)+noise(p, 34, 2, seed=1)*.0016; return smax(smax(d, .93-p[:, 1], .01), (q-R.W)@R.d+.012, .01)
    return solid(f, (-.62, .90, -.16), (.62, 1.54, .17), .0022, W_(TOP+['fore']))

@part('w', 'w_tunic')
def rock():
    # Schoß des Hemds: offene Bahn, vorne geschlitzt
    def pos(u, v):
        th = .16+u*(2*np.pi-.32)+(u-.5)*-.55*v; s = noise(np.stack([np.sin(th), np.cos(th), v], 1), 1.6, 2, seed=3); r = .170+.088*v+(.004+.017*v)*np.cos(th*15+s*3)+noise(np.stack([u*40, v*18, 0*u], 1), 1, 3, seed=4)*.0025
        return np.stack([np.sin(th)*r*1.02, 1.005-.46*v+.02*np.cos(th*2)*v, -np.cos(th)*r*.84], 1).astype(F)
    hem = lambda u: .95+.05*noise(np.stack([u*14, 0*u, 0*u], 1), 1, 3, seed=12); P, N, T, uv, u, v = cloth(pos, 620, 210, .006, (1.3, .46), 1, hem); th = .16+u*(2*np.pi-.32); J, W = R.sheet_weights('skirt', th/(2*np.pi), v, True)
    top = R.weights(P, ['hips'], .1); J, W = R.blend(top, (J, W), st(.03, .25, v)); C = np.stack([.55+.45*st(0, .9, v), .55*st(.86, 1, v+noise(P, 40, 2)*.08), .5+.4*noise(P, 9, 2), 0*u], 1); return skraw.Part(None, P, N, T, uv, C, J, W)

@part('w', 'w_leather')
def wams():
    def f(p):
        q = mirror(p); t = TR(p, .017)+noise(p, 18, 2, seed=5)*.0018; reg = uni();
        return t
    def f(p):
        q = mirror(p); x, y, z = p[:, 0], p[:, 1], p[:, 2]; d = smin(TR(p, .016), ball(q, R.A+V(-.022, -.012, 0), .074), .035)+noise(p, 16, 2, seed=5)*.0016
        # Steppnähte: senkrechte Bahnen und Rauten auf der Brust
        th = np.arctan2(x, -z); lin = np.abs(((th*5.2/np.pi+.5) % 1)-.5)*.105; d = d+.0030*np.exp(-(lin/.0022)**2)*st(1.03, 1.06, y); s = np.abs(((y*36) % 1)-.5); d = d-.0011*np.exp(-((lin-.0055)/.0014)**2)*(s < .30)
        for yy in (1.17, 1.29): d = d+.0028*np.exp(-((y-yy-.01*np.cos(th*2))/.0024)**2)
        reg = smax(1.015-y, y-1.445, .02); arm = cone(q, R.A-V(.01, 0, 0), R.A+R.d*.3, .062, .088); reg = smax(reg, -(arm), .012); nk = ell(p, (0, 1.50, -.03), (.098, .085, .13)); reg = smax(reg, -nk, .012); fr = np.where(z < 0, .0045-np.abs(x-.012*np.sin(y*9)), -1.); reg = np.maximum(reg, fr)
        return plate(d, reg, .0045, .0035, .006)
    def col(P, N, C): C[:, 3] = .55*st(.35, .75, noise(P, 11, 3, seed=8)*.5+.5)*st(.0, .5, 1-C[:, 0])
    return solid(f, (-.27, .99, -.18), (.27, 1.50, .19), .0018, W_(TOP), env=lambda p: TR(p, .010), col=col)

@part('w', 'w_leather2')
def gurte():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]; b = plate(TR(p, .026), np.abs(y-1.005-.004*np.sin(x*9))-.024, .005, .0022, .004)
        n = V(.60, -.76, .25); n = n/np.linalg.norm(n); q = (p-V(0, 1.25, 0))@n; s = plate(TR(p, .0265), smax(np.abs(q)-.019, .97-y, .01), .005, .002, .004); s = s+.0008*(np.abs(np.abs(q)-.0135) < .0012)*(np.abs(((y*70) % 1)-.5) < .28)
        d = smin(b, s, .004); d = d+noise(p, 60, 2)*.0005
        for i in range(9): a = -1.9+i*.16; d = np.maximum(d, -cone(p, (np.sin(a)*.1, 1.005, -np.cos(a)*.1), (np.sin(a)*.25, 1.005, -np.cos(a)*.25), .0026, .0026))
        # Taschen
        for c, h, r in (((.158, .955, .045), (.036, .046, .024), 82), ((-.150, .945, .070), (.030, .040, .022), -66), ((.105, .945, .118), (.040, .036, .020), 30)):
            M = rot('y', r); L = loc(p, c, M); e = box(L, (0, 0, 0), h, .012); e = e+.004*noise(p, 30, 2, seed=11); lid = box(L, (0, h[1]*.38, -.003), (h[0]+.003, h[1]*.62, h[2]+.003), .012); lid = smax(lid, -(L[:, 1]-(-.25*h[1]+.35*h[1]*(L[:, 0]/h[0])**2)), .004); e = smin(e, lid, .002); e = np.minimum(e, ball(L, (0, -.05*h[1], -h[2]-.004), .0055)); d = np.minimum(d, e)
        return d
    return solid(f, (-.24, .87, -.19), (.24, 1.47, .20), .0017, W_(['hips', 'spine', 'chest'], .08), env=lambda p: TR(p, .017))

@part('w', 'w_gold')
def beschlag():
    def f(p):
        q = p-V(.012, 1.005, -.140); fr = np.abs(box(q, (0, 0, 0), (.026, .030, .004), .006))-.0; fr = smax(box(q, (0, 0, 0), (.027, .031, .0045), .006), -box(q, (0, 0, 0), (.017, .021, .02), .004), .003); d = np.minimum(fr, cone(q, (-.02, 0, -.003), (.021, 0, -.005), .0026, .002))
        for s in (-1, 1): d = np.minimum(d, box(q, (s*.040, 0, .002), (.004, .025, .003), .002))
        n = V(.60, -.76, .25); n = n/np.linalg.norm(n); c = V(-.075, 1.31, -.128); M = look(np.cross(n, V(0, 0, -1)), (0, 0, -1)); L = loc(p, c, M); d = np.minimum(d, smax(box(L, (0, 0, 0), (.027, .017, .005), .005), -box(L, (0, 0, 0), (.0195, .010, .02), .003), .002))
        # Schließe des Umhangs: zwei Scheiben mit Wirbel
        for s in (-1, 1): e = p-V(s*.088, 1.432, -.088); E = loc(e, (0, 0, 0), look(V(s*.45, .25, -.9))); r = np.sqrt(E[:, 0]**2+E[:, 2]**2); a = np.arctan2(E[:, 2], E[:, 0]); k = np.maximum(r-.024, np.abs(E[:, 1])-.004-.002*np.cos(a*3+r*260)*st(.022, .012, r))-.001; d = np.minimum(d, k)
        for i in range(12): t = i/11; c = V(-.088, 1.432, -.092)*(1-t)+V(.088, 1.432, -.092)*t-V(0, .038*np.sin(t*np.pi), .034*np.sin(t*np.pi)); d = np.minimum(d, torus(p, c, .0062, .0016, rot('x', 90 if i % 2 else 20)))
        return d
    return solid(f, (-.13, .96, -.19), (.13, 1.47, -.05), .0011, W_(['hips', 'spine', 'chest'], .06))

@part('w', 'w_leather')
def armschienen():
    a, b = R.E+R.d*.045, R.W-R.d*.012; L = np.linalg.norm(b-a)
    def f(p):
        q = mirror(p); h = (q-a)@R.d; d = limb(q, a, b, [(0, .057), (.4, .053), (1, .042)]); d = d+noise(p, 40, 2)*.0008; o = -((q-a)@R.inw); s = plate(d, smax(-h, h-L, .01), .0045, .0035, .005); sp = np.abs(q[:, 2])-.026+.010*np.abs(h/L-.5); s = np.minimum(s, plate(d-.005, smax(smax(-h+.012, h-L+.012, .01), np.where(o > 0, sp, 1), .01), .0045, .003, .004))
        for t in (.16, .5, .84): s = np.minimum(s, plate(d-.0035, np.abs(h-L*t)-.0085, .003, .001, .003))
        return s
    return solid(f, (-.60, .96, -.09), (.60, 1.22, .13), .0016, W_(['arm', 'fore', 'hand'], .04))
@part('w', 'w_iron')
def schnallen():
    a, b = R.E+R.d*.045, R.W-R.d*.012; L = np.linalg.norm(b-a); M = np.stack([V(0, 0, 1), R.d, -R.inw], 1)
    def f(p):
        q = mirror(p); d = None
        for t, r in ((.16, .063), (.5, .058), (.84, .051)):
            c = a+R.d*L*t+V(0, 0, -r*.98); q2 = loc(q, c, np.stack([-R.inw, R.d, V(0, 0, -1)], 1)); e = smax(box(q2, (0, 0, 0), (.0105, .0115, .0022), .003), -box(q2, (0, 0, 0), (.0065, .0075, .01), .002), .0015); e = np.minimum(e, cone(q2, (-.009, 0, .001), (.009, 0, .002), .0013, .0011)); d = e if d is None else np.minimum(d, e)
        h = (q-a)@R.d; o = limb(q, a, b, [(0, .069), (.4, .065), (1, .054)]); s = -((q-a)@R.inw)
        for t in (.16, .5, .84):
            for z in (-.018, .018): d = np.minimum(d, ball(q, a+R.d*L*t-R.inw*(.0655-.012*t)+V(0, 0, z), .0042))
        # Schulterstück links aus drei Lamellen
        l = -p[:, 0]; pl = p*V(-1, 1, 1)
        for i in range(3): c = R.A+R.d*(.004+.034*i); k = ell(pl, c, (.086-.007*i, .082-.006*i, .088-.006*i)); hh = (pl-R.A)@R.d; d = np.minimum(d, plate(k+noise(p, 26, 2)*.0008, smax(smax(-(hh+.045-.036*i), hh-.018-.036*i, .004), R.A[0]-.030-pl[:, 0], .01), .0032, .0028, .004))
        return d
    return solid(f, (-.60, .96, -.11), (.60, 1.56, .13), .0013, W_(['clav', 'arm', 'fore', 'hand'], .035))

@part('w', 'w_glove')
def haende():
    def f(p):
        q = mirror(p); d = hand(R, q, 1.05); h = (q-R.W)@R.d; d = smin(d, limb(q, R.W-R.d*.035, R.W+R.d*.01, [(0, .034), (1, .031)]), .012); return d+noise(p, 70, 2)*.0006+folds(q, R.W, R.d, 330, .0010, .018)
    return solid(f, (-.66, .82, -.08), (.66, 1.06, .09), .0012, W_(['fore', 'hand', 'fingers'], .028))

@part('w', 'w_pants')
def hose():
    def f(p):
        q = mirror(p); d = smin(limb(q, R.H+V(-.005, .02, 0), R.N, [(0, .098), (.35, .088), (.8, .066), (1, .064)]), limb(q, R.N, R.F, [(0, .064), (.3, .060), (1, .045)]), .03); d = smin(d, TR(p, .002), .03); d = np.maximum(d, p[:, 1]-1.0)
        return d+folds(q, R.N, V(0, 1, 0), 85, .0045, .10)+folds(q, R.H-V(0, .06, 0), V(.1, 1, 0), 60, .004, .08)+noise(p, V(20, 9, 20), 2, seed=6)*.003+noise(p, 60, 2)*.0008
    return solid(f, (-.23, .22, -.15), (.23, 1.0, .15), .0024, W_(['hips', 'leg', 'shin'], .08))

@part('w', 'w_boot')
def stiefel():
    def f(p):
        q = mirror(p); x, y, z = q[:, 0], q[:, 1], q[:, 2]; s = limb(q, V(R.N[0], .40, 0), R.F, [(0, .070), (.35, .066), (.8, .052), (1, .053)])+noise(p, V(10, 24, 10), 2, seed=3)*.0035+folds(q, R.F+V(0, .035, 0), V(0, 1, 0), 150, .003, .04)
        fx = x-R.F[0]+(z+.02)*.10; Q = np.stack([fx, y, z], 1); ft = smin(ell(Q, (0, .060, .035), (.044, .055, .055)), smin(ell(Q, (0, .045, -.075), (.047, .043, .085)), ell(Q, (.004, .032, -.135), (.043, .030, .052)), .04), .04); d = smin(smax(s, y-.41, .01), ft, .03); d = smax(d, .013-y, .008)
        r = np.where(z < -.02, .049-.12*np.clip(-z-.13, 0, 1), .043); sole = np.maximum(smax(np.sqrt((fx*1.0)**2+np.maximum(np.abs(z+.057)-.100, 0)**2)-r, np.abs(y-.009)-.0095, .004), -99); d = smin(d, sole, .002)
        for yy, w in ((.13, .011), (.335, .012)): d = np.minimum(d, plate(s-.003, np.abs(y-yy-.03*z)-w, .0045, .0015, .003))
        d = np.minimum(d, plate(ft-.003, np.abs(z+.045+.25*(y-.05))-.012, .004, .0015, .003))
        return d
    def col(P, N, C): C[:, 1] = st(.10, .0, P[:, 1]+noise(P, 30, 3, seed=2)*.05)*.9
    return solid(f, (-.19, -.004, -.21), (.19, .43, .11), .0017, W_(['shin', 'foot', 'toe'], .05), col=col)

@part('w', 'w_scarf')
def schal():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]; hd = smin(ell(p, (0, 1.640, -.006), (.083, .108, .100)), cone(p, (0, 1.690, -.086), (0, 1.643, -.106), .010, .0195), .028); w = noise(p, V(9, 30, 9), 2, seed=4)*.0045; wrap_ = plate(hd-.004+w, smax(y-1.662-.10*np.maximum(-z-.02, 0)+.018*np.abs(x/.08), 1.53-y, .01), .007, .002, .006); d = wrap_
        for i, (yy, r, t, rx, rz) in enumerate(((1.478, .150, .027, 12, 4), (1.512, .126, .027, 4, -7), (1.545, .106, .022, 8, 9))):
            M = rot('x', rx)@rot('z', rz); q = loc(p, (0, yy, .004), M); a = np.arctan2(q[:, 2], q[:, 0]); tw = np.sin(a*3+q[:, 1]*160+i*2+noise(p, 20, 2, seed=i)*3)*.0032; d = smin(d, torus(q, (0, 0, 0), r, t, None, (1.0, .92))+tw+noise(p, 45, 2)*.0012, .010)
        e = poly(p, [(-.045, 1.490, -.150), (-.075, 1.43, -.186), (-.082, 1.33, -.180), (-.090, 1.225, -.166)], [.020, .024, .026, .030]); L = p-V(-.08, 0, -.172); k = np.maximum(e, np.abs(L[:, 2]+.03*(1.3-y)+.006*np.sin(L[:, 0]*170))-.0075); return smin(d, k, .012)
    return solid(f, (-.20, 1.19, -.22), (.20, 1.72, .19), .0016, W_(['chest', 'neck', 'head'], .07), env=lambda p: ell(p, (0, 1.64, 0), (.08, .1, .09)))

@part('w', 'w_skin')
def kopf():
    def f(p):
        q = mirror(p); d = smin(ell(p, (0, 1.690, .008), (.074, .088, .092)), ell(p, (0, 1.640, -.030), (.056, .078, .062)), .05); d = smin(d, ell(q, (.034, 1.648, -.066), (.024, .018, .018)), .02); d = smin(d, box(p, (0, 1.692, -.084), (.042, .006, .006), .005), .018); d = smax(d, -ell(q, (.031, 1.674, -.096), (.018, .012, .016)), .010); d = smin(d, cone(p, (0, 1.684, -.088), (0, 1.645, -.108), .0065, .0115), .012); d = smin(d, ell(q, (.031, 1.6735, -.0800), (.0145, .0125, .0125)), .003)
        E = q-V(.031, 1.6738, -.0835); slit = ell(E, (0, -.0008, -.010), (.0116, .0040, .014), rot('z', 7)); lid = smax(np.abs(ball(E, (0, 0, 0), .0119))-.0011, -slit, .0008); d = smin(d, smax(lid, E[:, 2], .001), .0025); d = smin(d, poly(q, [(.010, 1.6850, -.0965), (.028, 1.6905, -.0950), (.047, 1.6900, -.0820)], [.0040, .0046, .0024]), .006); return d+noise(p, 120, 2)*.00035
    return solid(f, (-.09, 1.55, -.13), (.09, 1.79, .11), .0012, W_(['neck', 'head'], .05))
@part('w', 'w_eye')
def augen():
    def col(P, N, C): C[:, 3] = st(.0072, .0046, ln((mirror(P)-V(.031, 1.6734, -.0943))*V(1, 1, .2)))
    return solid(lambda p: ball(mirror(p), (.031, 1.6738, -.0835), .0108), (-.05, 1.655, -.10), (.05, 1.69, -.07), .0005, W_(['head']), col=col)

def hood_d(p, off=0.):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]; h = ell(p, (0, 1.688, .002), (.104+off, .124+off, .146+off)); h = smin(h, ell(p, (0, 1.735, .095), (.060+off, .070+off, .085+off)), .06); n = cone(p, (0, 1.63, .025), (0, 1.47, .025), .098+off, .110+off); h = smin(h, n, .05); q = mirror(p)
    s = smin(TR(p, .036+off), ball(q, R.A+V(-.02, .005, 0), .092+off), .05); return smin(h, s, .055)
@part('w', 'w_cloak')
def kapuze():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]; th = np.arctan2(x, z); w = noise(p, V(7, 15, 7), 2, seed=21)*.007+np.sin(th*11+noise(p, 6, 2, seed=3)*4)*.0045*st(1.58, 1.42, y)+np.sin((y-z*.5)*95+noise(p, 9, 2)*5)*.0028*st(1.66, 1.56, y)*st(1.46, 1.54, y)+noise(p, 60, 2)*.0008
        d = hood_d(p)+w; face = ell(p, (0, 1.632, -.15), (.074, .092, .135)); hem = 1.392+.022*np.cos(th*2)+noise(np.stack([th*4, 0*th, 0*th], 1), 1, 3, seed=7)*.012+.05*st(.0, -.12, z)-y; reg = smax(smax(hem, -face, .015), np.where((z < 0) & (y < 1.60), .007+.05*np.clip(1.47-y, 0, 1)-np.abs(x), -1.), .006); return plate(d, reg, .0040, .0028, .005)
    def col(P, N, C): C[:, 1] = st(.55, .95, N[:, 1]+noise(P, 18, 3, seed=5)*.5)*.55
    def wt(P):
        # Kapuze folgt dem Kopf weich: Drehung verteilt sich über den ganzen Hals
        n = len(P); one = lambda b: (np.tile(np.array([R.i[b], 0, 0, 0], np.uint8), (n, 1)), np.tile(np.array([1, 0, 0, 0], F), (n, 1))); y = P[:, 1]-.25*np.maximum(P[:, 2], 0)
        return R.blend(R.blend(R.weights(P, ['chest', 'clav', 'arm'], .075), one('neck'), st(1.47, 1.58, y)), one('head'), st(1.53, 1.66, y))
    return solid(f, (-.31, 1.30, -.17), (.31, 1.86, .24), .0020, wt, env=lambda p: np.minimum(hood_d(p)+.02, TR(p, .02)), col=col)

@part('w', 'w_cloak')
def umhang():
    hem = lambda u: .955+.045*noise(np.stack([u*11, 0*u, 0*u], 1), 1, 4, .6, seed=2)-.05*np.exp(-((u-.32)/.012)**2)-.07*np.exp(-((u-.71)/.009)**2)
    P, N, T, uv, u, v = cloth(cape_pos, 560, 620, .0065, (1.9, 1.15), 3, hem); J, W = R.sheet_weights('cape', u, v); rough = noise(P, 30, 3, seed=9); C = np.stack([.45+.55*st(.0, .25, v), np.maximum(st(.84, 1.0, v+rough*.07)*.85, 0), .5+.45*noise(P, 6, 3, seed=2), 0*u], 1); return skraw.Part(None, P, N, T, uv, C, J, W)

@part('w', 'w_fur')
def kragen():
    c = lambda p: smin(torus(p, (0, 1.462, .034), .182, .030, rot('x', 9), (1.12, .92)), ell(mirror(p), (.190, 1.468, .02), (.062, .034, .078)), .05); P, N, T = mesh(c, (-.30, 1.36, -.22), (.30, 1.56, .28), .004); r = np.random.RandomState(1)
    p, n = scatter(P, N, T, 24000, 2, lambda q: (q[:, 1] > 1.44)*1.+.3); out = p-V(0, 1.462, .034); out[:, 1] *= .4; out /= ln(out)[:, None]; D = n*.42+out*.62+V(0, -.42, 0)+r.normal(0, .17, p.shape).astype(F); front = (p[:, 2] < -.02) & (np.abs(p[:, 0]) < .125); p, n, D = p[~front], n[~front], D[~front]
    P, N, T, uv, C, root = fur(p, n, D, .054, .0032, 3); J, W = R.weights(p, ['chest', 'clav', 'arm'], .08); C[:, 1] = (np.random.RandomState(4).rand(len(p))[root] > .72)*C[:, 3]*.8; C[:, 3] = 0; return skraw.Part(None, P, N, T, uv, C, J[root], W[root])
@part('w', 'w_fur')
def stiefelfell():
    out = []
    for s in (-1, 1):
        r = np.random.RandomState(9+s); n = 2100; th = r.uniform(0, 2*np.pi, n); y = .405+r.uniform(-.014, .014, n); d = np.stack([np.cos(th), 0*th, np.sin(th)], 1).astype(F); p = np.stack([s*R.N[0]+d[:, 0]*.066, y, d[:, 2]*.066], 1).astype(F); D = d*.75+V(0, -.35, 0)+r.normal(0, .22, p.shape).astype(F)
        P, N, T, uv, C, root = fur(p, d, D, .030, .0024, 5); C[:, 3] = 0; J, W = R.weights(p, ['shin'], .05); out.append(skraw.Part(None, P, N, T, uv, C, J[root], W[root]))
    return out

if __name__ == '__main__': t = time.time(); build('w', 'wanderer', R, sys.argv[1:]); print('%.0f s' % (time.time()-t))
