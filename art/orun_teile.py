"""Orun: feste Teile. Kopf, Leib, Rüstung, Wurzeln, Gürtel, Ketten, Zettel, Glocken. z = 0 mit Maske, z = 1 zerschlagen"""
from orun_grund import *

# ---------------------------------------------------------------- Kopf
@baue
def maske_(z): return gussteil(KO.maske(z), KO.KASTEN_KOPF['maske'], .00075, 115000, {0: 'o_jade', 1: 'o_gold', 4: 'o_dunkel', 7: 'o_naht2' if z else 'o_naht', 's': .55}, KOPF)
@baue
def schaedel_(z): return gussteil(KO.schaedel(), KO.KASTEN_KOPF['schaedel'], .00100, 95000, {0: 'o_knochen', 1: 'o_zahn', 2: 'o_bronze', 4: 'o_knochen'}, KOPF)
@baue
def geweih_(z): return gussteil(KO.geweih(z), KO.KASTEN_KOPF['geweih'], .0021, 80000, {0: 'o_geweih', 1: 'o_gold', 2: 'o_bronze'}, KOPF)
@baue
def krone_(z): return gussteil(KO.krone(z), KO.KASTEN_KOPF['krone'], .0013, 85000, {2: 'o_bronze', 1: 'o_gold', 5: 'o_jade', 3: 'o_sinter', 4: 'o_dunkel'}, KOPF)
@baue
def gesicht_(z):
    w = lambda P: R.weights(P, ['head', 'neck', 'chest'], .06); S = KO.gesicht(z); S = LE.Riss(S, Satz(None, MG).P(2.6, .95, 7.), .034, seed=5, f=62., breit=.075, tief=.0016, m=6) if z else S; out = gussteil(S, KO.KASTEN_KOPF['gesicht'], .0012 if z else .0020, 95000 if z else 24000, {0: 'o_haut', 1: 'o_zahn', 4: 'o_dunkel', 6: 'o_riss'}, w)
    if z: E = Form(False); G = Satz(E, MG); G.E(2.6, .95, 5.7, .62, .52, .5); G.E(2.45, 1.15, 5.5, .8, .35, .4, .3); G.E(2.8, .7, 5.5, .5, .5, .4, .3); E.rauh(.0016, 130, 3); out += gussteil(E, ((-.02, 1.64, -.16), (.09, 1.76, -.08)), .0006, 6000, {0: 'o_glut'}, KOPF)
    return out

# ---------------------------------------------------------------- Leib
HAND = lambda n: lambda P: R.weights(P, ['arm_'+n, 'fore_'+n, 'hand_'+n, 'fingers_'+n], .026)
@baue
def arme(z):
    m = {0: 'o_haut', 1: 'o_nagel'}; l = [spiegel(p) for p in gussteil(LE.hand_l(), LE.KASTEN_L['hand_l'], .0010, 68000, m, HAND('r'))]
    return l+(gussteil(LE.klaue(), LE.KASTEN_L['klaue'], .0011, 150000, {0: 'o_schuppe', 1: 'o_kralle', 2: 'o_haut', 4: 'o_riss'}, lambda P: R.weights(P, ['clav_r', 'arm_r', 'fore_r', 'hand_r', 'fingers_r'], .030)) if z else gussteil(LE.hand_r(), LE.KASTEN_L['hand_r'], .0010, 62000, m, HAND('r')))
