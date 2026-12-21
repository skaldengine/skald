"""Alle Oberflächen von Skald/Winterwacht, komplett aus Mathematik erzeugt (keine Fotos, keine KI-Bilder).
Jeder Satz: Farbe, Höhe, Normale, Verdeckung/Rauheit/Metall, optional Maske. Alles kachelt nahtlos.
Aufruf: python art/textures.py [name ...]   (ohne Namen: alle)
"""
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import leise
import sys, os, time
import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree
from PIL import Image

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'cache', 'art', 'textures')
F = np.float32


# ------------------------------------------------------------------ kachelbare Bausteine
class Tile:
    def __init__(s, n, seed):
        s.n = n; s.seed = seed
        s.v, s.u = np.meshgrid((np.arange(n)+.5)/n, (np.arange(n)+.5)/n, indexing='ij')
        s.u = s.u.astype(F); s.v = s.v.astype(F)

    def perlin(s, fx, fy, seed, u=None, v=None):
        u = s.u if u is None else u; v = s.v if v is None else v
        g = np.random.RandomState(s.seed*977+seed).uniform(0, 2*np.pi, (fy, fx)); gx, gy = np.cos(g).astype(F), np.sin(g).astype(F)
        x = u*fx; y = v*fy; x0 = np.floor(x); y0 = np.floor(y); dx = x-x0; dy = y-y0; x0 = x0.astype(np.int32); y0 = y0.astype(np.int32)
        w = lambda t: t*t*t*(t*(t*6-15)+10); wx = w(dx); wy = w(dy); r = 0
        for j in (0, 1):
            for i in (0, 1):
                a = (y0+j) % fy; b = (x0+i) % fx
                r = r+(wx if i else 1-wx)*(wy if j else 1-wy)*(gx[a, b]*(dx-i)+gy[a, b]*(dy-j))
        return r*1.55

    def fbm(s, f, oct=5, gain=.5, seed=0, mode=None, u=None, v=None):
        fx, fy = f if isinstance(f, tuple) else (f, f); r = 0; a = 1; t = 0
        for o in range(oct):
            if max(fx, fy) > s.n/2.5: break
            q = s.perlin(int(fx), int(fy), seed*31+o, u, v)
            if mode == 'ridge': q = 1-2*np.abs(q)
            elif mode == 'billow': q = 2*np.abs(q)-.5
            r = r+a*q; t += a; a *= gain; fx *= 2; fy *= 2
        return r/t

    def warp(s, f, amt, seed=0, oct=3):
        """verzerrte Koordinaten, weiterhin periodisch"""
        return (s.u+amt*s.fbm(f, oct, seed=seed+501)) % 1, (s.v+amt*s.fbm(f, oct, seed=seed+502)) % 1

    def worley(s, fx, fy=None, seed=0, jitter=1., u=None, v=None):
        """F1, F2 (in Zellgrößen), Zufallswert je Zelle"""
        fy = fy or fx; r = np.random.RandomState(s.seed*131+seed); u = s.u if u is None else u; v = s.v if v is None else v
        j, i = np.meshgrid(np.arange(fy), np.arange(fx), indexing='ij')
        p = np.stack([(i.ravel()+.5+(r.rand(fx*fy)-.5)*jitter) % fx, (j.ravel()+.5+(r.rand(fx*fy)-.5)*jitter) % fy], 1)
        q = np.stack([(u*fx).ravel() % fx, (v*fy).ravel() % fy], 1)
        d, k = cKDTree(p, boxsize=[fx+1e-6, fy+1e-6]).query(q, 2, workers=4)
        return d[:, 0].reshape(s.n, s.n).astype(F), d[:, 1].reshape(s.n, s.n).astype(F), r.rand(fx*fy)[k[:, 0]].reshape(s.n, s.n).astype(F)

    def facetten(s, fx, fy, seed, kipp=1., u=None, v=None):
        """Bruchflächen: jede Zelle ist eine eigene schräge Ebene. Gibt Höhe, Rand (0 = Kante), Zufall"""
        r = np.random.RandomState(s.seed*313+seed); u = s.u if u is None else u; v = s.v if v is None else v; j, i = np.meshgrid(np.arange(fy), np.arange(fx), indexing='ij')
        p = np.stack([(i.ravel()+r.rand(fx*fy)) % fx, (j.ravel()+r.rand(fx*fy)) % fy], 1); q = np.stack([(u*fx).ravel() % fx, (v*fy).ravel() % fy], 1); d, k = cKDTree(p, boxsize=[fx+1e-6, fy+1e-6]).query(q, 2, workers=4); o = q-p[k[:, 0]]; o[:, 0] -= fx*np.round(o[:, 0]/fx); o[:, 1] -= fy*np.round(o[:, 1]/fy)
        g = r.normal(size=(fx*fy, 2))*kipp; c = r.rand(fx*fy); sh = (s.n, s.n); return ((g[k[:, 0]]*o).sum(1)+c[k[:, 0]]).reshape(sh).astype(F), (d[:, 1]-d[:, 0]).reshape(sh).astype(F), c[k[:, 0]].reshape(sh).astype(F)

    def blur(s, a, r): return gaussian_filter(a, r*s.n/2048, mode='wrap')

    def scratches(s, count, length, width, seed=0, angle=None, spread=3.2):
        """feine Kratzer als Linien mit weichem Rand"""
        r = np.random.RandomState(s.seed*17+seed); a = np.zeros((s.n, s.n), F)
        for _ in range(count):
            L = length*r.uniform(.3, 1.4)*s.n; th = (angle if angle is not None else 0)+r.uniform(-spread, spread)/2; m = int(L*1.5)+2
            t = np.linspace(0, 1, m); bend = r.normal()*.12
            x = r.uniform(0, s.n)+np.cos(th+bend*t)*L*t; y = r.uniform(0, s.n)+np.sin(th+bend*t)*L*t
            amp = np.sin(t*np.pi)**.6*r.uniform(.25, 1); a[y.astype(int) % s.n, x.astype(int) % s.n] = np.maximum(a[y.astype(int) % s.n, x.astype(int) % s.n], amp)
        return np.clip(gaussian_filter(a, width*s.n/2048, mode='wrap')*width*2.6, 0, 1)


