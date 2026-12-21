"""Blockhäuser und Kleinkram des Dorfs von Weltenflug.  python art/dorf.py [Name …]   (Brücke, Turm, Burg: art/burg.py)"""
import sys, time, os
from figure import *
from ruine import IDENT, tube
from arena import hsh, rau, quader, bruch, schnee
ab = np.abs
def X(p): return p[:, 0], p[:, 1], p[:, 2]
def bx(p, lo, hi, r=.0):
    """Quader zwischen zwei Ecken"""
    lo, hi = V(*lo), V(*hi); return box(p, (lo+hi)/2, (hi-lo)/2-r, r)
def maser(p, ax, s=0, a=.004):
    """Holzfasern entlang einer Achse"""
    k = [34., 34., 34.]; k[ax] = 1.6; g = [120., 120., 120.]; g[ax] = 5.; return a*noise(p, V(*k), 3, seed=s)+a*.35*noise(p, V(*g), 2, seed=s+1)
def fuge(u, b, w=.005):
    """Rille alle b Meter, 1 in der Fuge"""
    g = np.mod(u, b); return np.exp(-(np.minimum(g, b-g)/w)**2)
def tl(f, lo, hi, h, mat, col=None): return solid(f, lo, hi, h, IDENT, mat=mat, col=col)
def varia(a=.5, b=.5, f=1.3):
    def c(P, N, C): C[:, 2] = np.clip(a+b*noise(P, f, 2, seed=8), 0, 1); C[:, 1] = .85*st(.55, .9, N[:, 1])
    return c