@baue
def fuesse(z): return beide(gussteil(LE.fuss() if z else Umbau(LE.fuss(), lambda p: .0035*np.abs(nz(p, (12, 34, 12), 3, .5, 6))*(p[:, 1] > .44), .012, lambda p, m: np.where((m == 0) & (p[:, 1] > .44+.02*nz(p, 20, 2)), 2, m)), LE.KASTEN_L['fuss'], .0015, 26000, {0: 'o_haut', 1: 'o_nagel', 2: 'o_leinen2'}, lambda P: R.weights(P, ['leg_r', 'shin_r', 'foot_r', 'toe_r'], .05)))
@baue
def rumpf(z):
    w = glatt_w(['hips', 'spine', 'chest', 'neck', 'clav', 'arm'], .07)
    if z: return gussteil(LE.rumpf_z(), LE.KASTEN_L['rumpf_z'], .0014, 170000, {0: 'o_haut', 1: 'o_rippe', 2: 'o_fleisch', 3: 'o_glut', 4: 'o_riss'}, w)
    # Untergewand am Oberkörper: über der Brust gekreuzt, in Zugfalten
    S = Form(); S.rumpf(PROF, .010); S.kurve([R.A-R.d*.05, R.A+R.d*.03], [.046, .036], .05, glatt=False); S.ell((0, 1.36, .115), (.105, .11, .062), .05, sp=False); S.kurve([(0, 1.44, .045), (0, 1.52, .030)], [.075, .056], .03, sp=False); S.ebene((0, .93, 0), (0, -1, 0), .01); S.ebene(R.A+R.d*.09, R.d, .004)
    for i, o in enumerate((.0, .010, .021)): [S.kurve([V(s*(.062+o), 1.535-o*.4, .02), V(s*(.054+o), 1.50, -.030), V(s*(.020+o), 1.43, -.070), V(-s*(.045-o), 1.33, -.105)], [.0055, .0065, .0065, .006], .004, sp=False, form=1.7) for s in (1, -1)]
    out = gussteil(Umbau(S, lambda p: .006*np.abs(nz(p, (13, 26, 13), 3, .5, 4))-.002+.0012*nz(p, 60, 3, s=5), .02), ((-.27, .92, -.17), (.27, 1.58, .22)), .0025, 24000, {0: 'o_leinen2'}, w)
    for p in out:                                                                     # linke Schulter: unter der Schale der Traufen weg, sonst drückt sie in der Bewegung durch
        weg = (p.pos[:, 0] < -.122) & (p.pos[:, 1] > 1.37); p.tris = p.tris[~weg[p.tris].any(1)]
    return out

# ---------------------------------------------------------------- Rüstung
@baue
def brust_(z): return gussteil(brust(z), KASTEN_R['brust'], .0010, 105000, {2: 'o_bronze', 1: 'o_gold', 5: 'o_jade', 6: 'o_gruenspan', 4: 'o_dunkel'}, lambda P: fest(P, chest=1.))
@baue
def traufen_(z):
    w = lambda P: fest(P, clav_r=.68, arm_r=.32); out = gussteil(traufen(), KASTEN_R['traufen'], .0012, 98000, {2: 'o_bronze', 1: 'o_gold', 5: 'o_jade', 6: 'o_gruenspan', 0: 'o_leder'}, w)
    for j in range(3):                                                               # Glöckchen an den Ecken
        for a in (-1, 1): p = dach(j, a, 1.)-V(0, .012, 0); out += setzen(vorlage('glocke'), rot('y', 40*j), p-V(0, .012, 0), .72, w)+[seil(np.array([p, p-V(0, .013, 0)]), .0010, w)]
    ax = R.d; f = V(0, 0, -1)                                                         # Lamellen am Oberarm
    for i in range(5):
        h = .105+.032*i; rr = .080-.0038*i; n = 9; th = np.radians(np.linspace(-118, 118, n+1)+(12.5 if i % 2 else 0)-6); th = th[:n+(0 if i % 2 else 1)]; D = np.cos(th)[:, None]*o_+np.sin(th)[:, None]*f; Xt = -np.sin(th)[:, None]*o_+np.cos(th)[:, None]*f; C = R.A+ax*h+D*(rr+.0016*(np.arange(len(th)) % 2))[:, None]; Y = np.broadcast_to(-ax, C.shape)*np.cos(.13)+D*-np.sin(.13); Xx = np.where((np.cross(Xt, Y)*D).sum(1)[:, None] > 0, Xt, -Xt); out += lamellen(C, Xx, Y, .037, .050, rr, 20+i, w=lambda P: fest(P, arm_r=1.), oben=i == 0, mat='o_lamelle' if i in (1, 3) else 'o_bronze')
    return zusammen([spiegel(p) for p in out])