def st(a, b, x): t = np.clip((x-a)/(b-a), 0, 1); return t*t*(3-2*t)
def lerp(a, b, t):
    a = np.asarray(a, F); b = np.asarray(b, F); t = np.asarray(t, F)
    if a.ndim == 1 or b.ndim == 1 or a.ndim == 3: t = t[..., None]
    return a+(b-a)*t
def rng01(a): lo, hi = np.percentile(a, [.2, 99.8]); return np.clip((a-lo)/(hi-lo), 0, 1).astype(F)
def srgb(c): c = np.clip(c, 0, 1); return np.where(c <= .0031308, c*12.92, 1.055*c**(1/2.4)-.055)


def save(name, T, col, h, rough, metal=0., size=1., depth=.01, ao=1., mask=None, extra_n=None):
    """h: 0..1, depth: Höhenunterschied in Metern bei Kachelgröße `size`"""
    n = T.n; h = np.broadcast_to(h, (n, n)).astype(F); k = depth/size*n/2
    gx = (np.roll(h, -1, 1)-np.roll(h, 1, 1))*k; gy = (np.roll(h, -1, 0)-np.roll(h, 1, 0))*k
    nx, ny = -gx, -gy
    if extra_n is not None: nx = nx+extra_n[0]; ny = ny+extra_n[1]
    l = 1/np.sqrt(nx*nx+ny*ny+1); nx, ny = nx*l, ny*l
    # Verdeckung aus der Höhe auf mehreren Größen
    occ = 0
    for r, w in ((3, .8), (10, .9), (32, .8), (90, .5)): occ = occ+w*np.clip((T.blur(h, r)-h)*depth/size*2048/(r*1.6), 0, 1)
    occ = np.clip(1-occ*.75*ao, .12, 1)
    os.makedirs(OUT, exist_ok=True); P = lambda s: os.path.join(OUT, f'{name}_{s}.png')
    to8 = lambda a: (np.clip(a, 0, 1)*255+.5).astype(np.uint8); full = lambda a: np.broadcast_to(np.asarray(a, F), (n, n))
    dith = np.random.RandomState(1).uniform(-.5, .5, (n, n, 1))/255
    Image.fromarray(to8(srgb(np.broadcast_to(col, (n, n, 3)))+dith)).save(P('base'), compress_level=1)
    Image.fromarray(to8(np.stack([nx*.5+.5, ny*.5+.5, np.ones_like(nx)], -1))).save(P('norm'), compress_level=1)
    Image.fromarray(to8(np.stack([occ, full(rough), full(metal)], -1))).save(P('orm'), compress_level=1)
    Image.fromarray(to8(h)).save(P('height'), compress_level=1)
    if mask is not None: Image.fromarray(to8(full(mask))).save(P('mask'), compress_level=1)


# ------------------------------------------------------------------ Schnee und Boden
def snow_fresh():
    T = Tile(4096, 1); big = T.fbm(3, 4, seed=1); drift = T.fbm((5, 9), 4, .45, 2, 'billow'); clump = T.fbm(24, 5, .55, 3, 'billow'); f1, f2, c = T.worley(260, seed=4); g1, g2, gc = T.worley(700, seed=5)
    grain = (1-np.clip(f1*1.5, 0, 1))*(.4+.6*c); fine = 1-np.clip(g1*1.4, 0, 1); pits = st(.18, .5, T.fbm(60, 4, .55, 7))
    h = rng01(.55*big+.28*drift+.20*clump+.055*grain+.02*fine-.06*pits)
    col = lerp((.80, .86, .94), (.93, .95, .98), rng01(clump+.6*big)); col = lerp(col, (.70, .79, .90), .45*pits); col = lerp(col, (.97, .98, 1.), .4*grain)
    # Maske: einzelne spiegelnde Eiskristalle für das Glitzern
    save('snow_fresh', T, col, h, .58+.18*fine-.10*grain, size=2., depth=.055, ao=.55, mask=(gc > .93)*fine)