# ---------------------------------------------------------------- Blockhaus
class Haus:
    """L entlang x (First), W entlang z, H Traufhöhe. Tür auf +z. fen: (Seite, u, y, Breite, Höhe), Seite v h l r"""
    def __init__(s, seed, L, W, H, steil, tuer, fen, kamin, vor=.55, laube=None):
        s.s, s.L, s.W, s.H, s.k, s.tuer, s.fen, s.kamin, s.vor, s.laube = seed, L, W, H, steil, tuer, fen, kamin, vor, laube
        s.first = H+W/2*steil; s.c, s.n = 1/np.hypot(1, steil), steil/np.hypot(1, steil); s.T = (W/2+vor)/s.c
    def lokal(s, p, sd, u, y):
        """Wandkoordinaten einer Öffnung: quer, hoch, nach außen"""
        a = (p[:, 0] if sd in 'vh' else p[:, 2])-u; b = (p[:, 2] if sd in 'vh' else p[:, 0])*(1 if sd in 'vr' else -1)-(s.W/2 if sd in 'vh' else s.L/2); return a, p[:, 1]-y, b
    def loch(s, p):
        d = np.full(len(p), 9., F)
        for sd, u, y, w, h in s.fen+[('v', s.tuer, 1.23, 1.02, 1.95)]: a, v, b = s.lokal(p, sd, u, y); d = np.minimum(d, np.maximum(np.maximum(ab(a)-w/2, ab(v)-h/2), ab(b)-.45))
        return d
    def dach(s, p):
        """Lage zum Dach: Abstand nach außen, Strecke vom First hinunter"""
        y = p[:, 1]-s.first; q = ab(p[:, 2]); return y*s.c+q*s.n, q*s.c-y*s.n
    def balken(s, p):
        x, y, z = X(p); h = .265; L, W = s.L/2, s.W/2; d = np.full(len(p), 9., F)
        for ax, half, other, off, wand in ((x, L, z, 0., W), (z, W, x, .5, L)):
            j = np.clip(np.round((y-.50)/h-off), 0, np.floor((s.H-.42)/h-off)); k = hsh(j, off*7+s.s, np.sign(other)); wo = .018*np.sin(ax*1.7+k*20)
            e = np.sqrt((y-.50-(j+off)*h-wo)**2+(ab(other)-wand-wo*.6)**2)-.15*(1+.10*(k-.5)); e = np.maximum(e, ab(ax)-half-.34-.10*(hsh(j, s.s+3, np.sign(ax))-.5)); d = np.minimum(d, e+maser(p, 0 if off == 0 else 2, s.s, .006))
        d = np.minimum(d, np.maximum(np.maximum(ab(x)-L+.02, ab(z)-W+.02), np.maximum(.3-y, y-s.H))); return smax(np.maximum(d, -s.loch(p)), s.dach(p)[0]+.03, .02)
    def giebel(s, p):
        x, y, z = X(p); a, t = s.dach(p); u = z/.185+.3; i = np.floor(u); k = hsh(i, np.sign(x), s.s); d = np.maximum(np.maximum(ab(ab(x)-s.L/2)-.045-.016*k, a+.02), s.H-.25-.12*k-y)+.030*fuge(z+.0555, .185, .006)+maser(p, 1, s.s+5); d = np.maximum(d, -s.loch(p)); w = s.L/2+s.vor*.8
        # Ortgang, gekreuzt über dem First und als Tierkopf geschnitzt
        for sg in (-1, 1):
            q = z*sg; aa = (y-s.first)*s.c+q*s.n; tt = q*s.c-(y-s.first)*s.n; bb = ab(x)-w-.028*sg; b = np.maximum(np.maximum(ab(aa+.02)-.15, ab(bb)-.026), np.maximum(-tt-.62, tt-s.T-.05)); b = np.maximum(b, -(np.sqrt((aa+.2)**2+(np.mod(tt, .42)-.21)**2)-.085)*.8)
            kopf = np.maximum(poly(np.stack([0*bb, aa, tt], 1), [(0, .02, -.5), (0, .10, -.72), (0, .28, -.80), (0, .30, -1.02)], [.10, .085, .075, .03]), ab(bb)-.034); d = np.minimum(d, smin(b, kopf, .03))+.0015*noise(p, 40, 2)
        for zz, r in ((0, .13), (s.W*.27, .11), (s.W/2, .12)): d = np.minimum(d, np.maximum(np.sqrt((y-s.first+zz*s.k+.24)**2+(ab(z)-zz)**2)-r, ab(x)-w+.06)+maser(p, 0, 4))
        return d
    def rahmen(s, p):
        """Fenster, Läden, Tür, Laube"""
        x, y, z = X(p); d = np.full(len(p), 9., F)
        for sd, u, yy, w, h in s.fen:
            a, v, b = s.lokal(p, sd, u, yy); b = b-.10; q = np.stack([a, v, b], 1); innen = np.maximum(ab(a)-w/2, ab(v)-h/2)
            e = np.maximum(np.maximum(np.maximum(ab(a)-w/2-.09, ab(v)-h/2-.09), ab(b)-.085), -innen-.01); e = np.minimum(e, box(q, (0, -h/2-.12, .06), (w/2+.17, .035, .13), .01)); e = np.minimum(e, box(q, (0, h/2+.13, .04), (w/2+.15, .05, .11), .01))
            for c, l in ((a, w), (v, h)): n = max(2, int(round(l/.32))); g = (c/l+.5)*n; e = np.minimum(e, np.maximum(np.maximum(ab(g-np.round(g))*l/n-.013, ab(b+.02)-.018), innen))
            if w < 1.3:
                for sg in (-1, 1):
                    c = sg*(w/2+.12+w*.27); l = np.maximum(np.maximum(ab(a-c)-w*.26, ab(v)-h/2-.03), ab(b-.10)-.020)+.010*fuge(a-c, w*.13, .004); l = np.maximum(l, .045-np.sqrt((a-c)**2+(v-h*.22)**2))
                    for vv in (-.3, .3): l = np.minimum(l, box(q, (c, vv*h, .13), (w*.25, .035, .014), .004))
                    e = np.minimum(e, l)
            d = np.minimum(d, e)
        a = x-s.tuer; b = z-s.W/2; v = y-1.23; q = np.stack([a, v, b], 1); e = np.maximum(np.maximum(np.maximum(ab(a)-.66, ab(v-.05)-1.10), ab(b-.06)-.13), -np.maximum(ab(a)-.48, v-.95)); t = np.maximum(np.maximum(ab(a)-.485, ab(v)-.96), ab(b)-.035)+.014*fuge(a+.485, .194)
        for vv in (-.62, .60): t = np.minimum(t, box(q, (0, vv, .045), (.45, .065, .016), .004))
        t = np.minimum(t, seg(q, (-.42, -.56, .045), (.42, .54, .045))[0]-.045); t = np.minimum(t, torus(q, (.36, -.02, .075), .05, .010, rot('x', 90))); d = np.minimum(d, np.minimum(e, t))+maser(p, 1, s.s+9, .003)
        if not s.laube: return np.minimum(d, bx(p, (s.tuer-.75, -.1, s.W/2+.1), (s.tuer+.75, .24, s.W/2+.75), .02))
        x0, x1, tief = s.laube; zv = s.W/2+tief
        for xx in (x0, (x0+x1)/2-.95, (x0+x1)/2+.95, x1):
            d = np.minimum(d, box(p, (xx, 1.35, zv), (.085, 1.35, .085), .015))
            for sg in (-1, 1): d = np.minimum(d, seg(p, (xx, 1.95, zv), (xx+sg*.42, 2.5, zv))[0]-.05)
        d = np.minimum(d, bx(p, (x0-.3, 2.52, zv-.09), (x1+.3, 2.70, zv+.09), .015)); d = np.minimum(d, bx(p, (x0-.2, .16, s.W/2), (x1+.2, .27, zv+.25), .01)+.012*fuge(x, .21, .006)); d = np.minimum(d, bx(p, (s.tuer-.8, -.1, zv+.2), (s.tuer+.8, .12, zv+.65), .02))
        gel = np.minimum(bx(p, (x0, .95, zv-.04), (x1, 1.04, zv+.04), .01), np.maximum(np.hypot(np.mod(x, .24)-.12, z-zv)-.028, np.maximum(np.maximum(.27-y, y-1.0), np.maximum(x0-x, x-x1)))); return np.minimum(d, np.maximum(gel, .87-ab(x-s.tuer)))
    def sockel(s, p):
        x, y, z = X(p); d = np.maximum(np.maximum(ab(x)-s.L/2-.16, ab(z)-s.W/2-.16), np.maximum(y-.36, -1.1-y)); d, _ = quader(d, np.where(ab(z) > s.W/2+.12, x, z+7.7), y+3, s.s, .46, .27, .035); kx, kz = s.kamin; kh = s.first+.95
        k = np.maximum(np.maximum(ab(x-kx)-.40, ab(z-kz)-.36), np.maximum(y-kh, s.H-y)); k, _ = quader(k, np.where(ab(z-kz) > .33, x-kx, z+4), y, s.s+4, .34, .20, .030); k = np.minimum(k, bx(p, (kx-.48, kh-.02, kz-.44), (kx+.48, kh+.12, kz+.44), .02)); k = np.maximum(k, -bx(p, (kx-.2, kh-.5, kz-.17), (kx+.2, kh+1, kz+.17))); return rau(np.minimum(d, k), p, s.s, .014)
    def schindeln(s, p):
        x, y, z = X(p); a, t = s.dach(p); sd = np.sign(z); R, B = .27, .165; j = np.floor((t+.02)/R); ft = (t+.02)/R-j; u = x/B+hsh(j, sd, s.s)*7+.12*np.sin(j*3.1); i = np.floor(u); fu = np.minimum(u-i, 1-u+i)*B; k = hsh(i, j+sd*50, s.s)
        ho = .030+.036*ft+.018*(k-.5)+.020*(hsh(i, j, s.s+9)-.5)*(u-i-.5)-.028*np.exp(-(fu/.006)**2); d = np.maximum(a-ho, -a-.055); return np.maximum(d*.8, np.maximum(ab(x)-s.L/2-s.vor*.78, t-s.T-.05*(hsh(i, 5, sd)-.5)))+maser(p, 1, s.s+2, .003)
    def laubendach(s, p):
        """Vordach der Laube: gleiche Schindeln, flacher"""
        x0, x1, tief = s.laube; x, y, z = X(p); m = .42; c = 1/np.hypot(1, m); u = z-s.W/2; a = (y-3.32+u*m)*c; t = u/c; j = np.floor(t/.27); i = np.floor(x/.165+hsh(j, 3)*7); f = x/.165+hsh(j, 3)*7-i; ho = .03+.036*(t/.27-j)+.018*(hsh(i, j)-.5)-.028*np.exp(-(np.minimum(f, 1-f)*.165/.006)**2); return np.maximum(np.maximum(a-ho, -a-.05), np.maximum(np.maximum(x0-.55-x, x-x1-.55), np.maximum(-.1-u, u-tief-.55)))
    def schneedach(s, p):
        x, y, z = X(p); a, t = s.dach(p); sd = np.sign(z); q = np.stack([x, t, sd*3], 1).astype(F); n = noise(q, .55, 4, .55, seed=s.s+20); w = s.L/2+s.vor*.86+.05*noise(q, 1.8, 3, seed=s.s+21); T = s.T+.10+.10*noise(q, 1.1, 3, seed=s.s+22)
        dick = .20+.10*n+.03*noise(q, 2.7, 3, seed=s.s+23); kx, kz = s.kamin; dick = dick-.42*st(1.15, .45, np.hypot(x-kx, (z-kz)*1.1)+.2*n)-.40*st(.40, .62, noise(q, .8, 3, seed=s.s+31)+.25*t/s.T); d = np.maximum(smax(a-.05-dick, smax(ab(x)-w, t-T, .16)+.02, .17), .028-a)*.85
        if s.laube: x0, x1, tief = s.laube; u = z-s.W/2; aa = (y-3.32+u*.42)*.922; d = np.minimum(d, np.maximum(smax(aa-.05-.17-.07*n, smax(smax(x0-.6-x, x-x1-.6, .1), np.maximum(-.05-u, u-tief-.62), .15), .15), .03-aa)*.85)
        return d
    def scheiben(s, p):
        d = np.full(len(p), 9., F)
        for sd, u, y, w, h in s.fen: a, v, b = s.lokal(p, sd, u, y); d = np.minimum(d, np.maximum(np.maximum(ab(a)-w/2-.02, ab(v)-h/2-.02), ab(b-.02)-.045))
        return d+.0025*noise(p, 5, 2)
    def teile(s):
        w, t = s.L/2+s.vor+.3, s.W/2+s.vor+.35; vz = s.W/2+(s.laube[2] if s.laube else 0)+.9
        def glas(P, N, C): C[:, 0] = 1; C[:, 2] = np.clip(.55+.45*noise(P, V(1.2, 1.6, 1.2), 3, seed=s.s), .1, 1); C[:, 1] = 0
        def weiss(P, N, C): C[:, 0] = C[:, 0]**.5; C[:, 1] = 0
        dachf = (lambda p: np.minimum(s.schindeln(p), s.laubendach(p))) if s.laube else s.schindeln
        return [tl(s.balken, (-s.L/2-.6, .2, -s.W/2-.6), (s.L/2+.6, s.H+.2, s.W/2+.6), .0125, 'blockholz', varia(.5, .5, .9)), tl(s.giebel, (-w, s.H-.6, -t-.3), (w, s.first+1.2, t+.3), .0110, 'balken', varia()), tl(s.rahmen, (-s.L/2-.4, -.15, -s.W/2-.4), (s.L/2+.4, s.H+2.5, vz), .0090, 'balken', varia()),
                tl(s.sockel, (-s.L/2-.4, -1.15, -s.W/2-.4), (s.L/2+.4, s.first+1.3, s.W/2+.4), .0125, 'ruin', schnee()), tl(dachf, (-w, s.H-1.3, -t-.2), (w, s.first+.3, max(t+.2, vz)), .0115, 'schindel', varia(.5, .5, 2.)), tl(s.schneedach, (-w-.2, s.H-1.4, -t-.4), (w+.2, s.first+.6, max(t+.4, vz+.2)), .0260, 'schneedecke', weiss), tl(s.scheiben, (-s.L/2-.2, .2, -s.W/2-.2), (s.L/2+.2, s.H+2.4, s.W/2+.2), .0300, 'fenster', glas)]