@baue
def spange_(z):
    b = [spiegel(p) for p in gussteil(spange(), KASTEN_R['spange'], .0008, 40000, {2: 'o_bronze', 1: 'o_gold', 5: 'o_jade', 6: 'o_gruenspan', 4: 'o_dunkel', 0: 'o_bronze'}, lambda P: fest(P, fore_r=1.))]
    if not z:                                                                         # rechts nur noch lose Reifen
        S = Form(False); [S.ring(R.E+(R.W-R.E)*h+V(0, 0, .002*i), R.d+V(.1*i, .06, .12*(i-1)), r, .0036+.0008*(i == 1), tag=i % 2+1) for i, (h, r) in enumerate(((.90, .0275), (.935, .0270), (.965, .0265)))]; S.rauh(.0006, 60, 3); b += gussteil(S, ((.38, .92, -.03), (.56, 1.08, .11)), .0008, 14000, {2: 'o_gruenspan', 1: 'o_bronze'}, lambda P: fest(P, fore_r=1.))
    S = Form(False); S.ring(R.F+V(0, .035, .0), (.1, 1, .05), .036, .0060, tag=2); S.ring(R.F+V(0, .050, .0), (-.06, 1, .1), .0355, .0040, tag=1); [S.ell(R.F+V(np.cos(a)*.042, .035, np.sin(a)*.042), (.0052,)*3, .001, tag=5) for a in np.linspace(0, 6.28, 9)[:-1]]; return b+beide(gussteil(S, ((.03, .09, -.05), (.17, .16, .09)), .001, 12000, {2: 'o_bronze', 1: 'o_gold', 5: 'o_jade'}, lambda P: fest(P, shin_r=1.)))

# ---------------------------------------------------------------- Wurzeln, Moos, Flechten
WW = lambda P: R.weights(P, ['chest', 'spine', 'neck', 'clav_r', 'arm_r', 'fore_r'], .085)
@baue
def wurzeln_(z):
    S = wurzeln(z); m = {0: 'o_wurzel', 3: 'o_sinter', 8: 'o_stein', 9: 'o_moos', 7: 'o_bruchholz', 4: 'o_riss'}; S = LE.Riss(S, [SB+V(0, .05, 0), V(.06, 1.36, -.12)], .15, seed=4, haut=(0, 7, 9), tief=.004, f=14.) if z else S; return gussteil(S, KASTEN_R['wurzeln'], .0014, 165000, m, WW)
def bewuchs(P, N, T, n, L, W, seed, w, mat, keep=None):
    """Kurze Halme und Blättchen auf bemoosten Flächen"""
    g = np.random.RandomState(seed); p, q = zonen(P, N, T, n, seed, keep); d = q+g.normal(0, .55, p.shape)+V(0, .35, 0); d /= np.linalg.norm(d, axis=1)[:, None]; t = np.linspace(0, 1, 4); l = L*g.uniform(.35, 1.2, n)*(1+1.2*(nz(p, 30, 2, s=seed) > .25)); s = g.normal(0, .35, p.shape); weg = p[:, None]-q[:, None]*.0008+(d[:, None]*t[None, :, None]+s[:, None]*t[None, :, None]**2)*l[:, None, None]; return schnuere(weg, np.array([W, W*1.15, W*.8, W*.1]), w(p.astype(F)), up=q, seiten=2, mat=mat, seed=seed)