def snow_packed():
    """festgetretener Schnee: überlagerte Mulden, Krümel, vereiste Stellen"""
    T = Tile(2048, 2); u, v = T.warp(5, .05); soft = T.fbm(6, 5, .52, 3); f1, _, c = T.worley(9, seed=1, u=u, v=v); dent = st(.75, .15, f1)*(.35+.65*c); chunk = T.fbm(16, 6, .58, 3, 'billow', u, v); k1, _, kc = T.worley(46, seed=6, u=u, v=v); crumb = st(.42, .12, k1)*(kc > .72); g1, _, gc = T.worley(300, seed=5); grain = 1-np.clip(g1*1.4, 0, 1)
    h = rng01(.55*soft-.42*dent+.26*chunk+.30*crumb+.05*grain); ice = st(.05, .35, T.fbm(5, 5, .6, 12))*dent
    col = lerp((.66, .75, .86), (.89, .93, .97), rng01(h+.25*chunk)); col = lerp(col, (.50, .63, .76), ice*.5); dirt = st(.10, .5, T.fbm(9, 6, .65, 20)); col = lerp(col, (.45, .40, .35), dirt*.14)
    save('snow_packed', T, col, h, .60-.30*ice+.1*grain, size=1.5, depth=.05, ao=.6, mask=(gc > .95)*grain)

def soil():
    """Aufgetaute Erde: Klumpen, Kiesel in vielen Größen, nasse Mulden, Nadeln, Halme"""
    T = Tile(4096, 3); u, v = T.warp(5, .05); kl, e, c = T.facetten(20, 20, 1, .7, u, v); klump = T.fbm(13, 7, .62, 2, 'billow', u, v); fein = T.fbm(90, 5, .62, 5, 'billow'); stein = np.zeros((T.n, T.n), F); sc = stein.copy()
    for n, w, q in ((17, .80, .42), (41, .70, .40), (95, .62, .38)): f1, _, k = T.worley(n, seed=n, u=u, v=v); m = np.sqrt(np.clip(1-((f1+.06*T.fbm(n*3, 3, seed=n+1))/q)**2, 0, 1))*(k > w); s = m*17/n*1.15; sc = np.where(s > stein, k*7 % 1, sc); stein = np.maximum(stein, s)
    da = st(.02, .10, stein); h = rng01(.50*klump+.16*T.blur(kl, 3)+.10*fein+.85*stein+.35*T.fbm(3, 4, seed=8)); nass = st(.52, .30, h)*(1-da)
    col = lerp((.034, .022, .014), (.150, .102, .066), rng01(klump+.5*fein+.2*c)); col = lerp(col, lerp((.075, .072, .070), (.27, .25, .225), sc), da*.95); col = col*(1-.55*nass[..., None]); n1 = T.scratches(2600, .016, 1.0, 5); n2 = T.scratches(700, .045, 1.0, 6); col = lerp(col, (.20, .105, .038), n1); col = lerp(col, (.36, .29, .15), n2); h = np.clip(h+.05*n1+.08*n2, 0, 1)
    save('soil', T, col, h, .88-.50*nass, size=1.5, depth=.075)

def ash():
    T = Tile(2048, 4); u, v = T.warp(7, .05); f1, f2, c = T.worley(18, seed=1, u=u, v=v); coal = st(.55, .40, f1)*(c > .42); q1, q2, qc = T.worley(64, seed=6); crack = st(.12, 0, q2-q1); fluff = T.fbm(14, 6, .6, 3, 'billow'); h = rng01(.4*fluff+.9*coal*np.sqrt(np.clip(1-f1*1.2, 0, 1))-.14*crack*coal+.05*T.fbm(200, 3, seed=9))
    col = lerp((.14, .135, .13), (.42, .41, .395), rng01(fluff)); col = lerp(col, lerp((.006, .006, .007), (.045, .042, .040), qc), coal); col = lerp(col, (.33, .32, .31), coal*st(.35, .6, T.fbm(30, 5, .6, 13))*.7)
    glow = coal*crack*st(.0, .35, T.fbm(4, 4, .55, 17))
    save('ash', T, col, h, .88-.25*coal, size=1., depth=.05, mask=glow)

# ------------------------------------------------------------------ Stein, Eis
def rock():
    """Gebrochener Fels: schräge Bruchflächen in drei Größen, Schichtung, wenige Risse, Flechten in Mulden"""
    T = Tile(4096, 5); u, v = T.warp(3, .10, 0, 5); a, ea, ca = T.facetten(4, 6, 1, .9, u, v); u2, v2 = T.warp(9, .022, 3, 4); b, eb, cb = T.facetten(11, 19, 2, .9, u2, v2); c, ec, cc = T.facetten(34, 60, 3, .9, *T.warp(24, .008, 5, 4)); lay = T.fbm((2, 22), 6, .58, 3, 'ridge', u, v); korn = T.fbm(40, 6, .66, 4); grob = T.fbm(5, 8, .55, 6)
    riss = st(.05, 0, np.abs(T.fbm(4, 6, .55, 10, u=u, v=v)))*st(.0, .3, T.fbm(3, 3, seed=21)); kante = .5*st(.10, 0, ea)+.35*st(.12, 0, eb)
    h = rng01(.95*T.blur(a, 2)+.42*T.blur(b, 1)+.13*c+.30*lay+.55*grob+.085*korn-.55*riss-.10*kante); hohl = np.clip((T.blur(h, 60)-h)*7, 0, 1); grat = np.clip((h-T.blur(h, 14))*16, 0, 1)
    col = lerp((.062, .062, .066), (.215, .203, .188), rng01(.55*ca+.35*cb+.25*cc+.8*grob+.35*lay+.25*korn)); col = lerp(col, (.175, .118, .070), .62*st(.02, .42, T.fbm(4, 7, .62, 9)+.25*lay)); col = lerp(col, (.040, .040, .046), .75*hohl); col = lerp(col, (.36, .345, .32), .55*grat); col = lerp(col, (.012, .012, .014), .85*riss)
    quarz = st(.014, .0, np.abs(T.fbm((3, 5), 6, .6, 12, u=u, v=v))); col = lerp(col, (.50, .48, .45), quarz*.6); li = st(.10, .26, T.fbm(10, 8, .74, 11))*st(.0, .22, T.fbm(3, 4, seed=13)); col = lerp(col, lerp((.10, .115, .055), (.30, .29, .17), rng01(T.fbm(70, 4, seed=14))), li*.7)
    save('rock', T, col, h, np.clip(.84-.22*quarz+.08*li-.14*grat, .3, 1), size=2., depth=.17)