H0 = Haus(11, 8.4, 5.8, 2.75, 1.05, -1.3, [('v', 1.5, 1.65, 1.0, .95), ('v', 3.1, 1.65, .8, .95), ('h', -2.2, 1.65, .9, .9), ('h', 1.6, 1.65, 1.2, .9), ('l', 0, 1.65, 1.0, .95), ('r', -.8, 1.65, .9, .95), ('r', .0, 3.9, .7, .8), ('l', .0, 3.9, .7, .8)], (1.9, -.2))
H1 = Haus(23, 5.6, 4.8, 2.45, 1.18, 1.1, [('v', -1.2, 1.55, 1.1, .9), ('h', .2, 1.55, .9, .85), ('l', .3, 1.55, .9, .85), ('r', -.6, 1.55, .8, .85), ('r', 0, 3.45, .6, .65)], (-1.3, .1), .5)
H2 = Haus(37, 10.6, 7.0, 3.35, 1.12, 0, [('v', -3.9, 1.8, 1.1, 1.1), ('v', -2.1, 1.8, .9, 1.1), ('v', 2.1, 1.8, .9, 1.1), ('v', 3.9, 1.8, 1.1, 1.1), ('h', -3.2, 1.8, 1.1, 1.0), ('h', 0, 1.8, 1.1, 1.0), ('h', 3.2, 1.8, 1.1, 1.0), ('l', -1.5, 1.8, 1.0, 1.0), ('l', 1.5, 1.8, 1.0, 1.0), ('r', -1.5, 1.8, 1.0, 1.0), ('r', 1.5, 1.8, 1.0, 1.0), ('l', 0, 4.7, 1.2, 1.1), ('r', 0, 4.7, 1.2, 1.1)], (-2.8, .3), .7, (-3.0, 3.0, 1.6))