@baue
def moos(z):
    out = [bewuchs(p.pos, p.nrm, p.tris, 3500 if z else 9000, .0062, .00065, 3, WW, 'o_moosblatt') for p in hole('wurzeln_', z) if p.mat == 'o_moos']; G = [p for p in hole('geweih_', z) if p.mat == 'o_geweih'][0]; out.append(bewuchs(G.pos, G.nrm, G.tris, 4500, .0055, .00065, 5, KOPF, 'o_moosblatt', lambda q: (q[:, 0] > .02)*(st(.0, .3, nz(q, 13, 3, s=6))+.03)*st(.55, .30, np.abs(q[:, 0]))+1e-9))
    # Bartflechten: hängende Büschel an der rechten Stange, einzelne links
    g = np.random.RandomState(9); m = G.nrm[G.tris[:, 0]][:, 1] < -.3; n = 800; p, q = zonen(G.pos, G.nrm, G.tris[m], n, 8, lambda q: st(.05, .30, nz(q, 17, 3, s=8))*np.where(q[:, 0] > 0, 1., .22)+1e-6); L = .02+.13*np.clip(nz(p, 9, 2, s=3)+.35, 0, 1)*g.rand(n)**.7; t = np.linspace(0, 1, 9); w_ = np.stack([nz(np.repeat(p, 9, 0)*24+a*9.+np.tile(t, n)[:, None]*2.2, 1, 3, s=4+a).reshape(n, 9)*.012*t**.8 for a in (0, 1, 2)], -1)*V(1, .3, 1); weg = p[:, None]+V(0, -1, 0)*(L[:, None]*t)[..., None]+w_; out.append(schnuere(weg, np.linspace(.0007, .0003, 9), KOPF(p), seiten=3, mat='o_flechte', seed=6)); return out

# ---------------------------------------------------------------- Gürtel und Lamellen
@baue
def gurt(z):
    out = []; w = glatt_w(['hips', 'spine'], .06); th = np.linspace(0, 2*np.pi, 181)[:-1]; nn = lambda P: (lambda N: N/np.linalg.norm(N, axis=1)[:, None])(P*V(1, 0, 1)-V(0, 0, .01)); P = gurt_f(th, np.full(180, 1.022)+.006*np.sin(th*2+1), .034); N = nn(P); out.append(band(P, N, .070, .0065, w, 'o_leder', zu=True)); [out.append(band(P+V(0, d, 0)+N*.006, N, .010, .0025, w, 'o_bronze', zu=True)) for d in (-.026, .026)]
    
    if z:                                                                             # nackter Leib: Wickel, der sich vom Gürtel an die Taille legt
        q = np.concatenate([p.pos for p in hole('rumpf', z)]); aw = np.arctan2(q[:, 0], -(q[:, 2]-.015)) % (2*np.pi)
        for y, f_, o, b in ((1.050, .55, .004, .042), (1.070, .22, .005, .036), (1.086, .0, .0035, .026)):
            m = np.abs(q[:, 1]-y) < .008; r = np.array([np.hypot(q[m, 0], q[m, 2]-.015)[np.abs((aw[m]-t+np.pi) % (2*np.pi)-np.pi) < .06].max(initial=.05) for t in th]); r = gaussian_filter1d(r, 3, mode='wrap'); G2 = gurt_f(th, np.full(180, 1.022), .030); r = r*(1-f_)+f_*np.hypot(G2[:, 0], G2[:, 2]-.015)+o; Pq = np.stack([np.sin(th)*r, y+.006*np.sin(th*2+y*90)+.003*np.sin(th*5), -np.cos(th)*r+.015], 1); Nq = nn(Pq)+V(0, .55*(f_ > 0), 0); out.append(band(Pq, Nq, b, .0045, w, 'o_seide', zu=True))
    else: P2 = gurt_f(th, np.full(180, 1.066)+.004*np.sin(th*3), .021+.004*np.sin(th*5+1)); out.append(band(P2, nn(P2), .040, .004, w, 'o_seide', zu=True))
    K = Form(False)
    for i, a in enumerate(np.radians(np.arange(26, 335, 21.5))): p = gurt_f(np.array([a]), 1.022+.006*np.sin(a*2+1), .034)[0]; n = p*V(1, 0, 1); n /= np.linalg.norm(n); M = np.stack([np.cross(V(0, 1, 0), n), V(0, 1, 0), n], 1); K.quader(p+n*.0065, (.0150, .0175, .0030), .003, .0005, M, tag=2); K.quader(p+n*.0095, (.0095, .0120, .0022), .002, .0005, M, tag=5 if i % 2 else 1)
    out += gussteil(K, ((-.24, .97, -.2), (.24, 1.07, .2)), .0009, 20000, {2: 'o_bronze', 1: 'o_gold', 5: 'o_jade'}, w); c = gurt_f(np.array([0.]), 1.022, .034)[0]-V(0, 0, .012); out += setzen(vorlage('schnalle'), rot('y', 180)@rot('z', 3), c, 1.15, lambda P: fest(P, hips=.75, spine=.25))
    # Seil mit Knoten und Quasten
    t = np.linspace(.35, 2*np.pi+.25, 260); out.append(seil(gurt_f(t, .985+.012*np.cos(t-1.0), .047), .0062, w)); k = gurt_f(np.array([.30]), .984, .058)[0]; out.append(seil(spline(np.array([k+V(*q)*.012 for q in ((-1.3, .2, .3), (.2, 1.1, -.5), (1.2, .1, .1), (.1, -1., -.7), (-.8, .4, -.9), (.6, .9, -.2), (.9, -.7, .4), (-.6, -.9, .1), (-1.2, .5, -.3))]), 80), .0062, w))
    for d, L in ((-.03, .26), (.05, .34)): q = robe(np.full(12, .30)+d*np.linspace(0, 1, 12), np.linspace(k[1]-.01, k[1]-L, 12), .030); q[0] = k; out.append(seil(spline(q, 70), .0056, rock_w)); out += quaste(q[-1], .075, 130, .011, rock_w, int(L*100))
    return zusammen(out)