def granit():
    """verwitterter Granit: Korn aus Quarz, Feldspat und Glimmer, Abplatzungen, wenige Risse, Flechten"""
    T = Tile(4096, 31); u, v = T.warp(3, .05); big = T.fbm(3, 6, .58, 1); mid = T.fbm(9, 7, .58, 2, 'billow', u, v); scal = T.fbm((4, 11), 7, .56, 3, 'ridge', u, v); pit = T.fbm(64, 6, .62, 4)
    f1, f2, c = T.worley(13, seed=1, u=(u+.03*T.fbm(20, 4, seed=40)) % 1, v=(v+.03*T.fbm(20, 4, seed=41)) % 1); spall = (c > .60)*st(.62, .50, f1+.12*T.fbm(30, 5, seed=42)); p1, _, pc = T.worley(110, seed=2); hole = st(.36, .10, p1)*(pc > .80)
    ln_ = np.abs(T.fbm(3, 7, .55, 10, u=u, v=v)); gate = st(-.02, .22, T.fbm(4, 3, seed=11)); crack = st(.011, .001, ln_)*gate; hair = st(.010, .0, np.abs(T.fbm(8, 6, .58, 12, u=u, v=v)))*st(.05, .3, T.fbm(5, 3, seed=13))
    k1, k2, kc = T.worley(430, seed=6); g1, g2, gc = T.worley(230, seed=7); q = st(.0, .30, k2-k1)
    h = rng01(.40*big+.36*mid+.22*scal+.13*pit-.30*spall*(.6+.4*mid)-.55*crack-.10*hair-.22*hole+.035*(kc-.5)+.03*(gc-.5))
    col = lerp((.075, .078, .086), (.250, .246, .238), rng01(big+.8*mid+.6*pit)); gr = lerp((.055, .055, .060), (.50, .49, .47), kc**1.6); col = lerp(col, gr, .34*q*(.4+.6*st(.2, .8, rng01(mid)))); col = lerp(col, (.30, .245, .205), .30*(gc > .72)*st(.0, .3, g2-g1))
    col = lerp(col, (.31, .30, .285), .45*spall); rust = st(.12, .5, T.fbm((6, 3), 6, .62, 20)); col = lerp(col, (.150, .098, .058), .30*rust); streak = st(.05, .45, T.fbm((26, 3), 5, .6, 21)); col = lerp(col, (.050, .052, .056), .38*streak); col = lerp(col, (.020, .020, .022), .85*crack+.4*hair+.55*hole)
    # Flechten: runde, vom Rand her wachsende Rosetten in zwei Arten
    li = 0
    for n, sd, thr, a, b in ((9, 50, .86, (.17, .19, .145), (.33, .35, .28)), (26, 51, .955, (.20, .105, .022), (.36, .20, .045)), (22, 52, .86, (.20, .21, .185), (.38, .39, .355))):
        r1, _, rc = T.worley(n, seed=sd, u=(u+.55/n*T.fbm(2*n, 6, .68, sd+20)) % 1, v=(v+.55/n*T.fbm(2*n, 6, .68, sd+21)) % 1); R = .14+.34*np.modf(rc*17.3)[0]; ring = r1/R; tex = rng01(T.fbm(170, 4, .7, sd+23, 'billow')+.5*T.fbm(60, 5, .65, sd+24)); m = (rc > thr)*st(1.05, .80, ring+.35*(tex-.5)); m = m*st(.18, .52, tex*.75+.45*st(.15, .9, ring)); col = lerp(col, lerp(a, b, np.clip(ring*.55+tex*.5, 0, 1)), m*.78); li = np.maximum(li, m); h = h+.030*m*(tex-.1)
    col = col*(.62+.62*rng01(h))[..., None]
    save('granit', T, col, np.clip(h, 0, 1), np.clip(.80+.10*li-.16*q*(kc > .8)+.06*pit-.12*streak, .3, 1), size=2., depth=.10)

def rost():
    """altes Eisen: Schmiedehaut, Rostblüten, tiefe Narben"""
    T = Tile(2048, 33); u, v = T.warp(6, .04); big = T.fbm(4, 6, .6, 1); r = st(-.15, .30, T.fbm(7, 7, .66, 2, u=u, v=v)); f1, _, c = T.worley(70, seed=3, u=u, v=v); scar = st(.45, .1, f1)*(c > .62)*r; fl = T.fbm(40, 6, .64, 4, 'billow'); g1, _, gc = T.worley(300, seed=5)
    h = rng01(.4*big+.45*r*fl-.55*scar+.05*gc); col = lerp((.060, .058, .058), (.150, .148, .150), rng01(fl+big)); rc = lerp((.070, .022, .009), (.310, .112, .030), rng01(fl+.7*big+.5*gc)); col = lerp(col, rc, r); col = lerp(col, (.028, .012, .008), .8*scar)
    save('rost', T, col, h, np.clip(.46+.42*r+.1*fl, 0, 1), metal=np.clip(1-r*1.1, 0, 1), size=.5, depth=.010)