# ---------------------------------------------------------------- Kleinkram
def glaslaterne(o=(0, 0, 0), s=1.):
    o = V(*o)
    def eisen(p):
        q = (p-o)/s; x, y, z = X(q); m = np.maximum(ab(x), ab(z)); d = np.maximum(m-.092, ab(y-.02)-.018); d = np.minimum(d, np.maximum(np.maximum(ab(ab(x)-.075), ab(ab(z)-.075))-.0085, ab(y-.15)-.13)); d = np.minimum(d, np.maximum(m-.095+np.maximum(y-.29, 0)*.85, np.maximum(.275-y, y-.385)))
        d = np.minimum(d, np.sqrt((np.hypot(x, y-.425)-.036)**2+z*z)-.006); return np.minimum(d, np.maximum(np.maximum(m-.079, ab(y-.15)-.004), .064-m))*s
    def glas(p): q = (p-o)/s; x, y, z = X(q); return np.maximum(np.maximum(ab(x), ab(z))-.066, ab(y-.155)-.118)*s
    def gl(P, N, C): C[:, 0] = 1; C[:, 1] = 0; C[:, 2] = np.clip(1.15-ab((P[:, 1]-o[1])/s-.13)*4.5, .25, 1)
    b = V(.12, .02, .12)*s; return [tl(eisen, o-b, o+b+V(0, .46, 0)*s, .0026*s, 'altes_eisen', varia()), tl(glas, o-b, o+b+V(0, .28, 0)*s, .006*s, 'laternenglas', gl)]
