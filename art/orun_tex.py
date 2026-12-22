"""Oberflächen für Orun: Jade, Gold, Grünspan, Knochen, Haut, Seide, Banner, Zettel; dazu umgesetzte CC0-Scans (Rinde, Moos, Sinter, Leinen).
python art/orun_tex.py [name …]   Farben linear, Höhen 0..1"""
from held_tex import *
FUND = os.path.join(ROOT, 'cache', 'fund')
def o_jade():
    """Trübe Jade: wolkige Tiefe, dunkle Einschlüsse, Haarrisse mit Schmutz, matt gegriffen"""
    T = Tile(2048, 201); u, v = T.warp(3, .10); wol = rng01(T.fbm(3, 7, .60, 1, None, u, v)); ader = st(.62, .96, T.fbm(4, 6, .55, 2, 'ridge', u, v)); fl = st(.18, .5, T.fbm(18, 5, .6, 3)); g1, g2, gc = T.worley(6, seed=4, u=u, v=v); riss = st(.022, .0, g2-g1)*st(.0, .35, T.fbm(5, 4, .5, 5)); rost = st(.20, .55, T.fbm(4, 7, .64, 6)); sc = T.scratches(900, .05, .8, 7); korn = T.fbm(180, 3, .6, 8); narb = st(.34, .12, T.worley(48, seed=9)[0])*(T.worley(48, seed=9)[2] > .72)*st(-.1, .3, T.fbm(7, 4, seed=10))
    c = lerp((.075, .170, .118), (.285, .425, .325), wol); c = lerp(c, (.43, .52, .43), ader*.55); c = lerp(c, (.030, .068, .048), fl*.55); c = lerp(c, (.20, .145, .068), rost*.42*(.5+.5*korn)); c = lerp(c, (.035, .028, .018), riss*.85+narb*.6); c = lerp(c, (.42, .50, .43), sc*.18)
    save('o_jade', T, c, np.clip(.6+.10*wol+.04*korn-.45*riss-.05*sc-.30*narb, 0, 1), np.clip(.27+.20*rost+.35*riss+.12*(1-wol)+.10*sc+.3*narb+.05*korn, .1, 1), 0., size=.12, depth=.0009, ao=.6)
def o_gold():
    """Abgegriffene Feuervergoldung: matt, in den Vertiefungen dunkel, an Druckstellen kommt Bronze durch"""
    T = Tile(1024, 202); f = T.fbm(12, 7, .62, 1); k = T.fbm(90, 4, .6, 2); durch = st(.08, .46, T.fbm(5, 7, .66, 3)); sc = T.scratches(500, .06, 1., 4); d = st(.16, .5, T.fbm(20, 5, .62, 5)); h = np.clip(.6+.10*f+.10*k-.10*sc-.12*durch, 0, 1); c = lerp((.40, .235, .075), (.72, .47, .19), rng01(f+.4*k)); c = lerp(c, (.120, .070, .034), durch*.75); c = lerp(c, (.045, .034, .022), d*.55); save('o_gold', T, c, h, np.clip(.30+.22*durch+.25*d+.10*k-.05*sc, .12, 1), np.clip(1-.25*durch-.55*d, 0, 1), size=.12, depth=.0007, ao=.6)
def o_gruen():
    """Bronze, lange im Wasser: dunkelbraune Haut, stumpfer Grünspan in Schichten, Kalkränder"""
    T = Tile(2048, 203); u, v = T.warp(6, .05); a = T.fbm(5, 8, .64, 1, None, u, v); b = T.fbm(17, 7, .62, 2); k = T.fbm(120, 4, .62, 3); gr = st(-.10, .22, a+.30*b); dick = st(.12, .38, a+.45*b+.10*k); kalk = st(.05, .0, np.abs(a+.25*b-.06))*st(-.1, .4, T.fbm(9, 5, seed=5)); pf, _, pc = T.worley(64, seed=6, u=u, v=v); pore = st(.36, .1, pf)*(pc > .6)*gr; lauf = st(.1, .55, T.fbm((26, 3), 5, .6, 7))
    h = np.clip(.35+.20*gr+.24*dick*(1+.5*k)+.07*b-.28*pore+.12*kalk, 0, 1); c = lerp((.050, .034, .022), (.150, .092, .046), rng01(b+.5*k)); c = lerp(c, lerp((.040, .092, .070), (.130, .245, .185), rng01(k+.8*b)), gr*.80); c = lerp(c, lerp((.105, .205, .165), (.27, .40, .33), rng01(k)), dick*.60); c = lerp(c, (.46, .47, .40), kalk*.42); c = lerp(c, (.020, .030, .022), pore*.8+lauf*.30*gr)
    save('o_gruen', T, c, h, np.clip(.42+.38*gr+.12*dick+.05*k, .15, 1), np.clip(.95-1.0*gr, 0, 1), size=.24, depth=.0022, ao=.8)