def cloth_banner(): cloth('cloth_banner', 34, (.030, .006, .007), (.175, .022, .024), 170)

def ruin():
    """behauene, verwitterte Steinquader mit Fugen und eingeritzten Bändern"""
    T = Tile(4096, 6); rows = 6; y = T.v*rows; r = np.floor(y).astype(int); fy = y-r; rs = np.random.RandomState(5); edges = [np.sort((np.arange(3)+rs.uniform(-.17, .17, 3)+.5*(i % 2)/1.)/3 % 1) for i in range(rows)]
    wu = T.u+.006*T.fbm(9, 4, seed=1); wy = fy+.05*T.fbm(8, 4, seed=2); dx = np.ones_like(T.u); bid = np.zeros_like(T.u)
    for i in range(rows):
        m = r == i; uu = wu[m] % 1; e = edges[i]; d = np.min(np.abs((uu[:, None]-e[None]+.5) % 1-.5), 1); dx[m] = d*rows; bid[m] = (np.searchsorted(e, uu) % 3)*.31+i*.173
    dist = np.minimum(dx, np.minimum(wy, 1-wy)); bid = np.modf(np.sin(bid*91.7)*437.5)[0]*.5+.5; joint = st(.045, .012, dist); bev = st(.0, .11, dist)
    pit = T.fbm(30, 7, .64, 3); tool = T.fbm((90, 24), 4, .55, 4, 'ridge'); dmg = st(.12, .42, T.fbm(6, 7, .62, 6)+.5*(1-bev)); g1, g2, gc = T.worley(26, seed=7); chip = st(0, .1, g2-g1)*(.5+.5*gc)
    h = np.clip(.30+.42*bev+.10*(bid-.5)+.09*pit+.035*tool-dmg*(.20+.12*chip)-.18*joint, 0, 1); big = T.fbm(3, 5, .6, 8)
    col = lerp((.105, .100, .098), (.265, .250, .230), rng01(pit+.8*big+.9*bid)); col = lerp(col, (.20, .165, .125), .4*st(.1, .5, T.fbm(4, 5, .6, 9))); col = lerp(col, (.035, .032, .032), .85*joint+.25*dmg)
    streak = st(.1, .5, T.fbm((28, 3), 5, .6, 21)); col = lerp(col, (.055, .056, .058), .45*streak); li = st(.17, .28, T.fbm(9, 8, .7, 11)); col = lerp(col, (.20, .22, .11), li*.6); moss = joint*st(-.1, .2, T.fbm(7, 5, seed=30)); col = lerp(col, (.045, .065, .022), moss*.8)
    save('ruin', T, col, h, np.clip(.84-.10*streak+.05*li, 0, 1), size=3., depth=.10)

def ice():
    T = Tile(2048, 7); u, v = T.warp(3, .10); f1, f2, c = T.worley(4, seed=1, u=u, v=v); cr = st(.035, .0, f2-f1); g1, g2, _ = T.worley(9, seed=2, u=u, v=v); cr2 = st(.022, 0, g2-g1)*st(-.1, .3, T.fbm(3, 3, seed=3)); cloud = st(-.2, .5, T.fbm(5, 6, .6, 4)); b1, _, bc = T.worley(90, seed=5); bub = st(.30, .12, b1)*(bc > .82)*cloud; frost = st(.10, .42, T.fbm(7, 7, .66, 6))
    h = rng01(.4*T.fbm(4, 4, seed=8)-.45*cr-.2*cr2+.12*frost+.05*c); col = lerp((.035, .120, .190), (.22, .42, .54), cloud); col = lerp(col, (.70, .84, .92), np.clip(cr*.85+cr2*.6+bub*.7, 0, 1)); col = lerp(col, (.86, .91, .96), frost*.75)
    save('ice', T, col, h, np.clip(.07+.55*frost+.25*cr, 0, 1), size=1.5, depth=.02, ao=.4, mask=1-frost)

# ------------------------------------------------------------------ Holz
def bark():
    T = Tile(4096, 8); u, v = T.warp(5, .035); f1, f2, c = T.worley(15, 5, seed=1, u=u, v=v); e = f2-f1; plate = st(.02, .26, e); g1, g2, gc = T.worley(44, 18, seed=2, u=u, v=v); flake = st(0, .16, g2-g1); fib = T.fbm((160, 14), 5, .6, 3, 'ridge', u, v); n = T.fbm(20, 7, .62, 4)
    h = rng01(.70*plate*(.62+.38*c)+.12*plate*flake*(.5+.5*gc)+.08*fib+.09*n); col = lerp((.045, .026, .016), (.200, .130, .084), rng01(n+.6*fib)); col = lerp(col, (.27, .205, .150), .55*plate*gc*flake); col = lerp(col, (.012, .007, .005), st(.32, .02, h))
    li = st(.10, .22, T.fbm(10, 8, .7, 9))*plate; col = lerp(col, (.24, .27, .185), .7*li); save('bark', T, col, h, np.clip(.88-.12*plate*gc+.05*li, 0, 1), size=.7, depth=.028)