def laterne():
    def f(p):
        x, y, z = X(p); d = np.maximum(np.hypot(x+.02*np.sin(y*2), z)-.075+.008*y, np.maximum(y-2.75, -.5-y)); d = np.minimum(d, box(p, (.30, 2.52, 0), (.42, .045, .04), .012)); return np.minimum(d, seg(p, (.0, 2.05, 0), (.42, 2.50, 0))[0]-.032)+maser(p, 1, 3, .006)
    kappe = lambda p: smax(np.hypot(p[:, 0], p[:, 2])-.10, ab(p[:, 1]-2.80)-.06, .06)+.01*noise(p, 12, 2)
    k = lambda p: np.minimum.reduce([np.sqrt((np.hypot(p[:, 0]-.62, p[:, 1]-y0)-.020)**2+p[:, 2]**2)-.005 for y0 in (2.46, 2.425, 2.39)])
    return [tl(f, (-.15, -.5, -.15), (.8, 2.8, .15), .0065, 'altes_holz', varia()), tl(kappe, (-.2, 2.68, -.2), (.2, 2.95, .2), .010, 'schneedecke'), tl(k, (.55, 2.34, -.05), (.7, 2.5, .05), .0028, 'altes_eisen')]+glaslaterne((.62, 1.93, 0))
def handlaterne(): return glaslaterne((0, -.44, 0), .82)
def zaun(s):
    r = np.random.RandomState(s); A = [(r.uniform(-.03, .03), r.uniform(1.0, 1.25), r.uniform(-4, 4)) for _ in range(4)]; B = [[(-1.62, y+r.uniform(-.06, .06), r.uniform(-.03, .03)), (0, y+r.uniform(-.04, .04), .05*r.choice([-1, 1])), (1.62, y+r.uniform(-.06, .06), r.uniform(-.03, .03))] for y in (.30, .60, .90)]
    def f(p):
        d = np.full(len(p), 9., F)
        for i, (z, h, n) in enumerate(A): x, y, zz = X((p-V(-1.5+i, 0, z))@rot('z', n)); d = np.minimum(d, np.maximum(np.hypot(x, zz)-.062, np.maximum(-.5-y, y-h+.6*ab(x))))
        d = d+maser(p, 1, s, .005)
        for L in B: d = np.minimum(d, poly(p, L, [.047, .042, .036])+maser(p, 0, s+2, .005))
        return d
    def weiss(p): d = np.minimum.reduce([poly(p-V(0, .040, 0), L, [.040, .036, .030]) for L in B]); return d+.05*st(.0, .45, noise(p, 3.1, 3, seed=s))+.004*noise(p, 20, 2)
    return [tl(f, (-1.75, -.5, -.2), (1.75, 1.35, .2), .0070, 'altes_holz', varia()), tl(weiss, (-1.7, .2, -.15), (1.7, 1.15, .15), .0085, 'schneedecke')]
