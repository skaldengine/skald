"""Oberflächen des Helden: gekachelte Sätze (Eisen, Bronze, Leder, Wolle, Leinen, Borte, Brokat, Schnur, Haar, Schlamm), der Lamellenatlas
und das Backen einmaliger Sätze für Maske, Brust und Tierköpfe. Aufruf: python art/held_tex.py [name …]"""
import os; os.environ.setdefault('LAUT', '1')
from held_form import *
import textures as X
from textures import Tile, st, lerp, rng01, save, srgb

# ---------------------------------------------------------------- Gekachelt
def h_eisen():
    """Geschwärztes Schmiedeeisen: flache Hammerschläge, Brünierung, wenig Rost, blanke Schrammen"""
    T = Tile(2048, 101); u, v = T.warp(7, .02); ham, _, hc = T.worley(9, seed=1, u=u, v=v); ham = np.clip(ham, 0, 1); f = T.fbm(16, 7, .6, 2); big = T.fbm(3, 5, .6, 3); rost = st(.16, .46, T.fbm(6, 8, .66, 4)+.12*big); narbe = st(.22, .5, T.fbm(64, 5, .62, 5))*(.25+.75*rost); tief = T.scratches(70, .11, 1.6, 6); fein = T.scratches(1500, .045, .8, 7)
    h = np.clip(.55+.30*ham**2+.05*f-.20*tief-.03*fein-.25*narbe+.04*rost, 0, 1); c = lerp((.052, .054, .060), (.135, .132, .130), rng01(f+.5*big+.3*hc)); c = lerp(c, (.36, .345, .325), np.clip(tief*.6+fein*.30, 0, 1)); c = lerp(c, lerp((.050, .022, .012), (.175, .078, .034), T.fbm(40, 5, .6, 12)*.5+.5), rost*.62); c = lerp(c, (.022, .017, .014), narbe*.7)
    save('h_eisen', T, c, h, np.clip(.44+.30*rost+.2*narbe-.12*tief-.05*fein+.09*f+.07*big, .1, 1), np.clip(1-.75*rost-.3*narbe, 0, 1), size=.30, depth=.0016, ao=.7)
def h_bronze():
    """Gealterte Bronze: braune Haut, Reste von Glanz, Gusskorn, feine Schrammen"""
    T = Tile(2048, 102); big = T.fbm(3, 6, .6, 1); f = T.fbm(14, 7, .62, 2); korn = T.fbm(120, 4, .6, 3); fleck = st(.02, .42, T.fbm(7, 7, .64, 4)); pore, _, pc = T.worley(110, seed=5); gr = np.clip((pc-.50)*2, 0, 1)**1.6; pore = st(.40, .10, (pore+.16*korn+.10*f)/(gr+.05))*st(-.10, .35, T.fbm(9, 5, .6, 12)); tief = T.scratches(70, .09, 1.5, 6); fein = T.scratches(1700, .04, .8, 7)
    h = np.clip(.6+.08*f+.05*korn-.30*pore-.18*tief-.03*fein, 0, 1); c = lerp((.115, .066, .034), (.300, .172, .078), rng01(f+.8*big)); c = lerp(c, (.62, .40, .19), np.clip(.55*tief+.32*fein+.35*st(.62, .95, rng01(big+.4*f)), 0, 1)); c = lerp(c, (.062, .040, .026), fleck*.62); c = lerp(c, (.030, .021, .014), pore*.6)
    save('h_bronze', T, c, h, np.clip(.36+.22*fleck+.3*pore+.10*f-.06*fein+.06*korn, .12, 1), np.clip(1-.30*fleck-.6*pore, 0, 1), size=.22, depth=.0009, ao=.6)
def h_patina():
    """Dunkler Belag in den Vertiefungen: Ruß, Erde, ein Hauch Grünspan"""
    T = Tile(1024, 103); f = T.fbm(12, 7, .64, 1); g = st(.05, .5, T.fbm(8, 7, .66, 2)); k = T.fbm(110, 4, .62, 3); h = rng01(.6*f+.4*k); c = lerp((.018, .015, .012), (.062, .048, .034), h); c = lerp(c, lerp((.035, .052, .042), (.115, .165, .130), h), g*.75); save('h_patina', T, c, h, .82+.1*k, 0., size=.2, depth=.0016)