def o_knochen():
    """Alter Knochen: gelbbraun, Haarrisse längs, poröse Stellen, Algen in den Ritzen, abgegriffene Kuppen"""
    T = Tile(2048, 204); u, v = T.warp(5, .04); f = T.fbm(4, 7, .6, 1, None, u, v); laengs = T.fbm((70, 8), 5, .62, 2, 'ridge', u, v); rs = st(.72, .98, T.fbm((22, 3), 6, .58, 3, 'ridge', u, v))*st(-.15, .25, T.fbm(5, 4, seed=4)); p1, _, pc = T.worley(120, 90, seed=5, u=u, v=v); por = st(.42, .10, p1)*(pc > .35)*st(.02, .32, T.fbm(6, 6, .6, 6)); alg = st(.10, .46, T.fbm(5, 7, .66, 7)); k = T.fbm(150, 3, .6, 8); fl = st(.2, .5, T.fbm(11, 6, .62, 9))
    h = np.clip(.62+.10*f+.06*laengs-.42*rs-.36*por+.04*k, 0, 1); c = lerp((.22, .160, .095), (.50, .420, .295), rng01(f+.4*laengs)); c = lerp(c, (.135, .088, .046), fl*.50); c = lerp(c, (.078, .082, .036), alg*.55*(1-.4*h)); c = lerp(c, (.040, .028, .017), np.clip(rs*.9+por*.75, 0, 1)); save('o_knochen', T, c, h, np.clip(.50+.22*alg+.2*rs-.10*rng01(f)+.05*k, .2, 1), 0., size=.22, depth=.0020, ao=.9)
def o_haut():
    """Steingraue, verdorrte Haut: feines Runzelnetz, Altersflecken, Schorf, kalkiger Belag"""
    T = Tile(2048, 205); u, v = T.warp(8, .035); r1 = T.fbm((24, 40), 6, .60, 1, 'ridge', u, v); g1, g2, _ = T.worley(58, 84, seed=2, u=u, v=v); netz_ = st(.0, .30, g2-g1); g3, g4, _ = T.worley(150, 180, seed=3, u=u, v=v); fein = st(0, .32, g4-g3); fleck = st(.10, .42, T.fbm(8, 7, .66, 4)); blass = rng01(T.fbm(3, 6, .6, 5)); kalk = st(.22, .50, T.fbm(10, 7, .64, 6)); k = T.fbm(200, 3, .6, 7); falt = st(.66, .97, r1)
    h = np.clip(.42+.09*netz_+.07*fein-.30*falt+.10*blass+.05*k+.10*kalk, 0, 1); c = lerp((.105, .100, .082), (.265, .250, .208), .45*blass+.4*h+.15*k); c = lerp(c, (.085, .052, .040), fleck*.60); c = lerp(c, (.34, .345, .30), kalk*.30); c = lerp(c, (.036, .030, .022), falt*.70+.07*(1-netz_)); save('o_haut', T, c, h, np.clip(.52+.20*kalk-.08*netz_+.10*fleck+.05*k, .2, 1), 0., size=.13, depth=.0013, ao=.8)