def fass():
    R = lambda y: .27+.065*(1-((y-.42)/.42)**2)
    def f(p): x, y, z = X(p); r = np.hypot(x, z); a = np.arctan2(z, x); d = np.maximum(r-R(y), ab(y-.42)-.42)+.008*fuge(a*.3, np.pi/30, .004); return np.maximum(d, -np.maximum(r-R(y)+.03, .80-y))+maser(p, 1, 2, .003)
    e = lambda p: np.minimum.reduce([np.maximum(ab(np.hypot(p[:, 0], p[:, 2])-.006-R(y0))-.006, ab(p[:, 1]-y0)-.022) for y0 in (.07, .24, .60, .77)]); s = lambda p: smax(np.hypot(p[:, 0], p[:, 2])-.27, ab(p[:, 1]-.86)-.05, .07)+.012*noise(p, 7, 2)
    return [tl(f, (-.4, -.02, -.4), (.4, .9, .4), .0056, 'altes_holz', varia()), tl(e, (-.4, 0, -.4), (.4, .85, .4), .0045, 'altes_eisen'), tl(s, (-.32, .75, -.32), (.32, .95, .32), .009, 'schneedecke')]
def kiste():
    def f(p):
        x, y, z = X(p); b = np.maximum(np.maximum(ab(x)-.42, ab(z)-.30), ab(y-.27)-.27); d = b+.014+.012*fuge(y, .135, .004); n = (ab(x) > .345).astype(int)+(ab(z) > .225)+(ab(y-.27) > .205); return np.where(n >= 2, np.minimum(d, b), d)+maser(p, 0, 5, .003)
    s = lambda p: smax(np.maximum(ab(p[:, 0])-.42, ab(p[:, 2])-.30), ab(p[:, 1]-.57)-.05, .07)+.014*noise(p, 5, 2); return [tl(f, (-.5, -.02, -.4), (.5, .62, .4), .0058, 'altes_holz', varia()), tl(s, (-.5, .48, -.38), (.5, .66, .38), .010, 'schneedecke')]