@baue
def lamellen_(z):
    out = []; w = glatt_w(['hips', 'spine', 'chest'], .06); g = np.random.RandomState(4)
    for i in range(4):
        y = 1.158-.031*i; off = (.0135, .0205, .0235, .0250)[i]; f, L = ring_auf(gurt_f, y, off); n = int(L/.0275); s = (np.arange(n)+.5*(i % 2))*L/n; k = (np.sin(f(s)) < .02) | (g.rand(n) > (.55 if z else .30)); out += reihe(gurt_f, y, off, s[k], .0325, .046, 40+i, w, oben=i == 0, mat=('o_bronze', 'o_lamelle')[i % 2])
    # Schoß: links zwei volle Tafeln, rechts Reste
    for i in range(11):
        y = .965-.0365*i; f, L = ring_auf(robe, y, .008); q = np.linspace(0, L*.99999, 2000); t = np.degrees(f(q)); wl = lambda a: np.interp(a, t, q)
        for j, (a0, a1, a) in enumerate(((27, 82, .45), (96, 160, .6), (200, 262, 0), (272, 334, 0))):
            if i > (6, 5, 9, 10)[j]-(3 if z else 0): continue
            s0, s1 = wl(a0), wl(a1); n = int(round((s1-s0)/.0300)); s = s0+(np.arange(n)+.5)*(s1-s0)/n; s = s if i % 2 == 0 else np.r_[s-(s1-s0)/n/2, s1]; k = g.rand(len(s)) > a+.05*i*(a > 0)+(.25 if z else 0)
            if k.sum(): out += reihe(robe, y, .008, s[k], .0355, .054, 60+i*5+j, rock_w, neig=.115, oben=i == 0, mat='o_lamelle' if i % 3 == 1 else 'o_bronze')
    for a0, a1, yu in () if z else ((198, 264, .600), (270, 336, .562)):
        a = np.radians(np.r_[np.full(30, a0), np.linspace(a0, a1, 50), np.full(30, a1)]); y = np.r_[np.linspace(.985, yu, 30), np.full(50, yu), np.linspace(yu, .985, 30)]; P = robe(a, y, .014); N = P*V(1, 0, 1); N = N/np.linalg.norm(N, axis=1)[:, None]; P = np.stack([np.convolve(np.pad(P[:, q], 3, 'edge'), np.ones(7)/7, 'valid') for q in range(3)], 1); out.append(band(P, N, .018, .0042, rock_w, 'o_leder')); kn = Form(False); [kn.ell(P[k]+N[k]*.0045, (.0044,)*3) for k in range(3, 108, 5)]; out += gussteil(kn, ((-.36, .5, -.32), (.36, 1., .36)), .0014, 9000, {0: 'o_gold'}, rock_w)
    return zusammen(out)