def o_seide():
    """Schwere dunkle Seide, tintengrün: Damast aus Wellenschuppen und Quellringen, fadenscheinig, Wasserränder. uv, 32 cm"""
    n = 2048; T = Tile(n, 206); u, v = T.u+.004*T.fbm(6, 4, .5, 1), T.v+.004*T.fbm(6, 4, .5, 2); m = 8; best = np.zeros((n, n), F)
    for j in range(-1, 2*m*2+2):                                                   # Wellenschuppen: versetzte Reihen, die untere deckt die obere
        y0 = j/(2*m*2); x = (u*m+.5*(j & 1)) % 1-.5; r = np.hypot(x/m, (v-y0)*1.0)*m; d = r <= .5; ring = np.abs(((r*8) % 1)-.5) < .23; best = np.where(d & (v <= y0+.001), ring*1., best)
    gr, _, gc = T.worley(3, seed=5); br = st(.30, .28, gr); rr = np.abs(((gr*30) % 1)-.5) < .24; pat = np.where(br > .5, rr*1., best); pat = np.clip(T.blur(pat.astype(F), 1.3), 0, 1)
    fa = 210; ket = np.sin(T.u*fa*2*np.pi)*.5+.5; sch = np.sin(T.v*fa*1.2*2*np.pi)*.5+.5; duenn = st(.10, .50, T.fbm(4, 7, .64, 6)); lauf = T.fbm((90, 3), 4, .6, 7); wr = T.fbm(3, 7, .60, 8); rand_ = st(.035, .0, np.abs(wr-.10))*.8+st(.02, .0, np.abs(wr+.16))*.5; zieh = T.scratches(500, .07, .8, 9)
    h = np.clip(.26+.16*ket*(1-pat)+.16*sch*pat+.12*pat+.05*lauf+.10*zieh, 0, 1); c = lerp((.0070, .0125, .0110), (.020, .034, .029), .35*ket+.25*rng01(wr)+.2*rng01(lauf)); c = lerp(c, (.046, .062, .048), pat*(1-.60*duenn)*(.6+.4*sch)); c = lerp(c, (.072, .066, .047), duenn*.40+rand_*.42); c = lerp(c, (.115, .105, .078), zieh*.30); save('o_seide', T, c, h, np.clip(.66-.20*pat*(1-duenn)+.18*duenn+.08*rand_, .2, 1), 0., size=.32, depth=.0008, ao=.6)
def _zeichen(zug, x, y, b, h, g, r):
    """Erfundenes Schriftzeichen in einen Kasten: Balken, Haken, Tropfen, Kringel"""
    art = g.randint(0, 5); X_ = lambda a: x+a*b/2; Y_ = lambda a: y+a*h/2; w = lambda *q: np.array(q)*r
    if art == 0: zug([(X_(-.8), Y_(-.65)), (X_(.1), Y_(-.72)), (X_(.85), Y_(-.55))], w(.7, 1., .5)); zug([(X_(0), Y_(-.95)), (X_(-.05), Y_(0)), (X_(.02), Y_(.9))], w(.8, 1., .3)); zug([(X_(-.05), Y_(.0)), (X_(-.5), Y_(.5)), (X_(-.9), Y_(.7))], w(.7, .8, .2)); zug([(X_(.0), Y_(.05)), (X_(.5), Y_(.45)), (X_(.92), Y_(.75))], w(.7, 1., .5))
    elif art == 1: q = np.array(spirale((0, 0), .75, .12, g.uniform(0, 360), 1.5, 18)); zug(np.c_[X_(q[:, 0]), Y_(q[:, 1]*.75-.15)], np.linspace(1., .5, 18)*r); zug([(X_(-.7), Y_(.8)), (X_(.0), Y_(.7)), (X_(.8), Y_(.85))], w(.5, .9, .4))
    elif art == 2: [zug([(X_(-.75+.1*i), Y_(-.7+.5*i)), (X_(.1), Y_(-.78+.5*i)), (X_(.75-.1*i), Y_(-.62+.5*i))], w(.6, .9, .4)) for i in range(3)]; zug([(X_(.3), Y_(-.9)), (X_(.35), Y_(.3)), (X_(.0), Y_(.9)), (X_(-.4), Y_(.75))], w(.8, .9, .7, .15))
    elif art == 3: zug([(X_(-.7), Y_(-.8)), (X_(-.65), Y_(.1)), (X_(-.75), Y_(.85))], w(.7, .9, .4)); zug([(X_(-.65), Y_(-.75)), (X_(.65), Y_(-.8)), (X_(.7), Y_(.7)), (X_(.4), Y_(.85))], w(.6, .8, .9, .2)); zug([(X_(-.2), Y_(-.2)), (X_(.05), Y_(.15))], w(.9, .4)); zug([(X_(-.3), Y_(.45)), (X_(.3), Y_(.4))], w(.7, .5))
    else: zug([(X_(.0), Y_(-.9)), (X_(-.7), Y_(.0)), (X_(-.2), Y_(.35)), (X_(.6), Y_(.2))], w(.6, 1., .8, .3)); zug([(X_(.45), Y_(-.6)), (X_(.5), Y_(-.3))], w(1., .3)); zug([(X_(-.6), Y_(.8)), (X_(.1), Y_(.65)), (X_(.75), Y_(.9))], w(.4, .9, .6))
    if g.rand() < .5: p = (X_(g.uniform(-.8, .8)), Y_(g.uniform(-.9, .9))); zug([p, (p[0]+b*.05, p[1]+h*.06)], w(1., .4))
