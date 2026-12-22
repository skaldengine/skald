"""Oberflächen des Lindwurms, alles gerechnet: Haut, Leder, Horn, Maul, Auge und die Flughaut mit Adern, Narben und Rissen.
LAUT=1 python art/lindwurm_haut.py [koerper] [flughaut]      schreibt cache/art/textures/l_*"""
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import leise
import numpy as np, textures as X
from PIL import Image
from lindwurm import FING, ART
X.OUT = os.path.join(ART, 'textures'); st, lerp, rng = X.st, X.lerp, X.rng01; F = np.float32; PI = np.pi

def koerper():
    # Haut: winzige Körnerschuppen, Risse, Staub in den Fugen, abgeriebene Kuppen
    T = X.Tile(2048, 61); u, v = T.warp(6, .02); a, b, z = T.worley(58, 66, 1, .8, u, v); c, d, y = T.worley(150, 150, 2, .9); rand, rf = st(.02, .34, b-a), st(.02, .3, d-c); kup = np.sqrt(np.clip(1-(a/.8)**2, 0, 1)); gro = T.fbm(4, 6, .6, 3); riss = st(.03, 0, np.abs(T.fbm(7, 6, .6, 9)))*st(.05, .3, T.fbm(4, 3, seed=8))
    h = rng(rand*.5+kup*.45*(.6+.4*z)+.10*rf+.12*gro-.35*riss); col = lerp((.020, .017, .016), (.090, .072, .058), rng(.5*z+.9*gro+.25*kup)); col = lerp(col, (.045, .055, .050), .55*st(.05, .45, T.fbm(6, 6, .6, 14))); col = lerp(col, (.16, .13, .10), .40*st(.72, .98, h)); col = lerp(col, (.055, .042, .030), .6*(1-rand))
    X.save('l_haut', T, col, h, np.clip(.50+.28*(1-rand)-.14*kup*z+.12*gro, .22, 1), size=1.3, depth=.018)
    # Leder: Bauch, Narben, Kehle
    T = X.Tile(2048, 62); u, v = T.warp(5, .04); f = T.fbm((9, 26), 6, .58, 2, 'ridge', u, v); a, b, z = T.worley(80, 80, 1, .9, u, v); r = st(.02, .3, b-a); g = T.fbm(5, 6, .6, 4); h = rng(.55*f+.35*r+.25*g); col = lerp((.115, .070, .044), (.340, .235, .150), rng(h+.7*g)); col = lerp(col, (.20, .065, .042), .5*st(.05, .4, T.fbm(4, 5, .6, 11))); col = lerp(col, (.05, .034, .026), .7*st(.45, .15, h))
    X.save('l_leder', T, col, h, np.clip(.56+.25*(1-h), 0, 1), size=1.1, depth=.02)
    T = X.Tile(1024, 63); f = T.fbm((60, 4), 5, .6, 1, 'ridge'); g = T.fbm(6, 6, .6, 2); r = st(.55, .8, T.fbm((5, 40), 5, .6, 4, 'ridge')); h = rng(.6*f+.5*g-.5*r); col = lerp((.06, .048, .036), (.33, .27, .19), rng(h+.4*g)); col = lerp(col, (.03, .024, .02), .6*r); X.save('l_horn', T, col, h, np.clip(.48+.3*(1-h), 0, 1), size=.5, depth=.008)
    T = X.Tile(1024, 64); f = T.fbm(8, 6, .6, 1); a, b, z = T.worley(40, 40, 1); h = rng(.6*f+.4*np.sqrt(np.clip(1-a*a*1.6, 0, 1))); ad = st(.6, .85, T.fbm((8, 5), 6, .6, 7, 'ridge')); col = lerp((.09, .022, .020), (.30, .095, .080), h); col = lerp(col, (.10, .015, .03), .6*ad); X.save('l_maul', T, col, h, .28+.2*(1-h), size=.5, depth=.008)
    # Auge: Bernstein mit Schlitz. v = 1 ist die Blickrichtung
    T = X.Tile(512, 65); th = (1-T.v)*PI; al = 2*PI*T.u; x, y = th*np.cos(al), th*np.sin(al); fas = T.fbm((46, 2), 4, .6, 2, 'ridge'); q = th/.80; pup = st(.03, -.02, np.abs(x)-.13*np.sqrt(np.clip(1-(y/.66)**2, 0, 1))); pup = np.where(np.abs(y) > .66, 0, pup); iris = st(1.02, .93, q); c = np.broadcast_to(np.array([.20, .12, .07], F), (512, 512, 3))
    ic = lerp((1., .62, .10), (.42, .06, .01), np.clip(q*1.1+.35*fas, 0, 1)); ic = lerp(ic, (.02, .005, .0), st(.8, .97, q)); c = lerp(c, ic, iris); c = lerp(c, (.002, .002, .002), pup); X.save('l_auge', T, c, np.clip(.5+.1*fas*iris, 0, 1), .09, size=.25, depth=.002, ao=0, mask=iris*(1-pup)*st(1.0, .3, q)*(.45+.55*rng(fas)))