def h_leder():
    """Dunkles, benutztes Leder: Narben ohne Zellmuster, Knickfalten, blanke und trockene Stellen"""
    T = Tile(2048, 104); u, v = T.warp(9, .03); u2, v2 = T.warp(23, .010, 7); narb = T.fbm(105, 5, .62, 1, 'billow', u2, v2); g1, g2, gc = T.worley(150, 118, seed=2, u=u2, v=v2); zell = st(.0, .34, g2-g1); knick = st(.62, .97, T.fbm((7, 10), 6, .60, 3, 'ridge', u, v)); fein = st(.55, .95, T.fbm((26, 32), 4, .6, 4, 'ridge', u2, v2)); big = T.fbm(4, 6, .6, 5); sc = T.scratches(260, .05, 1.1, 6); ab = st(.08, .5, T.fbm(6, 7, .64, 8))
    h = rng01(.34*rng01(narb)+.16*zell*(.6+.4*gc)-.42*knick-.20*fein-.14*sc+.12*big); c = lerp((.022, .013, .009), (.092, .050, .030), rng01(h+.5*big)); c = lerp(c, (.185, .108, .064), ab*.42*h); c = lerp(c, (.21, .135, .085), sc*.45); c = lerp(c, (.012, .008, .006), knick*.55)
    save('h_leder', T, c, h, np.clip(.60-.16*(1-ab)*h+.14*ab+.12*knick, .2, 1), size=.26, depth=.0020)
def stoff(name, seed, dunkel, hell, nx, size, koeper=False, tiefe=.0011, noppen=.5, rauh=.90):
    """Gewebe: Leinwand oder Köper mit ungleichen, gedrehten Fäden, Noppen, Pillingflusen"""
    T = Tile(2048, seed); r = np.random.RandomState(seed); wx, wy = T.fbm(14, 4, .55, 1)*.45, T.fbm(14, 4, .55, 2)*.45; x = T.u*nx+wx; y = T.v*nx+wy; ix, iy = np.floor(x).astype(int), np.floor(y).astype(int); fx, fy = x-ix-.5, y-iy-.5
    if koeper: ph = ((ix+iy) % 4); over = ph < 2; k = np.where(over, np.where(ph == 0, fy-.5+.0, fy+.5), np.where(ph == 2, fx-.5, fx+.5))*.5
    else: over = ((ix+iy) % 2) > 0; k = np.where(over, fy, fx)
    dick = .40+.10*r.rand(nx+3)[ix % nx], .40+.10*r.rand(nx+3)[iy % nx]; q = lambda a, w: np.sqrt(np.clip(1-(a/w)**2, 0, 1)); hx, hy = q(fx, dick[0]), q(fy, dick[1]); wel = np.cos(k*np.pi); h = np.where(over, np.maximum(hx*(.55+.45*wel), hy*.35), np.maximum(hy*(.55+.45*wel), hx*.35)); dreh = np.where(over, np.sin((fy*2.2+fx*1.6)*2*np.pi), np.sin((fx*2.2+fy*1.6)*2*np.pi)); ton = np.where(over, r.rand(nx+3)[ix % nx], r.rand(nx+3)[iy % nx]).astype(F)
    fus = T.fbm((180, 120), 3, .6, 5); flu = T.scratches(1500, .016, .8, 9); big = T.fbm(4, 6, .6, 6); aus = st(.05, .5, T.fbm(5, 6, .62, 7)); no = st(.36, .14, T.worley(26, seed=8)[0])*(T.worley(26, seed=8)[2] > .86); h = np.clip(.14+.60*h+.06*dreh*(h > .2)+.10*fus+.10*flu+.18*noppen*no, 0, 1)
    c = lerp(dunkel, hell, np.clip(.30*ton+.50*h+.14*fus+.16*big+.05, 0, 1)); c = lerp(c, np.asarray(hell)*1.35, .30*aus*h); c = lerp(c, np.asarray(hell)*1.2, flu*.35); save(name, T, c, h, np.clip(rauh-.06*h, 0, 1), size=size, depth=tiefe, ao=.8)