def o_banner():
    """Vier Bahnen nebeneinander, je ein Viertel breit, v = 0 oben: verblichenes Safran, Tusche, Zinnobersiegel, Wasserflecken"""
    n = 2048; zug, fertig = muster(n, 1.); g = np.random.RandomState(12)
    for k in range(4):
        x = (k+.5)/4
        if k in (0, 2):
            y = .10
            while y < .90: s = g.uniform(.052, .078); _zeichen(zug, x+g.normal(0, .003), y, .118, s, g, .0082); y += s*1.28
        else:
            for j, y in enumerate((.17, .50, .80)): [zug(np.c_[x+np.cos(np.linspace(0, 6.2832, 24)+j)*r, y+np.sin(np.linspace(0, 6.2832, 24)+j)*r], w) for r, w in ((.085, .0055), (.064, .0030), (.040, .0038), (.018, .0070))]; [_zeichen(zug, x+o, y+.135, .042, .045, g, .0040) for o in (-.05, 0, .05)]
    tusche = fertig(); zug, fertig = muster(n, 1.)
    for k in range(4):
        x0 = k/4
        for s in (.012, .238): zug([(x0+s, .012), (x0+s, .5), (x0+s, .988)], .0022)
        for y in (.012, .988): zug([(x0+.012, y), (x0+.238, y)], .0030)
        for y in (.955, .045): q = np.linspace(.02, .23, 60); zug(np.c_[x0+q, y+.010*np.sin(q*170)], .0022)
    gold = fertig(); T = Tile(n, 207); siegel = np.zeros((n, n), F)
    for k, y in ((0, .945), (2, .93), (1, .34), (3, .66)): x = (k+.72)/4; sx, sy = np.abs(T.u-x)/.019, np.abs(T.v-y)/.019; siegel = np.maximum(siegel, (np.maximum(sx, sy) < 1)*(np.maximum(np.abs(sx-.45), np.abs(((sy*3) % 1)-.5)) > .16))
    fa = 400; ket = np.sin(T.u*fa*2*np.pi)*.5+.5; sch = np.sin(T.v*fa*1.3*2*np.pi)*.5+.5; aus = st(.0, .5, T.fbm(5, 7, .64, 6)); troc = T.fbm((160, 30), 4, .6, 5); wr = T.fbm((4, 3), 7, .60, 8); rand_ = st(.030, .0, np.abs(wr-.08))+.6*st(.02, .0, np.abs(wr+.18)); tief = st(-.02, .30, wr+.15*T.fbm(20, 5, seed=3)); ti = st(.0010, -.0010, tusche+.0022*T.fbm(60, 4, .6, 4))*np.clip(.92-.75*aus*st(-.2, .3, troc)-.25*st(.0, .5, troc), 0, 1); go = st(.0008, -.0008, gold)*(1-.6*aus); si = siegel*np.clip(.9-.7*st(-.1, .3, troc+aus*.4), 0, 1); dreck = st(.10, .5, T.fbm(7, 7, .66, 11))
    c = lerp((.155, .098, .036), (.345, .238, .110), .30*ket+.45*rng01(wr)+.2*rng01(T.fbm(40, 4, seed=9))); c = lerp(c, (.33, .285, .195), aus*.40); c = lerp(c, (.080, .058, .033), tief*.50+rand_*.35); c = lerp(c, (.42, .265, .095), go*.65); c = lerp(c, (.300, .036, .020), si*.85); c = lerp(c, (.011, .011, .011), ti*.93); c = lerp(c, (.055, .052, .034), dreck*.45); h = np.clip(.30+.12*ket*sch+.14*troc+.16*go-.05*ti, 0, 1); platt('o_banner', c, h, np.clip(.78-.15*go+.10*dreck-.12*ti, 0, 1), .25*go, .6, .0010, .5)