# ---------------------------------------------------------------- Ketten, Zettel, Glocken
def zettel(p, L, b, k, seed, w, richt=None):
    """Papierstreifen, hängt an p nach unten"""
    g = np.random.RandomState(seed); n, m = 9, 22; u, v = np.meshgrid(np.linspace(-.5, .5, n), np.linspace(0, 1, m), indexing='ij'); u, v = u.ravel(), v.ravel(); a = g.uniform(0, 6.28) if richt is None else richt; tw = a+g.normal(0, .5)*v+.25*np.sin(v*5+a); roll = g.uniform(-.35, .35); X_ = np.stack([np.cos(tw), 0*tw, np.sin(tw)], 1); Z_ = np.stack([-np.sin(tw), 0*tw, np.cos(tw)], 1); P = np.asarray(p)+X_*(u*b)[:, None]+V(0, -1, 0)*(v*L)[:, None]+Z_*(L*(.10*np.sin(v*4.2+seed)*v+roll*v**3*.35)+.10*b*np.cos(u*3.1*2)*(.4+v)+.004*nz(np.c_[u*2, v*5, 0*u+seed], 1, 3))[:, None]
    T = netz_uv(n, m); h = .97+.05*nz(np.c_[u*7+seed, 0*u, 0*u], 1, 3, .6)-(.30*st(.10, .0, np.abs(u-g.uniform(-.3, .3))) if g.rand() < .5 else 0); T = T[(v < h)[T].all(1)].astype(np.uint32); N = normalen(P, T); uv = np.stack([((k % 4)+.5+u*.86)/4, ((k//4 % 2)+.02+v*.96)/2], 1); i, j = np.unique(T, return_inverse=True); return teil('o_papier', P[i].astype(F), N[i], j.reshape(-1, 3).astype(np.uint32), w, uv[i], .5+.3*nz(P[i], 20, 2, s=seed))
@baue
def behang(z):
    out = []; g = np.random.RandomState(17)
    for i, (s, k, t, L, a) in enumerate(HANG):
        if z and s < 0 and (k in (3, 4) or k == 0 and t > .45): continue
        n = 'hang'+chr(97+i); p = anker(s, k, t); w = lambda P, n=n, p=p, L=L: R.sheet_weights(n, np.zeros(len(P)), np.clip((p[1]-P[:, 1])/L, 0, 1)); l = L-(.05 if 'g' in a else .03 if 'j' in a else 0); out.append(seil(np.stack([p[0]+.0015*np.sin(np.linspace(0, 9, 40)), p[1]-np.linspace(-.004, l, 40), np.full(40, p[2])], 1), .0019, w, litzen=2))
        if 'g' in a: out += setzen(vorlage('glocke'), rot('y', g.uniform(0, 90)), p-V(0, l, 0), 1.05, w)
        if 'j' in a: out += setzen(vorlage('scheibe'), rot('y', g.uniform(0, 180)), p-V(0, l-.006, 0), 1., w)+quaste(p-V(0, l+.036, 0), .07, 90, .0065, w, i)
        if 'w' in a: out += [q_ for h in (.35, .47, .57) for q_ in setzen(vorlage('wirbel'), dreh((0, 1, 0), (np.cos(h*30), 0, np.sin(h*30))), p-V(0, L*h, 0), .85, w)]
        if 'z' in a: [out.append(zettel(p-V(0, L*h, 0), g.uniform(.10, .15), .034, g.randint(0, 8), i*7+j, w)) for j, h in enumerate((.12, .30) if len(a) > 1 else (.05, .22, .55))]
    # Schnüre zwischen den Sprossen, daran Zettel
    for i, (a, b, d) in enumerate((((-1, 0, .42), (-1, 3, .35), .07), ((-1, 0, .60), (-1, 5, .35), .05), ((-1, 1, .6), (-1, 2, .55), .06), ((1, 0, .45), (1, 1, .75), .09), ((1, 2, .7), (1, 3, .45), .06))):
        if z and i < 2: continue
        p, q = anker(*a), anker(*b); t = np.linspace(0, 1, 40)[:, None]; W = p*(1-t)+q*t-V(0, d, 0)*4*t*(1-t); out.append(seil(W, .0021, KOPF, litzen=2)); [out.append(zettel(W[int(h*39)]-V(0, .001, 0), g.uniform(.07, .115), .028, g.randint(0, 8), 90+i*5+j, KOPF, np.arctan2(*(q-p)[[2, 0]])+g.normal(0, .3))) for j, h in enumerate((.25, .5, .74))]
    return zusammen(out)
@baue
def perlen(z):
    """Kette aus Wirbeln um Hals und Brust, kleinere am linken Handgelenk"""
    S = huelle(.022); [S.ell(SB*V(s, 1, 1), (.08, .08, .09), .05) for s in (-1, 1)]; S.kurve([(0, 1.44, .04), (0, 1.60, -.005)], [.080, .050], .04); a = np.linspace(0, 2*np.pi, 300); c = (1+np.cos(a))/2; P = np.stack([.125*np.sin(a)*(1+.10*np.sin(a*2+1)), 1.502-.372*c**1.25, -.175*np.cos(a)+.03], 1).astype(F)
    for _ in range(40): d = S(P); G = np.stack([S(P+e)-S(P-e) for e in np.eye(3, dtype=F)*.002], 1); G /= np.linalg.norm(G, axis=1)[:, None]; P = P-G*(d-.015)[:, None]*.6; P = np.stack([gaussian_filter1d(P[:, k], 2, mode='wrap') for k in range(3)], 1).astype(F)
    if z: k = (a > .55) & (a < 6.1); P, G = P[k], G[k]
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]; n = int(L[-1]/.0205); out = [seil(P, .0022, glatt_w(['chest', 'spine', 'neck', 'clav'], .05), litzen=2)]; g = np.random.RandomState(1); w = glatt_w(['chest', 'spine'], .05)
    for i in range(n): k = np.searchsorted(L, (i+.5)*L[-1]/n).clip(1, len(P)-2); out += setzen(vorlage('wirbel'), dreh(P[k+1]-P[k-1], G[k]+g.normal(0, .16, 3)), P[k], (.86+.24*np.sin(np.pi*i/n)**.5)*g.uniform(.92, 1.08), w)
    p = KP; w = lambda q: R.sheet_weights('kette', np.zeros(len(q)), np.clip((p[1]-q[:, 1])/.30, 0, 1)); t = np.linspace(0, 1, 60); x = .016*np.sin(np.pi*np.minimum(t*1.05, 1)); W_ = np.r_[np.stack([p[0]+x, p[1]-.23*t, 0*t+p[2]], 1), np.stack([p[0]-x, p[1]-.23*t, 0*t+p[2]+.004], 1)[::-1]]; out += [seil(W_[:60], .0014, w, litzen=2), seil(W_[60:], .0014, w, litzen=2)]
    for i in range(34): m = int((i+.5)/34*119); out += setzen(vorlage('wirbel'), dreh(W_[min(m+1, 119)]-W_[max(m-1, 0)], g.normal(0, 1, 3)+V(0, 0, 1.5)), W_[m], .50, w)
    q = p-V(0, .235, 0); out += setzen(vorlage('scheibe'), rot('y', 20), q+V(0, .006, 0), .9, w)+quaste(q-V(0, .032, 0), .075, 100, .0065, w, 5)
    u = np.linspace(0, 4*np.pi, 90); m = lambda P: P*V(-1, 1, 1); c0 = R.W-R.d*.012; Q = c0+R.d*(.010*(u/12.6)-.01)[:, None]+(o_*np.cos(u)[:, None]+V(0, 0, 1)*np.sin(u)[:, None])*.0275; f = lambda P: fest(P, fore_l=1.); out.append(seil(m(Q), .0014, f, litzen=2)); [out.extend(setzen(vorlage('wirbel'), dreh(m(Q[min(k+1, 89)]-Q[max(k-1, 0)]), m(Q[k]-c0)), m(Q[k]), .5, f)) for k in range(1, 90, 3)]; return zusammen(out)