def wood():
    """gespaltenes Holz, Faser entlang V"""
    T = Tile(2048, 9); u, v = T.warp((3, 2), .035); ring = T.fbm((14, 1), 5, .62, 1, None, u, v); fib = T.fbm((240, 5), 4, .62, 2, 'ridge', u, v); fine = T.fbm((420, 16), 2, .6, 3); sp = st(.40, .75, T.fbm((60, 3), 4, .6, 4, 'ridge', u, v)); line = np.sin((u*26+ring*5)*2*np.pi)*.5+.5
    h = rng01(.45*fib+.35*ring+.15*fine-.55*sp+.15*line); col = lerp((.205, .115, .055), (.520, .355, .205), rng01(.8*ring+.35*fib+.5*line)); col = lerp(col, (.095, .052, .026), sp*.75); grey = st(.0, .5, T.fbm((8, 3), 5, .6, 8)); col = lerp(col, (.26, .235, .205), grey*.45)
    save('wood', T, col, h, np.clip(.72+.1*fine-.08*line, 0, 1), size=.5, depth=.006)

def wood_end():
    """Stirnholz: Jahresringe um die Bildmitte (nicht kachelnd)"""
    T = Tile(2048, 10); x = T.u-.5; y = T.v-.5; th = np.arctan2(y, x); r = np.hypot(x, y)*(1+.05*T.fbm(3, 4, seed=1)+.02*np.sin(3*th+1)); k = r*62+1.1*T.fbm(5, 4, seed=2); ring = np.modf(k)[0]; late = st(.35, .98, ring)*st(1., .97, ring); var = np.random.RandomState(3).uniform(.4, 1, 90)[np.clip(k.astype(int), 0, 89)]; ray = np.clip(T.fbm(260, 2, seed=4), -1, 1)
    crack = 0*x; rs = np.random.RandomState(6)
    for i in range(9): a = rs.uniform(-np.pi, np.pi); L = rs.uniform(.15, .46); d = np.abs(np.angle(np.exp(1j*(th-a-.35*np.sin(r*9+i)*.4))))*r; crack = np.maximum(crack, st(.0045*(1.2-r/L), .001, d)*st(L, L*.8, r)*st(.02, .06, r))
    saw = T.fbm((6, 300), 3, .6, 7); col = lerp((.58, .41, .245), (.27, .155, .075), late*var); col = lerp(col, (.185, .090, .045), st(.075, .02, r)); col = lerp(col, (.14, .10, .075), .55*st(.05, .5, T.fbm(6, 6, .65, 9))); col = lerp(col, (.012, .008, .006), crack); h = rng01(.6-.16*late+.10*ray+.12*saw-.9*crack)
    save('wood_end', T, col, h, .80, size=.3, depth=.006)

# ------------------------------------------------------------------ Metall, Stoff, Leder
def gold():
    T = Tile(2048, 11); ham = T.worley(26, seed=1)[0]; d = T.fbm(5, 6, .6, 2); fine = T.scratches(2600, .05, 1., 3); deep = T.scratches(120, .10, 1.7, 4); pit = st(.26, .5, T.fbm(80, 4, .6, 5)); tar = st(.05, .45, d+.25*T.fbm(30, 5, .6, 7)); h = np.clip(.62+.22*ham*ham-.20*deep-.05*fine-.16*pit, 0, 1)
    col = lerp((.90, .585, .205), (.98, .72, .34), rng01(d)); col = lerp(col, (.42, .235, .075), tar*.55); col = lerp(col, (.12, .065, .025), pit*.6); save('gold', T, col, h, np.clip(.17+.12*fine+.24*tar+.3*pit+.1*deep, 0, 1), 1-.25*pit, size=.25, depth=.0022, ao=.6)

def steel():
    """geschliffene Klinge, Schliff entlang U"""
    T = Tile(2048, 12); br = T.fbm((6, 380), 3, .65, 1); br2 = T.fbm((3, 90), 3, .6, 2); sc = T.scratches(500, .12, 1., 3, 0., .5); dm = np.sin((T.v*9+1.1*T.fbm(4, 5, .55, 5)+.6*T.fbm((2, 8), 3, seed=6))*2*np.pi)*.5+.5; stain = st(.15, .5, T.fbm(6, 6, .62, 7)); h = np.clip(.6+.10*br+.05*br2-.3*sc+.05*dm, 0, 1)
    col = lerp((.52, .535, .56), (.70, .715, .735), dm*.6+.4*rng01(br2)); col = lerp(col, (.33, .33, .335), stain*.25); save('steel', T, col, h, np.clip(.16+.05*br+.10*dm+.18*sc+.16*stain, .05, 1), 1., size=.25, depth=.0008, ao=.2)

def iron():
    """dunkles, geschmiedetes Rüstungseisen mit Rost und Schrammen"""
    T = Tile(4096, 13); u, v = T.warp(6, .02); ham, _, hc = T.worley(20, seed=1, u=u, v=v); ham = np.clip(ham, 0, 1); f = T.fbm(20, 8, .6, 2); rust = st(.10, .42, T.fbm(5, 8, .66, 3)+.10*ham); pit = st(.20, .5, T.fbm(70, 5, .62, 4))*(.35+.65*rust); deep = T.scratches(260, .09, 2., 5); fine = T.scratches(3500, .04, 1., 6); edge = st(.55, .8, T.fbm(9, 5, seed=9))
    h = np.clip(.55+.28*ham**2+.05*f-.22*deep-.22*pit+.05*rust, 0, 1); col = lerp((.085, .090, .098), (.200, .205, .215), rng01(f+.3*hc)); col = lerp(col, (.46, .47, .49), np.clip(deep*.8+fine*.35, 0, 1)); rc = lerp((.085, .030, .012), (.300, .120, .045), T.fbm(40, 5, .6, 12)*.5+.5); col = lerp(col, rc, rust*.62); col = lerp(col, (.02, .016, .014), pit*.6)
    save('iron', T, col, h, np.clip(.36+.34*rust+.2*pit-.10*deep+.06*f-.08*edge, .1, 1), np.clip(1-.8*rust-.3*pit, 0, 1), size=.8, depth=.007)