def karren():
    def rad(p, z0): x, y, z = p[:, 0], p[:, 1]-.62, p[:, 2]-z0; r = np.hypot(x, y); g = np.mod(np.arctan2(y, x), np.pi/5)-np.pi/10; d = np.minimum(np.maximum(ab(r-.56)-.048, ab(z)-.040), np.maximum(np.hypot(g*r, z)-.026, r-.55)); return np.minimum(d, np.maximum(r-.11, ab(z)-.12))
    def f(p):
        x, y, z = X(p); d = np.minimum(rad(p, .78), rad(p, -.78)); d = np.minimum(d, np.maximum(np.hypot(x, y-.62)-.05, ab(z)-.9)); d = np.minimum(d, bx(p, (-1.25, .72, -.62), (1.25, .78, .62))+.010*fuge(z, .155, .004))
        for sz in (-1, 1):
            for yy in (.92, 1.14): d = np.minimum(d, box(p, (0, yy, sz*.64), (1.27, .085, .018), .005))
            for xx in (-1.1, 0, 1.1): d = np.minimum(d, box(p, (xx, 1.0, sz*.675), (.035, .30, .028), .006))
            d = np.minimum(d, seg(p, (-1.2, .70, sz*.45), (3.0, .42, sz*.34))[0]-.038)
        for sx in (-1, 1): d = np.minimum(d, box(p, (sx*1.25, 1.0, 0), (.018, .21, .62), .005))
        return d+maser(p, 0, 7, .003)
    e = lambda p: np.minimum(*[np.maximum(ab(np.hypot(p[:, 0], p[:, 1]-.62)-.611)-.007, ab(p[:, 2]-s*.78)-.043) for s in (-1, 1)]); r = np.random.RandomState(5); K = [(V(r.uniform(-.1, .1), .88+.17*(i//5)+r.uniform(0, .03), -.46+.23*(i % 5)+.1*((i//5) % 2)), r.uniform(.07, .105), r.uniform(.8, 1.1)) for i in range(14)]
    holz = lambda p: np.minimum.reduce([np.maximum(np.hypot(p[:, 1]-c[1], p[:, 2]-c[2])-q, ab(p[:, 0]-c[0])-l) for c, q, l in K])+.010*noise(p, V(3, 22, 22), 3)
    s = lambda p: smax(np.maximum(ab(p[:, 0])-1.0, ab(p[:, 2])-.50), ab(p[:, 1]-1.30-.10*np.cos(p[:, 2]*2.6))-.07-.05*noise(p, 1.4, 3), .10)
    return [tl(f, (-1.4, -.02, -1.0), (3.1, 1.4, 1.0), .0082, 'altes_holz', varia()), tl(e, (-.7, -.05, -.9), (.7, 1.3, .9), .0060, 'altes_eisen'), tl(holz, (-1.3, .75, -.7), (1.3, 1.45, .7), .0085, 'blockholz', varia()), tl(s, (-1.15, 1.1, -.7), (1.15, 1.6, .7), .014, 'schneedecke')]
def brunnen():
    def st1(p): x, y, z = X(p); r = np.hypot(x, z); d = np.maximum(ab(r-.86)-.17, np.maximum(y-.82, -.4-y)); d, _ = quader(d, np.arctan2(z, x)*.85, y+.02, 3, .42, .27, .03); return rau(np.minimum(d, np.maximum(ab(r-.86)-.215, ab(y-.87)-.06)), p, 3, .014)
    def h(p):
        x, y, z = X(p); r = np.hypot(x, z); d = np.minimum.reduce([box(p, (s*.98, 1.25, 0), (.075, 1.35, .075), .012) for s in (-1, 1)]); d = np.minimum(d, np.maximum(np.hypot(y-1.85, z)-.075, ab(x)-1.18)); d = np.minimum(d, seg(p, (1.18, 1.85, 0), (1.30, 1.55, .12))[0]-.022); d = np.minimum(d, box(p, (0, 2.95, 0), (1.35, .05, .05), .01)); d = np.minimum(d, np.maximum(np.hypot(ab(z)*.62+(y-2.97)*.785, np.mod(x, .30)-.15)-.03, np.maximum(ab(x)-1.3, ab(z)-.95)))
        d = np.minimum(d, np.maximum(np.hypot(y-1.85, z)-.10+.012*ab(np.sin(x*95)), ab(x)-.28)); k = .05*(y-1.0); d = np.minimum(d, np.maximum(np.maximum(r-.14-k, ab(y-1.14)-.15), -np.maximum(r-.12-k, 1.03-y))); return np.minimum(d, np.maximum(r-.013, ab(y-1.55)-.28))+maser(p, 1, 6, .003)
    a = lambda p: (ab(p[:, 2])*.62+(p[:, 1]-3.02)*.785, ab(p[:, 2])*.785-(p[:, 1]-3.02)*.62)
    def d_(p): x = p[:, 0]; n, t = a(p); j = np.floor(t/.20); u = x/.14+.5*(j % 2); i = np.floor(u); ho = .02+.025*(t/.20-j)+.012*hsh(i, j)-.02*np.exp(-(np.minimum(u-i, 1-u+i)*.14/.006)**2); return np.maximum(np.maximum(n-ho, -n-.02)*.8, np.maximum(ab(x)-1.42, t-1.28))
    def s(p): x = p[:, 0]; n, t = a(p); return np.maximum(smax(n-.17-.07*noise(p, 1.1, 3, seed=4), smax(ab(x)-1.46, t-1.33, .12), .14), .03-n)*.85
    return [tl(st1, (-1.15, -.4, -1.15), (1.15, 1., 1.15), .0095, 'ruin', schnee()), tl(h, (-1.45, -.1, -1.0), (1.45, 3.1, 1.0), .0075, 'balken', varia()), tl(d_, (-1.5, 2.0, -1.25), (1.5, 3.15, 1.25), .0085, 'schindel', varia()), tl(s, (-1.7, 2.0, -1.4), (1.7, 3.4, 1.4), .0170, 'schneedecke')]
def sitzstamm():
    f = lambda p: np.minimum.reduce([np.maximum(np.hypot(p[:, 1]-.36, p[:, 2])-.19, ab(p[:, 0])-.95)]+[np.maximum(np.hypot(p[:, 0]-c, p[:, 2])-.14, ab(p[:, 1]-.08)-.16) for c in (-.6, .6)]); g = lambda p: smax(f(p), p[:, 1]-.43, .015)+.008*noise(p, V(2, 25, 25), 3); s = lambda p: smax(smax(ab(p[:, 0])-.9, ab(p[:, 2])-.15, .05), ab(p[:, 1]-.45)-.035-.03*noise(p, 2.5, 2), .05); return [tl(g, (-1.05, -.1, -.25), (1.05, .6, .25), .0070, 'blockholz', varia()), tl(s, (-1, .36, -.2), (1, .55, .2), .010, 'schneedecke')]
def rabe():
    def f(p):
        x, y, z = X(p); d = smin(ell(p, (0, 0, 0), (.055, .052, .17)), ell(p, (0, .022, -.165), (.036, .036, .048)), .05); d = smin(d, cone(p, (0, .018, -.20), (0, .008, -.255), .014, .002), .01); d = smin(d, np.maximum(np.maximum(ab(y-.004)-.006, ab(x)-.02-.22*(z-.13)), np.maximum(.10-z, z-.29+.3*ab(x))), .02)
        q = ab(x); hy = .018+.10*st(.0, .30, q)-.07*st(.3, .62, q); vor = -.075-.05*np.sin(np.clip(q/.3, 0, 1)*np.pi)+.24*st(.28, .66, q); hin = .105-.02*q-.030*ab(np.sin(q*46))*st(.18, .5, q); w = np.maximum(ab(y-hy)-.0065*(1-q*.9), np.maximum(q-.64, np.maximum(vor-z, z-hin-.10*st(.3, .6, q)))); return smin(d, w*.7, .02)
    return [tl(f, (-.7, -.12, -.3), (.7, .2, .34), .0042, 'rabe')]
def buendel():
    r = np.random.RandomState(2); K = [(V(r.uniform(-.04, .04), r.uniform(-.13, .13), .20+r.uniform(-.09, .09)), r.uniform(.018, .034), r.uniform(.30, .40), rot('z', r.uniform(-4, 4))) for _ in range(26)]
    def f(p): Q = [((p-c)@M, a, l) for c, a, l, M in K]; return np.minimum.reduce([np.maximum(np.hypot(q[:, 1], q[:, 2])-a, ab(q[:, 0])-l) for q, a, l in Q])+.004*noise(p, V(4, 40, 40), 2)
    s = lambda p: np.minimum.reduce([np.maximum(ab(np.sqrt((p[:, 1]/1.25)**2+(p[:, 2]-.20)**2)-.135)-.008, ab(p[:, 0]-x)-.014) for x in (-.2, .2)]); return [tl(f, (-.5, -.22, 0), (.5, .22, .4), .0045, 'balken'), tl(s, (-.25, -.22, 0), (.25, .22, .4), .0045, 'grip')]
def stab(): return [tl(lambda p: smin(np.maximum(np.hypot(p[:, 0]+.012*np.sin(p[:, 1]*5), p[:, 2]+.01*np.cos(p[:, 1]*4))-.017, np.maximum(-1.15-p[:, 1], p[:, 1]-.62)), ell(p, (0, .63, 0), (.032, .05, .032)), .02)+maser(p, 1, 2, .003), (-.08, -1.2, -.08), (.08, .72, .08), .0040, 'balken')]

J = dict(haus2=H2.teile, haus0=H0.teile, haus1=H1.teile, laterne=laterne, handlaterne=handlaterne, zaun0=lambda: zaun(3), zaun1=lambda: zaun(8), fass=fass, kiste=kiste, karren=karren, brunnen=brunnen, sitzstamm=sitzstamm, rabe=rabe, buendel=buendel, stab=stab)
def lauf(J, jobf):
    import multiprocessing as mp
    A = sys.argv[1:]; L = [n for n in J if not A or n in A]
    with mp.Pool(min(int(os.environ.get('KERNE', 7)), len(L))) as p:
        for n, t, k in p.imap_unordered(jobf, L): print('  %-10s %.0f s  %d Dreiecke' % (n, t, k), flush=True)
def job(n): t = time.time(); p = J[n](); skraw.write(os.path.join(OUT, n+'.skraw'), p); return n, time.time()-t, sum(len(x.tris) for x in p)
if __name__ == '__main__': lauf(J, job)