def h_wolle(): stoff('h_wolle', 105, (.040, .006, .005), (.215, .028, .020), 112, .20, True, .0012, .8)
def h_leinen(): stoff('h_leinen', 106, (.028, .024, .021), (.125, .108, .090), 128, .17, False, .0009, .5)
def h_steppe(): stoff('h_steppe', 107, (.050, .020, .014), (.200, .082, .050), 120, .16, False, .0009, .3)

def muster(n, wieder, seed=0):
    """Ranken- und Wolkenmuster als Abstandsfeld in [0,1]², kachelt in u; wieder = Höhe/Breite"""
    a, b = np.meshgrid((np.arange(n)+.5)/n, (np.arange(int(n*wieder))+.5)/n); D = np.full(a.shape, 9., F)
    def zug(q, r):
        nonlocal D
        q = np.asarray(q, float); q = spline(np.c_[q, np.broadcast_to(np.asarray(r, float), len(q))], max(len(q)*6, 12))
        for o in (-1, 0, 1):
            for p0, p1 in zip(q[:-1], q[1:]):
                x0, x1 = min(p0[0], p1[0])+o-.05, max(p0[0], p1[0])+o+.05; y0, y1 = min(p0[1], p1[1])-.05, max(p0[1], p1[1])+.05; i0, i1, j0, j1 = [int(np.clip(k*n, 0, l)) for k, l in ((x0, n), (x1, n), (y0, a.shape[0]), (y1, a.shape[0]))]
                if i1 <= i0 or j1 <= j0: continue
                X_, Y_ = a[j0:j1, i0:i1]-o, b[j0:j1, i0:i1]; d = p1[:2]-p0[:2]; t = np.clip(((X_-p0[0])*d[0]+(Y_-p0[1])*d[1])/(d@d+1e-12), 0, 1); e = np.hypot(X_-p0[0]-t*d[0], Y_-p0[1]-t*d[1])-(p0[2]+(p1[2]-p0[2])*t); D[j0:j1, i0:i1] = np.minimum(D[j0:j1, i0:i1], e)
    return zug, lambda: D