def o_papier():
    """Bannzettel, 4 × 2: gegilbtes Papier, Zinnoberzeichen, verlaufen und eingerissen"""
    n = 1024; zug, fertig = muster(n, 1.); g = np.random.RandomState(31)
    for k in range(8):
        x, y0 = ((k % 4)+.5)/4, (k//4)*.5; zug([(x-.085, y0+.035), (x+.085, y0+.035)], .0045); y = y0+.085
        for s in (.075, .095, .06, .085): _zeichen(zug, x, y+s/2, .145, s, g, .0085); y += s*1.12
        zug([(x, y0+.05), (x+g.uniform(-.02, .02), y0+.25), (x, y0+.46)], .0022)
    D = fertig(); T = Tile(n, 208); f = T.fbm(6, 7, .62, 1); faser = T.fbm((40, 60), 5, .62, 2); knick = st(.70, .97, T.fbm(5, 5, .58, 3, 'ridge')); wr = T.fbm(4, 6, .6, 4); r = st(.03, .0, np.abs(wr-.08)); ti = st(.0025, -.0012, D+.004*T.fbm(40, 4, .6, 5))*np.clip(.9-.55*st(.0, .5, T.fbm(14, 5, seed=6)), 0, 1); c = lerp((.250, .185, .085), (.500, .410, .245), rng01(f+.4*faser)); c = lerp(c, (.145, .095, .045), r*.55+knick*.45+.4*st(.1, .4, wr)); c = lerp(c, (.330, .030, .016), ti*.9); save('o_papier', T, c, np.clip(.5+.15*faser-.3*knick+.05*f, 0, 1), .86, 0., size=.2, depth=.0010)
def scan(name, ordner, tint=(1, 1, 1), rauh=(0., 1.), saett=1., tiefe=1., n=2048):
    """Fertigen CC0-Scan in das Format der Maschine bringen"""
    from PIL import Image; d = os.path.join(FUND, ordner); P = lambda s: os.path.join(X.OUT, name+'_'+s+'.png'); f = os.listdir(d); such = lambda *k: os.path.join(d, next(a for a in f if any(q in a for q in k))); lade = lambda p, m: np.asarray(Image.open(p).convert(m).resize((n, n)), F)/255
    c = lade(such('base', '_Color'), 'RGB'); c = np.where(c <= .04045, c/12.92, ((c+.055)/1.055)**2.4); l = (c@np.array([.25, .65, .1], F))[..., None]; c = np.clip((l+(c-l)*saett)*np.array(tint, F), 0, 1); N = lade(such('norm.jpg', 'NormalDX'), 'RGB')
    if any('arm' in a for a in f): a = lade(such('arm'), 'RGB'); ao, ro = a[..., 0], a[..., 1]
    else: ao, ro = lade(such('AmbientOcc'), 'L'), lade(such('Rough'), 'L')
    im = Image.open(such('height', 'Displace')); hh = np.asarray(im.convert('F') if im.mode != 'I;16' else im, F); hh = np.asarray(Image.fromarray(hh).resize((n, n)), F); hh = (hh-np.percentile(hh, .5))/(np.percentile(hh, 99.5)-np.percentile(hh, .5)); s8 = lambda q: (np.clip(q, 0, 1)*255+.5).astype(np.uint8)
    Image.fromarray(s8(srgb(c))).save(P('base'), compress_level=1); Image.fromarray(s8(N)).save(P('norm'), compress_level=1); Image.fromarray(s8(np.stack([ao, rauh[0]+(rauh[1]-rauh[0])*ro, 0*ro], -1))).save(P('orm'), compress_level=1); Image.fromarray(s8(hh)).save(P('height'), compress_level=1)
def o_wurzel(): scan('o_wurzel', 'bark_willow_02', (.62, .56, .48), (.05, .95), .75)
def o_moos(): scan('o_moos', 'Moss002', (.62, .68, .50), (.1, 1.), .85)
def o_sinter(): scan('o_sinter', 'coral_fort_wall_01', (.92, .90, .80), (0., .85), .6, n=1024)
def o_leinen(): scan('o_leinen', 'rough_linen', (.40, .37, .30), (.1, .95), .7, n=1024)
def o_kohle():
    """Verkohlter, verschlammter Stoff: rußschwarz, faserig, stellenweise graue Asche und Blasen"""
    T = Tile(1024, 220); u, v = T.warp(5, .03); f1 = T.fbm((26, 150), 4, .6, 1, None, u, v); f2 = T.fbm((150, 26), 4, .6, 2, None, u, v); w = T.fbm(5, 7, .62, 3); asche = st(.12, .48, T.fbm(8, 7, .66, 4)+.25*w); bl = st(.30, .06, T.worley(26, seed=5, u=u, v=v)[0])*st(.0, .3, T.fbm(6, 4, seed=6)); k = T.fbm(180, 3, .6, 7)
    h = np.clip(.5+.14*np.maximum(f1, f2)+.16*w+.14*bl+.05*k, 0, 1); c = lerp((.016, .014, .012), (.060, .050, .038), rng01(w+.5*f1)); c = lerp(c, (.150, .138, .118), asche*.40*(.4+.6*rng01(k+f2))); save('o_kohle', T, c, h, np.clip(.80+.14*asche-.12*bl+.05*k, .4, 1), 0., size=.2, depth=.0016, ao=.7)
def o_schuppe():
    """Drachenhaut: fast schwarze Jade, wolkig, Ocker und Kalk in Flecken, matt gescheuert"""
    T = Tile(1024, 221); u, v = T.warp(4, .06); w = T.fbm(4, 7, .62, 1, None, u, v); f = st(.05, .45, T.fbm(7, 7, .66, 2)); d = st(.0, .4, T.fbm(11, 6, .62, 3)); k = T.fbm(150, 3, .6, 4); r = st(.80, .98, T.fbm((60, 14), 5, .6, 5, 'ridge', u, v)); sc = T.scratches(500, .05, .8, 6)
    c = lerp((.014, .030, .024), (.050, .092, .062), rng01(w+.3*k)); c = lerp(c, (.105, .085, .042), f*.55); c = lerp(c, (.008, .012, .010), d*.6); c = lerp(c, (.17, .17, .135), sc*.30); save('o_schuppe', T, c, np.clip(.6+.12*w+.06*k-.25*r-.06*sc, 0, 1), np.clip(.40+.22*f+.18*d-.05*w+.06*k, .2, 1), 0., size=.1, depth=.0009, ao=.7)
ALLE = [o_kohle, o_schuppe, o_jade, o_gold, o_gruen, o_knochen, o_haut, o_seide, o_banner, o_papier, o_wurzel, o_moos, o_sinter, o_leinen]
if __name__ == '__main__':
    import time; from PIL import Image
    for f in ALLE:
        if len(sys.argv) < 2 or f.__name__ in sys.argv[1:]: t = time.time(); f(); print(f.__name__, '%.1f s' % (time.time()-t), flush=True)
    c = Image.new('RGB', (2000, 1500))
    for i, f in enumerate(ALLE):
        p = os.path.join(X.OUT, f.__name__+'_base.png')
        if os.path.exists(p): c.paste(Image.open(p).convert('RGB').resize((500, 500)), (i % 4*500, i//4*500))
    c.save(os.path.join(ROOT, 'cache', 'bilder', 'tex.png'))