def enamel():
    T = Tile(2048, 14); cl = T.fbm(7, 6, .6, 1); sw = T.fbm(3, 5, .55, 2); sp, _, sc = T.worley(150, seed=3); fl = st(.25, .1, sp)*(sc > .8); cr1, cr2, _ = T.worley(12, seed=5); crack = st(.015, 0, cr2-cr1)*st(0, .3, T.fbm(4, 4, seed=7)); h = np.clip(.6+.12*sw-.35*crack, 0, 1)
    col = lerp((.006, .018, .120), (.018, .085, .400), rng01(cl+.5*sw)); col = lerp(col, (.32, .42, .62), fl*.35); col = lerp(col, (.01, .01, .02), crack); save('enamel', T, col, h, np.clip(.10+.08*rng01(cl)+.4*crack, 0, 1), 0., size=.12, depth=.0006, ao=.3)

def leather():
    T = Tile(2048, 15); u, v = T.warp(10, .015); f1, f2, c = T.worley(70, seed=1, u=u, v=v); cell = st(0, .28, f2-f1); g1, g2, _ = T.worley(150, seed=2, u=u, v=v); c2 = st(0, .3, g2-g1); wr = T.fbm(7, 6, .6, 3, 'ridge'); wear = st(.05, .5, T.fbm(5, 6, .6, 4)); sc = T.scratches(300, .05, 1.2, 6); h = np.clip(.18+.50*cell*(.75+.25*c)+.10*c2+.16*rng01(wr)-.15*sc, 0, 1)
    col = lerp((.012, .009, .008), (.052, .034, .024), h); col = lerp(col, (.150, .090, .055), wear*.32*cell); col = lerp(col, (.20, .13, .085), sc*.35); save('leather', T, col, h, np.clip(.62-.20*cell*(1-wear)+.08*wear, 0, 1), size=.2, depth=.0016)

def weave(T, nx, ny, seed, thick=1.):
    """Leinwandbindung mit gedrehten Fäden: Höhe, Fadenwert"""
    x = T.u*nx+.10*T.fbm(20, 3, seed=seed); y = T.v*ny+.10*T.fbm(20, 3, seed=seed+1); ix, iy = np.floor(x), np.floor(y); fx, fy = x-ix-.5, y-iy-.5; over = ((ix+iy) % 2) > .5
    prof = lambda a: np.sqrt(np.clip(1-(a/(.47*thick))**2, 0, 1)); warp_h = prof(fx)*(.6+.4*np.cos(fy*np.pi)*np.where(over, 1, -1)); weft_h = prof(fy)*(.6+.4*np.cos(fx*np.pi)*np.where(over, -1, 1)); h = np.maximum(warp_h, weft_h); is_w = warp_h > weft_h
    tw = np.where(is_w, np.sin((fy*3+fx*2.2)*2*np.pi), np.sin((fx*3+fy*2.2)*2*np.pi)); rs = np.random.RandomState(seed); tone = np.where(is_w, rs.rand(nx+2)[ix.astype(int) % nx], rs.rand(ny+2)[iy.astype(int) % ny]); return h+.10*tw*(h > .1), tone.astype(F)

def cloth(name, seed, dark, light, nx=128, dirt=(.05, .035, .025), size=.35):
    T = Tile(2048, seed); h, tone = weave(T, nx, nx, 1); fuzz = T.fbm(300, 2, .6, 5); wear = st(.05, .5, T.fbm(5, 7, .62, 6)); h = np.clip(.12+.72*h+.10*fuzz-.10*wear, 0, 1); col = lerp(dark, light, np.clip(.45*tone+.55*h+.12*fuzz, 0, 1)); col = lerp(col, dirt, wear*.45); fade = st(.1, .6, T.fbm(3, 5, seed=9)); col = lerp(col, np.asarray(light)*1.25, fade*.25); save(name, T, col, h, np.clip(.92-.05*h, 0, 1), size=size, depth=.0022)
def cloth_cloak(): cloth('cloth_cloak', 16, (.050, .010, .008), (.215, .036, .026))
def cloth_tunic(): cloth('cloth_tunic', 17, (.045, .044, .046), (.190, .180, .168), 160)
def cloth_boss(): cloth('cloth_boss', 18, (.010, .016, .030), (.055, .080, .125), 96, (.10, .11, .12))

def fur():
    """Fell: kurze, gelegte Haarsträhnen"""
    T = Tile(2048, 19); u, v = T.warp(5, .05); u2, v2 = T.warp(9, .02, 40); st1 = T.fbm((90, 10), 4, .62, 1, 'ridge', u, v); st2 = T.fbm((260, 22), 3, .6, 2, 'ridge', u2, v2); cl, _, cc = T.worley(26, 9, seed=3, u=u, v=v); h = rng01(.55*st1+.30*st2+.35*(1-np.clip(cl, 0, 1))+.1*cc)
    col = lerp((.055, .042, .034), (.40, .335, .265), h**1.4); col = lerp(col, (.62, .57, .50), st(.72, 1, h)*.6); save('fur', T, col, h, .85, size=.3, depth=.014)