def h_borte():
    """Brokatborte: 24 cm Rapport, 12 cm breit; Goldfaden auf dunklem Grund, abgewetzt. v = 0 innen, 1 außen am Saum"""
    n = 2048; zug, fertig = muster(n, .5); W = .5
    for k in range(2):
        x = .25+.5*k; s = 1 if k == 0 else -1; m = .25
        for sx in (-1, 1): q = spirale((x+sx*.075, m+s*.030), .062, .010, 90 if s > 0 else -90, 1.45*sx*s, 22); zug(q[::-1], np.linspace(.0052, .0095, 22)); zug([(x+sx*.137*0+sx*.075, m+s*.092), (x+sx*.03, m+s*.110), (x, m+s*.085)], [.009, .008, .004]); zug([(x+sx*.137, m+s*.03), (x+sx*.16, m-s*.05), (x+sx*.215, m-s*.09), (x+sx*.25, m-s*.06)], [.0085, .009, .0075, .004]); zug([(x+sx*.165, m-s*.055), (x+sx*.14, m-s*.10), (x+sx*.10, m-s*.105), (x+sx*.085, m-s*.075), (x+sx*.11, m-s*.06)], [.008, .008, .007, .006, .004])
        for a in range(5): g = np.pi*(.5+a/5*2); zug([(x+np.cos(g)*.010, m-s*.035+np.sin(g)*.010), (x+np.cos(g)*.030, m-s*.035+np.sin(g)*.030)], [.007, .014])
    D = fertig(); a, b = np.meshgrid((np.arange(n)+.5)/n, (np.arange(n//2)+.5)/n); T = Tile(2048, 108); r = lambda y0, w: np.abs(b-y0)-w
    mae = np.minimum(np.abs(((a*24) % 1)-.5)/24*1.1, 9); zick = np.abs(b-(.452+.012*np.abs(((a*24) % 1)*2-1)))-.0042; zick2 = np.abs(b-(.048-.012*np.abs(((a*24) % 1)*2-1)))-.0042; D = np.minimum.reduce([D, r(.415, .0055), r(.085, .0055), r(.483, .006), r(.017, .006), zick, zick2])
    half = lambda q: q[:n//2]; T2 = Tile(n, 109); fa = 180; sch = np.sin(T2.v*fa*2*np.pi)*.5+.5; ket = np.sin(T2.u*fa*1.2*2*np.pi)*.5+.5; stich = np.abs(((T2.u*fa*.6+np.floor(T2.v*fa)*.37) % 1)-.5)*2; wear = half(st(.02, .42, T2.fbm(5, 7, .62, 6))); fein = half(T2.fbm(260, 2, .6, 7)); gold = st(.0022, -.0010, D+.0016*half(T2.fbm(70, 3, .6, 3)))*(1-.55*wear*half(st(-.1, .4, T2.fbm(26, 5, .6, 8))))
    hg = .55+.25*half(sch)*half(st(.05, .3, stich)); hb = .20+.14*half(ket)*half(sch); h = hb+(hg-hb)*gold+.05*fein; c0 = lerp((.022, .008, .010), (.085, .020, .022), half(ket)*.5+.4*half(rng01(T2.fbm(6, 5, seed=11)))); c1 = lerp((.155, .088, .030), (.52, .335, .125), half(sch)*.6+.4*half(T2.fbm(30, 4, seed=12)*.5+.5)); c = lerp(c0, c1, gold); c = lerp(c, (.075, .050, .034), wear*.45)
    platt('h_borte', c, h, np.clip(.88-.36*gold+.2*wear, 0, 1), .55*gold*(1-wear*.7), .24, .0011)
def h_brokat():
    """Brokat für den Schurz: Wolkenrauten in stumpfem Ocker auf dunklem Rot, kachelt in beiden Richtungen"""
    n = 2048; zug, fertig = muster(n, 1.); 
    for cx, cy in ((.25, .25), (.75, .75)):
        for sx in (-1, 1):
            for sy in (-1, 1): q = spirale((cx+sx*.085, cy+sy*.060), .058, .010, 0 if sx < 0 else 180, 1.35*sx*sy, 20); zug(q[::-1], np.linspace(.005, .0095, 20)); zug([(cx+sx*.03, cy+sy*.06), (cx+sx*.015, cy+sy*.12), (cx, cy+sy*.175)], [.009, .008, .003]); zug([(cx+sx*.143, cy+sy*.05), (cx+sx*.185, cy+sy*.02), (cx+sx*.225, cy)], [.008, .007, .003])
        for a in range(6): g = np.pi*a/3; zug([(cx+np.cos(g)*.008, cy+np.sin(g)*.008), (cx+np.cos(g)*.024, cy+np.sin(g)*.024)], [.005, .009])
    for k in range(4):
        for s in (-1, 1): p = np.array([(.0, .5*(k % 2)), (.25, .5*(k % 2)+.25*s), (.5, .5*(k % 2))])+[.5*(k//2), 0]; [zug(p+[0, o], .0032) for o in (-1, 0, 1)]
    D = fertig(); T = Tile(n, 110); fa = 190; sch = np.sin(T.v*fa*2*np.pi)*.5+.5; ket = np.sin(T.u*fa*2*np.pi)*.5+.5; stich = np.abs(((T.u*fa*.5+np.floor(T.v*fa)*.37) % 1)-.5)*2; wear = st(.02, .42, T.fbm(5, 7, .62, 6)); gold = st(.0020, -.0008, D+.0015*T.fbm(70, 3, .6, 3))*(1-.5*wear*st(-.1, .4, T.fbm(26, 5, .6, 8))); h = np.clip(.22+.13*ket*sch+(.30+.22*sch*st(.05, .3, stich))*gold+.05*T.fbm(250, 2), 0, 1)
    c = lerp((.038, .008, .008), (.140, .026, .022), .5*ket+.4*rng01(T.fbm(5, 5, seed=11))); c = lerp(c, lerp((.120, .070, .026), (.40, .255, .100), .6*sch+.4*(T.fbm(30, 4, seed=12)*.5+.5)), gold); c = lerp(c, (.070, .048, .034), wear*.42); platt('h_brokat', c, h, np.clip(.90-.32*gold+.2*wear, 0, 1), .45*gold*(1-wear*.7), .16, .0021)
def h_schnur():
    """Gedrehte Seidenschnur: u rundherum (0..1), v längs"""
    T = Tile(1024, 111); s = (T.u*3+T.v*8) % 1; st_ = np.sqrt(np.clip(1-((s-.5)*2.05)**2, 0, 1)); f = np.sin((T.u*3*7-T.v*30)*2*np.pi)*.5+.5; n = T.fbm(60, 4, .6, 1); wear = st(.0, .45, T.fbm(5, 6, .6, 2)); h = np.clip(.1+.7*st_+.10*f*st_+.08*n, 0, 1); c = lerp((.050, .009, .008), (.300, .060, .042), h*.7+.25*n); c = lerp(c, (.19, .105, .066), wear*.45*h); save('h_schnur', T, c, h, .82, size=.02, depth=.0020)
def h_haar():
    """Haarbüschel, Strähnen entlang v"""
    T = Tile(1024, 112); a = T.fbm((90, 5), 4, .62, 1, 'ridge'); b = T.fbm((210, 8), 3, .6, 2); h = rng01(.7*a+.4*b); save('h_haar', T, lerp((.30, .27, .24), (.72, .68, .62), h), h, .62+.12*(1-h), size=.05, depth=.0012, ao=.7)
def h_schlamm():
    T = Tile(2048, 113); u, v = T.warp(8, .03); f = T.fbm(9, 7, .6, 1, 'billow', u, v); g1, g2, gc = T.worley(15, seed=2, u=u, v=v); riss = st(.07, .0, g2-g1)*st(-.05, .3, T.fbm(4, 4, seed=3)); k = T.fbm(120, 4, .62, 4); s1, _, sc = T.worley(60, seed=5); korn = st(.35, .1, s1)*(sc > .8); h = rng01(.5*f+.16*k+.25*korn-.55*riss); c = lerp((.070, .050, .034), (.255, .195, .138), rng01(f+.6*k)); c = lerp(c, (.032, .022, .015), riss*.8); c = lerp(c, (.30, .27, .235), korn*.4); save('h_schlamm', T, c, h, .92, size=.25, depth=.004)

def platt(name, c, h, rough, metal, size, depth, ao=.7, N=None, mask=None):
    """Satz mit beliebigem Seitenverhältnis speichern. N = fertige Tangentennormalen (h, b, 2) statt Ableitung"""
    from PIL import Image; from scipy.ndimage import gaussian_filter as gf
    H, B = h.shape; os.makedirs(X.OUT, exist_ok=True); k = depth/size*B/2; gx = (np.roll(h, -1, 1)-np.roll(h, 1, 1))*k; gy = (np.roll(h, -1, 0)-np.roll(h, 1, 0))*k; nx, ny = -gx, -gy
    if N is not None: nx, ny = nx+N[..., 0], ny+N[..., 1]
    l = 1/np.sqrt(nx*nx+ny*ny+1); o = 0
    for r, w in ((3, .8), (10, .9), (28, .6)): o = o+w*np.clip((gf(h, r, mode='wrap')-h)*depth/size*B/(r*1.6), 0, 1)
    o = np.clip(1-o*.75*ao, .12, 1); f = lambda a: np.broadcast_to(np.asarray(a, F), (H, B)); b8 = lambda a: (np.clip(a, 0, 1)*255+.5).astype(np.uint8); P = lambda s: os.path.join(X.OUT, name+'_'+s+'.png'); d = np.random.RandomState(1).uniform(-.5, .5, (H, B, 1))/255
    Image.fromarray(b8(srgb(c)+d)).save(P('base'), compress_level=1); Image.fromarray(b8(np.stack([nx*l*.5+.5, ny*l*.5+.5, np.ones_like(nx)], -1))).save(P('norm'), compress_level=1); Image.fromarray(b8(np.stack([o, f(rough), f(metal)], -1))).save(P('orm'), compress_level=1); Image.fromarray(b8(h)).save(P('height'), compress_level=1)
    if mask is not None: Image.fromarray(b8(f(mask))).save(P('mask'), compress_level=1)

def h_lamelle():
    """Atlas mit 4 × 4 verschiedenen Lamellen: schwarzer Lack auf Eisen, an Kanten blank, um die Löcher Rost, unter der Schnur dunkel. Jede Zelle eine Platte, v = 0 oben"""
    n = 2048; T = Tile(n, 114); g = 4; a = T.u*g; b = T.v*g; ix, iy = np.floor(a).astype(int), np.floor(b).astype(int); x = (a-ix-.5)*2/.92; y = (b-iy-.5)*2/.92; r = np.random.RandomState(8); z = lambda lo, hi: r.uniform(lo, hi, (g, g))[iy, ix]
    kante = np.minimum(1-np.abs(x), 1-np.abs(y))*.92; f = T.fbm(22, 7, .62, 1); f2 = T.fbm(60, 5, .62, 2); big = T.fbm(8, 5, .6, 3); fein = T.scratches(2600, .025, .8, 4); tief = T.scratches(160, .05, 1.6, 5); blank = st(.060, .004, kante+.09*f+.04*f2)*z(.35, 1.); ab = st(.30, .62, .5*f+.5*big+.5+z(-.28, .08)); platz = st(.62, .70, ab)
    loch = np.zeros_like(x)
    for lx in (-.52, .52):
        for ly in (-.80, -.52, .60): loch = np.maximum(loch, st(.105, .075, np.hypot(x-lx, (y-ly)*1.6)))
    hof = np.zeros_like(x)
    for lx in (-.52, .52):
        for ly in (-.80, -.52, .60): hof = np.maximum(hof, st(.30, .06, np.hypot(x-lx, (y-ly)*1.3)))
    beule = np.zeros_like(x)
    for i in range(3): bx, by, bs = r.uniform(-.8, .8, (g, g))[iy, ix], r.uniform(-.8, .8, (g, g))[iy, ix], r.uniform(.12, .34, (g, g))[iy, ix]; beule += np.exp(-((x-bx)**2+(y-by)**2)/bs**2)*r.uniform(-.2, 1, (g, g))[iy, ix]
    rost = np.clip(hof*.7+platz*.7*st(.05, .5, f)+.55*st(.22, .5, T.fbm(12, 6, .65, 9)+z(-.25, .08)), 0, 1); h = np.clip(.62-.55*loch+.06*f+.03*f2-.10*platz-.16*tief-.03*fein-.22*beule, 0, 1); lack = lerp(lerp((.010, .010, .011), (.026, .023, .022), rng01(f+big)), (.060, .018, .012), st(.55, .95, z(0, 1))*.8); c = lerp(lack, (.105, .100, .098), platz); c = lerp(c, lerp((.040, .018, .010), (.125, .050, .021), rng01(f2+f)), rost*.70); c = lerp(c, (.52, .49, .45), np.clip(blank*.9+tief*.6+fein*.10, 0, 1)); c = lerp(c, (.008, .007, .006), loch)
    dreck = st(.05, .45, T.fbm(10, 6, .62, 13)+.35*st(.0, -1.0, y)); c = lerp(c, (.050, .037, .026), dreck*.30); m = np.clip(np.maximum(platz*.85, blank)+.3*tief-.6*rost, 0, 1)*(1-loch)*(1-dreck*.7); ro = np.clip(.26+.14*rng01(f)+.36*rost-.02*blank+.28*dreck+.16*platz+.5*loch, .12, 1); platt('h_lamelle', c, h, ro, m, .18, .0011, .5)

GEKACHELT = [h_eisen, h_bronze, h_patina, h_leder, h_wolle, h_leinen, h_steppe, h_borte, h_brokat, h_schnur, h_haar, h_schlamm, h_lamelle]
if __name__ == '__main__':
    import time
    for f in GEKACHELT:
        if len(sys.argv) < 2 or f.__name__ in sys.argv[1:]: t = time.time(); f(); print(f.__name__, '%.1f s' % (time.time()-t), flush=True)