def auf(P, t): s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]; s /= s[-1]; return np.array([np.interp(t, s, P[:, i]) for i in range(2)])
def flughaut():
    """Eine Fläche für den ganzen Flügel, u entlang der Spannweite, v nach hinten. Adern folgen den Fingern, Alpha schneidet Risse und Löcher"""
    NX, NY = 4096, 2048; T = X.Tile(4096, 66); XX, ZZ = np.meshgrid(((np.arange(NX)+.5)/NX*13.4+.3).astype(F), ((np.arange(NY)+.5)/NY*8.4+2.9).astype(F)); f = lambda *a, **k: T.fbm(*a, **k)[::2]
    # Winkel um das Handgelenk: Adern strahlen aus und verzweigen sich nach außen
    wx, wz = XX+.35*f(5, 5, .55, 1), ZZ+.35*f(5, 5, .55, 2); an = np.arctan2(wx-6.7, wz-3.4); r = np.hypot(wx-6.7, wz-3.4); ader = np.zeros((NY, NX), F)
    for k, (n, s, a) in enumerate(((5, .050, 1.), (13, .030, .8), (29, .017, .6), (61, .009, .42))): d = np.abs(np.modf(an*n/PI+9.5+.22*f(4+3*k, 4, .55, 20+k))[0]-.5)*2; ader = np.maximum(ader, a*st(s*9/np.maximum(r, .8)*n/6, 0, d)*st(.3*k, .3*k+1.2, r))
    a, b, _ = T.worley(26, 26, 3, .95); ader = np.maximum(ader, .45*st(.05, 0, (b-a))[::2]*st(.0, .2, f(7, 4, seed=31))); fein = f(90, 4, .6, 5, 'ridge'); fal = f((40, 9), 5, .58, 6, 'ridge'); fleck = f(4, 6, .6, 7)
    F3_ = [np.array(FING[k])[:, [0, 2]] for k in range(4)]+[np.array([[.6, 4.45], [3.35, 5.75], [6.75, 3.45]])]
    h = rng(.45*ader+.25*fal+.10*fein+.12*fleck); col = lerp((.034, .023, .020), (.120, .070, .050), rng(fleck+.5*fal)); col = lerp(col, (.035, .010, .009), .94*np.clip(ader*1.5, 0, 1)); col = lerp(col, (.040, .022, .018), .75*st(.05, .55, f(5, 6, .62, 15))); col = lerp(col, (.045, .034, .028), .55*st(.0, .45, f(9, 6, .6, 12))); col = col*(.85+.25*fein)[..., None]
    # An den Fingern und zum Arm hin ist die Haut dicker und fast schwarz, in der Mitte der Felder dünn und rötlich
    ab = np.full((NY, NX), 9., F)
    for P in F3_:
        for a_, b_ in zip(P[:-1], P[1:]): d_ = b_-a_; q_ = np.clip(((XX-a_[0])*d_[0]+(ZZ-a_[1])*d_[1])/(d_@d_), 0, 1); ab = np.minimum(ab, np.hypot(XX-a_[0]-q_*d_[0], ZZ-a_[1]-q_*d_[1]))
    dick = st(.75, .05, ab+.35*f(8, 5, .6, 51)); col = lerp(col, col*(.42, .46, .52), dick)
    # Löcher, vor allem außen, und Risse von der Hinterkante herein: ausgefranst, der Rand dunkel vernarbt
    rs = np.random.default_rng(4); F3 = [np.array(FING[k])[:, [0, 2]] for k in range(4)]; loch = np.full((NY, NX), 9., F); fr = .20*f(26, 5, .62, 40)+.10*f(90, 3, .6, 41); hand = np.array([6.7, 3.4])
    for _ in range(34):
        k = rs.integers(0, 4); t = rs.uniform(.35, .97); q = rs.uniform(.25, .75); p = auf(F3[k], t)*q+(auf(F3[k+1], t) if k < 3 else np.array([.8, 4.5+4*t]))*(1-q); o = p-hand; w = np.arctan2(o[0], o[1])+rs.normal(0, .12); L, B = rs.uniform(.03, .20)*(1+3*(t > .8)), rs.uniform(.012, .06)
        u = (XX-p[0])*np.sin(w)+(ZZ-p[1])*np.cos(w); v_ = (XX-p[0])*np.cos(w)-(ZZ-p[1])*np.sin(w); loch = np.minimum(loch, np.sqrt((u/L)**2+(v_/B)**2)-1)
    wu = .55*f(9, 5, .6, 44)+.16*f(34, 4, .6, 45)
    rs_b = rs.uniform(.05, .17, 11)
    for i in range(11):
        k = i % 3; q = rs.uniform(.12, .88); a = auf(F3[k], .99)*q+auf(F3[k+1], .99)*(1-q); l = np.linalg.norm(hand-a); d = (hand-a)/l; L = rs.uniform(.5, 2.1)+l*.8*q*(1-q); u = (XX-a[0])*d[0]+(ZZ-a[1])*d[1]; v_ = np.abs(-(XX-a[0])*d[1]+(ZZ-a[1])*d[0]+.10*np.sin(u*3+k)); loch = np.minimum(loch, np.where(u < L, (v_-rs_b[i]*np.clip(1-u/L, 0, 1)**1.2*(1+2*np.abs(wu)))/.05, 9))
    m = loch+fr*3; al = st(-.05, .12, m); narbe = st(1.6, .1, m); col = lerp(col, (.030, .018, .014), .8*narbe); h = np.clip(h+.25*narbe, 0, 1)
    k = .022/3.27e-3*.5; gx = (np.roll(h, -1, 1)-np.roll(h, 1, 1))*k; gy = (np.roll(h, -1, 0)-np.roll(h, 1, 0))*k; l = 1/np.sqrt(gx*gx+gy*gy+1); to = lambda a: (np.clip(a, 0, 1)*255+.5).astype(np.uint8)
    for n, a in (('base', X.srgb(col)), ('alpha', al), ('norm', np.stack([-gx*l*.5+.5, -gy*l*.5+.5, np.ones_like(l)], -1)), ('orm', np.stack([np.clip(.75+.3*h, 0, 1), np.clip(.46+.2*(1-h), 0, 1), 0*h], -1)), ('height', h)): Image.fromarray(to(a)).save(os.path.join(X.OUT, f'l_flughaut_{n}.png'), compress_level=1)

if __name__ == '__main__':
    for a in sys.argv[1:] or ['koerper', 'flughaut']: globals()[a]()