def chain():
    """Kettenhemd: verschränkte Ringe mit echter Tiefe"""
    T = Tile(2048, 20); k = 18; H = np.zeros((T.n, T.n), F); tone = np.zeros_like(H); rs = np.random.RandomState(4)
    for row in range(2):
        for tilt in (1,):
            x = T.u*k+(.5*row); y = T.v*k*1.15//1*0+T.v*21-.5*row; ix, iy = np.floor(x), np.floor(y);
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    cx, cy = ix+ox+.5, iy+oy+.5; dx, dy = x-cx, y-cy; r = np.hypot(dx, dy); q = np.clip(1-((r-.56)/.155)**2, 0, 1); s = 1 if row else -1; z = np.sqrt(q)*.42+.30+s*.26*dy; z = np.where(q > 0, z, 0); m = z > H; H = np.where(m, z, H); tone = np.where(m, rs.rand(41, 41)[(cy.astype(int)) % 21, (cx.astype(int)) % k], tone)
    h = np.clip(H, 0, 1).astype(F); rust = st(.1, .45, T.fbm(6, 7, .64, 6)); col = lerp((.12, .125, .135), (.36, .37, .385), tone*.6+.4*h); col = lerp(col, (.19, .080, .032), rust*.55); col = lerp(col, (.008, .007, .007), st(.12, .0, h)); save('chain', T, col, h, np.clip(.34+.34*rust, 0, 1), np.where(h > .05, 1-.7*rust, 0.), size=.16, depth=.005)

# ------------------------------------------------------------------ Kleinzeug
def twig():
    T = Tile(1024, 21); n = T.fbm((40, 10), 6, .62, 1); col = lerp((.022, .014, .010), (.120, .078, .052), rng01(n)); save('twig', T, col, rng01(n), .8, size=.1, depth=.002)
def needle():
    T = Tile(1024, 22); n = T.fbm(12, 6, .6, 1); b = T.fbm(5, 4, seed=2); col = lerp((.012, .030, .016), (.052, .088, .032), rng01(n)); col = lerp(col, (.115, .066, .026), st(.25, .5, b)*.6); save('needle', T, col, rng01(n), .52, size=.3, depth=.0005)
def drygrass():
    T = Tile(1024, 23); n = T.fbm((60, 6), 5, .6, 1); save('drygrass', T, lerp((.19, .12, .05), (.45, .33, .17), rng01(n)), rng01(n), .7, size=.1, depth=.0006)
def bone():
    T = Tile(2048, 24); u, v = T.warp(5, .03); n = T.fbm((40, 8), 6, .6, 1, None, u, v); g1, g2, _ = T.worley(9, seed=2, u=u, v=v); cr = st(.02, 0, g2-g1); p = st(.25, .5, T.fbm(60, 4, .6, 4)); h = np.clip(.65+.12*n-.5*cr-.25*p, 0, 1); col = lerp((.34, .27, .18), (.66, .58, .45), rng01(n)); col = lerp(col, (.09, .06, .035), np.clip(cr+.6*p+.4*st(.1, .5, T.fbm(4, 6, .6, 7)), 0, 1)); save('bone', T, col, h, .58, size=.25, depth=.003)

def skin():
    """Haut: Poren, feine Fältchen, unregelmäßige Durchblutung"""
    T = Tile(2048, 25); u, v = T.warp(12, .01); p1, p2, _ = T.worley(170, seed=1, u=u, v=v); pore = st(.34, .05, p1); g1, g2, _ = T.worley(95, seed=2, u=u, v=v); line = st(.10, 0, g2-g1); n = T.fbm(5, 6, .6, 3); red = st(-.1, .5, T.fbm(4, 5, .6, 4)); h = np.clip(.62+.08*n-.30*pore-.16*line, 0, 1)
    col = lerp((.40, .235, .165), (.56, .365, .265), rng01(n)); col = lerp(col, (.47, .185, .135), red*.45); col = lerp(col, (.22, .11, .075), pore*.45+line*.12); fr, _, fc = T.worley(46, seed=6); col = lerp(col, (.24, .125, .075), st(.24, .08, fr)*(fc > .86)*.6); save('skin', T, col, h, np.clip(.50+.10*pore-.06*rng01(n), 0, 1), size=.12, depth=.0004, ao=.4)
def eye():
    T = Tile(1024, 26); r = T.fbm(9, 6, .62, 1, 'ridge'); col = lerp((.62, .58, .54), (.58, .20, .15), st(.62, .95, r)*.35); save('eye', T, col, .5+0*r, .10, size=.05, depth=.0001, ao=0.)

ALL = [granit, rost, cloth_banner, skin, eye, snow_fresh, snow_packed, soil, ash, rock, ruin, ice, bark, wood, wood_end, gold, steel, iron, enamel, leather, cloth_cloak, cloth_tunic, cloth_boss, fur, chain, twig, needle, drygrass, bone]
if __name__ == '__main__':
    want = sys.argv[1:]
    for f in ALL:
        if not want or f.__name__ in want:
            t = time.time(); f(); print(f.__name__, '%.1fs' % (time.time()-t), flush=True)
