"""Orun: Haar, Bart, Gewänder, Banner, Umhang, Ärmel. z = 0 heil und verrottet, z = 1 verbrannt und kürzer"""
from orun_teile import *

# ---------------------------------------------------------------- Haar
def straehnen(W, r0, je, seed, w, mat, br=.00050, wind=5., offen=.35):
    """Verfilzte Strähnen: je Mittellinie (n, k, 3) ein Kern und lose Haare, die sich darum winden und unten auffächern"""
    g = np.random.RandomState(seed); n, k = W.shape[:2]; t = np.linspace(0, 1, k); T = np.gradient(W, axis=1); T /= np.linalg.norm(T, axis=2)[..., None]; u = np.cross(T, V(.2, .1, .97)); u /= np.linalg.norm(u, axis=2)[..., None]; v = np.cross(T, u); r0 = np.broadcast_to(r0, n); pr = (.55+.75*np.sin(np.pi*np.minimum(t*1.25, 1))**.8)*(1-t**3*.75); r = r0[:, None]*pr*(1+.35*nz(np.stack([np.tile(t*7, n), np.repeat(np.arange(n)*3.1, k), np.zeros(n*k)], 1), 1, 2, s=seed).reshape(n, k)); out = [schnuere(W, r*.80*(1-t**2*.9), w(W.reshape(-1, 3).astype(F)), up=(0, .2, 1), seiten=7, flach=.8, mat=mat, seed=seed, uvs=.05, belag=.25+.7*t**1.4)]
    m = n*je; i = np.repeat(np.arange(n), je); a = g.uniform(0, 6.283, m); q = np.sqrt(g.rand(m)); L = np.clip(g.normal(.92, .16, m), .4, 1.12); ph = a[:, None]+wind*t[None]*np.where(i % 2, 1, -1)[:, None]+.5*nz(np.stack([np.tile(t*4, m), np.repeat(np.arange(m)*1.7, k), np.zeros(m*k)], 1), 1, 2, s=seed+1).reshape(-1, k); rr = r[i]*(.72+.42*q[:, None])*(1+offen*3*t[None]**4*q[:, None])*(1+(g.rand(m) < .10)[:, None]*t[None]**1.2*g.uniform(.4, 2.2, (m, 1)))
    f = t[None]*L[:, None]*(k-1); f0 = np.minimum(f.astype(int), k-2); ff = (f-f0)[..., None]; hol = lambda A: A[i[:, None], f0]*(1-ff)+A[i[:, None], f0+1]*ff; N = hol(u)*np.cos(ph)[..., None]+hol(v)*np.sin(ph)[..., None]; weg = hol(W)+N*rr[..., None]; e = np.unique(np.round(np.linspace(0, k-1, k*2//3)).astype(int)); weg = weg[:, e]; out.append(schnuere(weg, br*g.uniform(.6, 1.3, (m, 1))*(1-t[e]**4*.85)[None], w(weg.reshape(-1, 3).astype(F)), up=N.mean(1), seiten=2, mat=mat+'2', seed=seed, belag=np.clip(.85*t[e]**1.6+g.uniform(-.2, .25, (m, 1)), 0, .9))); return out
def bahn_w(n, f):
    """Gewichte einer Haarbahn: nächste Lage (u, v) auf der Fläche f"""
    U, Vv = np.meshgrid(np.linspace(0, 1, 13), np.linspace(0, 1, 40), indexing='ij'); U, Vv = U.ravel(), Vv.ravel(); b = cKDTree(f(U, Vv)); return lambda P: (lambda i: R.sheet_weights(n, U[i], Vv[i]))(b.query(P)[1])
def wirr(n, k, t, f, amp, s): return np.stack([nz(np.stack([np.tile(t*f, n), np.repeat(np.arange(n)*2.3, k), np.full(n*k, a*5.)], 1), 1, 3, s=s+a).reshape(n, k)*amp*t**.7 for a in range(3)], -1)
@baue
def bart(z):
    g = np.random.RandomState(23); n = 44; k = 20; u = np.sort(g.rand(n)); tief = g.rand(n); L = (.55+.45*np.sin(np.pi*np.clip(u, .02, .98)))*g.uniform(.62, 1.05, n)*(np.where(u > .62, .62, .34)*g.uniform(.8, 1.25, n) if z else 1.); t = np.linspace(0, 1, k); W = np.stack([bart_f(u[i]+.05*np.sin(t*g.uniform(5, 10)+g.uniform(0, 6))*t, t*L[i]) for i in range(n)]); W[..., 2] += (tief*.052-.012)[:, None]*(1-.2*t); W += wirr(n, k, t, 3.6, .020, 2); w = bahn_w('bart', bart_f); out = straehnen(W, .0062+.0058*g.rand(n), 115, 4, w, 'o_bart')
    for i in np.linspace(4, n-5, 7).astype(int): j = g.randint(7, 13); out += setzen(vorlage('wirbel'), dreh(W[i, j+1]-W[i, j-1], V(0, 0, -1)), W[i, j], .72, w)      # Wirbel in einzelnen Strähnen
    return zusammen(out)
@baue
def haar(z):
    g = np.random.RandomState(29); n = 58; k = 22; u = np.sort(np.r_[g.rand(n-12), g.uniform(-.10, .06, 6), g.uniform(.94, 1.10, 6)]); L = g.uniform(.52, 1.02, n)*(.85+.15*np.sin(np.pi*np.clip(u, 0, 1))); t = np.linspace(0, 1, k); W = np.stack([haar_f(u[i]+.04*np.sin(t*g.uniform(4, 9)+g.uniform(0, 6))*t, t*L[i]) for i in range(n)]); W[..., 2] -= (g.rand(n)*.030)[:, None]; W += wirr(n, k, t, 3.2, .022, 12)
    s = np.abs(u-.5) > .44; W[s, :, 2] -= .10*st(0, .5, t)*(1-.2*t); return straehnen(W, .0075+.0065*g.rand(n), 92, 6, bahn_w('haar', haar_f), 'o_haar')      # Seitensträhnen fallen nach vorn

# ---------------------------------------------------------------- Stoffe
def saum(z, k1, k2, seed, f=17): return lambda u, v: v < (k2 if z else k1)+(.13 if z else .045)*nz(np.stack([u*f+seed, 0*u, 0*u], 1), 1, 5, .62, seed)-(.64 if z else .20)*np.clip(nz(np.stack([u*f*3.1, v*1.2+seed, 0*u], 1), 1, 3, .6, seed+1)-.12, 0, 1)*v
def loecher(u, v, dicht, seed): return nz(np.stack([u*9, v*7, 0*u+seed], 1), 1, 4, .55, seed) < dicht
def rand_ab(P, T):
    """Abstand jeder Ecke zum offenen Rand des Netzes"""
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1); k, i, c = np.unique(e[:, 0].astype(np.int64)*len(P)+e[:, 1], return_index=True, return_counts=True); r = np.unique(e[i[c == 1]]); return cKDTree(P[r]).query(P)[0] if len(r) else np.full(len(P), 1.)
def stoffe(P, N, T, w, u, v, z, seed, teile, nass=.70, oben=.10):
    """Netz auf Werkstoffe verteilen: teile = [(Werkstoff, Maske je Dreieck, uv)]. A = verrotteter oder verkohlter Rand; z: die letzten Millimeter glimmen"""
    d = rand_ab(P, T); a = np.clip(st(nass, 1.04, v+.20*nz(P, 8, 5, s=seed)), 0, 1)*.9; d = np.where(v > oben, d, 1.)
    if z: a = np.maximum(np.maximum(a*.5, .95*st(.17, .0, d+.075*nz(P, 13, 5, .6, s=seed))), .8*st(.10, .55, nz(P, 6, 6, .62, s=seed+5))*st(.05, .4, v))
    else: a = np.maximum(a, .55*st(.020, .0, d))
    if teile[0][0] == 'o_banner': a = np.maximum(a, .62*st(-.05, .5, nz(P, 9, 6, .62, s=seed+8)))
    b = .5+.38*nz(P, 7, 4, s=seed+1); out = []; glut = np.exp(-(d/.0040)**2)*st(-.05, .40, nz(P, 16, 4, .6, s=seed+2)) if z else 0*d; gl = glut[T].max(1) > .04
    for m, k, U in teile+([('o_glutrand', None, teile[0][2])] if z else []):
        t = gl if k is None else k & ~gl
        if not t.any(): continue
        i, j = np.unique(T[t], return_inverse=True); out.append(teil(m, P[i]-N[i]*(2e-5*len(out)), N[i], j.reshape(-1, 3).astype(np.uint32), (w[0][i], w[1][i]), U[i], glut[i] if m == 'o_glutrand' else b[i], a[i]))
    return out
mitte = lambda P: P*V(0, 1, 0)+V(0, 0, .015)
@baue
def gewaender(z):
    # Untergewand, unten ausgefranst
    q = tuch('unter'); f = saum(z, .965, .72, 3); P, N, T, u, v = stoffnetz(q, 1.0, True, (2.6, 1.05), None, None, maske=lambda u, v, P: f(u, v) & loecher(u, v, .72-.35*v, 5)); P, N, T = aussen(P, N, T, mitte(P)); w = rock_uv(u, v*1.02); out = stoffe(P, N, T, w, u, v, z, 2, [('o_leinen', np.ones(len(T), bool), np.stack([u*2.6/.30, v*1.05/.30], 1))], .55); out += fransen(P, T, u, v, nah(P, w), 'o_faden', 5, .030, lambda v: v > .3, 600)
    # Obergewand: vorn offen, der Spalt wird nach unten weiter
    q = tuch('ober'); f = saum(z, .955, .60, 8, 13)
    def m(u, v, P): a = np.abs((u+.5) % 1-.5); return f(u, v) & (a > .012+.085*v**1.2+.010*nz(np.stack([v*9, 0*v, 0*v], 1), 1, 4, s=4)) & loecher(u, v, .66-.30*v**2, 9) & ~((np.abs(u-.40-.012*np.sin(v*20)) < .006*st(.35, .9, v)) & (v > .45)) & ~((np.abs(u-.71-.010*np.sin(v*17)) < .008*st(.5, .9, v)) & (v > .6))
    P, N, T, u, v = stoffnetz(q, 1.05, True, (3.0, 1.2), None, None, maske=m); P, N, T = aussen(P, N, T, mitte(P)); w = rock_uv(u, v); lg = 1.00+.36*((1-np.cos(u*2*np.pi))/2)**2.2; a = np.abs((u+.5) % 1-.5); r_ = np.clip((a-.012-.085*v**1.2)*3.0, 0, 9); kante = r_[T].mean(1) < .055
    out += stoffe(P, N, T, w, u, v, z, 4, [('o_robe', ~kante, np.stack([u*2.88/.32, v*lg/.32], 1)), ('o_borte', kante, np.stack([v*1.1/.24, np.clip(.5-.5*r_/.12, 0, .5)], 1))], .66); return out+fransen(P, T, u, v, nah(P, w), 'o_faden2', 7, .026, lambda v: v > .25, 560)
def streifen(f, w, L, b, spalte, seed, z, fein=(16, 110)):
    """Schmale Stoffbahn auf einer Fläche f(x quer in m, v 0..1 längs, Abstand) → Punkte"""
    g = np.random.RandomState(seed); n, m = fein; u, v = np.meshgrid(np.linspace(-.5, .5, n), np.linspace(0, 1, m), indexing='ij'); u, v = u.ravel(), v.ravel(); a = g.uniform(0, 6.28, 4); x = u*b*(1-.16*v*(.5+.5*np.sin(v*7+a[0])))+.018*np.sin(v*3.3+a[1])*v; o = .006+.012*v+.010*np.sin(u*7.5+a[2]+v*2.2)*(.25+v)+.007*np.sin(v*11+a[3]+u*2)*v; P = f(x, v, o); T = netz_uv(n, m); h = .95-(g.uniform(.1, .45) if z else 0)+.06*nz(np.stack([u*9+seed, 0*u, 0*u], 1), 1, 4, .62, seed)-g.uniform(.08, .35)*np.clip(1-np.abs(u-g.uniform(-.3, .3))/.05, 0, 1)
    r = .5-np.abs(u) > .02*nz(np.stack([v*30, np.sign(u), 0*u], 1), 1, 4, .6, seed); T = T[((v < h) & r)[T].all(1)]; i, j = np.unique(T, return_inverse=True); T = j.reshape(-1, 3).astype(np.uint32); P, u, v = P[i].astype(F), u[i], v[i]; P, u, v = rand_glatt(P, T, (u, v), n=4); N = normalen(P, T); N /= np.linalg.norm(N, axis=1)[:, None].clip(1e-9); P, N, T = aussen(P, N, T, P*V(0, 1, 0)); uv = np.stack([(spalte+.5+u*.96)/4, v*min(L/.62, 1)*.98+.01], 1); W = w(P, u*b, v); return stoffe(P, N, T, W, u, v, z, seed, [('o_banner', np.ones(len(T), bool), uv)], .62)+fransen(P, T, u, v, nah(P, W), 'o_faden3', seed, .022, lambda v: v > .4, 500)
def vorn_w(u, v):
    """Stola: zwischen Hüfte und beiden Schienbeinen gespannt, so bleibt sie auch in der Hocke gerade; das Ende der vorderen Bahn gibt etwas Schwung"""
    v = np.clip(v, 0, 1); f = lambda a: np.full(len(v), R.i[a]); c = .30*st(.10, .95, v); k = np.clip((v-.10)/.80, 0, 1)**1.15*(1-c)/2
    return np.stack([f('hips'), f('skirt_0_%d' % (SR-1)), f('shin_l'), f('shin_r')], 1).astype(np.uint8), np.stack([1-c-2*k, c, k, k], 1).astype(F)
@baue
def bahnen(z):
    """Stola vorn und Banner rund um die Hüfte"""
    q = tuch('stola').copy(); th = np.arctan2(q[..., 0], -(q[..., 2]-.015)); r = np.hypot(q[..., 0], q[..., 2]-.015); g = robe(th, q[..., 1], .010); k = np.maximum(r, np.hypot(g[..., 0], g[..., 2]-.015))/r; q[..., 0] *= k; q[..., 2] = (q[..., 2]-.015)*k+.015
    U, W_ = np.meshgrid(np.linspace(0, 1, q.shape[0]), np.linspace(0, 1, q.shape[1]), indexing='ij'); s_ = U+.07*np.sin(W_*3.1+.6); fa = .5+.5*np.sin(s_*2*np.pi*2.2+.7+.5*np.sin(W_*4)); q[..., 2] -= (.012*fa**1.4+.005*(.5+.5*np.sin(s_*2*np.pi*4.7+2+W_*2)))*st(.04, .55, W_); f = saum(z, .955, .50, 11, 5); P, N, T, u, v = stoffnetz(q, 1.6, False, (.2, .9), None, None, maske=lambda u, v, P: f(u, v) & loecher(u, v, .70-.2*v, 3)); P, N, T = aussen(P, N, T, P*V(1, 1, 0)); w = vorn_w(u, v); out = stoffe(P, N, T, w, u, v, z, 1, [('o_banner', np.ones(len(T), bool), np.stack([(.02+u*.96)/4+.5, v*.98+.01], 1))], .66)+fransen(P, T, u, v, nah(P, w), 'o_faden3', 7, .030, lambda v: v > .3, 600)
    for i, (t0, y0, L, b, sp) in enumerate(((-17, 1.01, .62, .085, 1), (21, 1.0, .70, .095, 0), (44, .995, .46, .070, 3), (92, 1.0, .74, .10, 2), (128, 1.0, .55, .08, 1), (163, 1.0, .82, .11, 0), (188, 1.0, .60, .09, 3), (266, 1.0, .72, .09, 0))):
        def f(x, v, o, t0=t0, y0=y0, L=L): y = y0-v*L; c = robe(np.full(len(v), np.radians(t0)), y, .012); r = np.hypot(c[:, 0], c[:, 2]-.015); return robe(np.radians(t0)+x/r, y, .012+o)
        out += streifen(f, lambda P, x, v: rock_w(P), L, b, sp, 30+i, z)
    return zusammen(out)
@baue
def umhang_(z):
    q = tuch('umhang'); f = saum(z, .955, .55, 21, 11); riss = ((.13, .30, .007), (.27, .45, .005), (.41, .22, .009), (.58, .38, .006), (.72, .28, .005), (.86, .50, .006))
    def m(u, v, P):
        h = f(u, v) & loecher(u, v, .62-.25*v, 17)
        for a, t, b in riss: h = h & ~((v > 1-t) & (np.abs(u-a-.012*np.sin(v*25+a*9)) < b*st(1-t, 1, v)))
        return h
    P, N, T, u, v = stoffnetz(q, 1.3, False, (1.5, 1.44), None, None, maske=m); P, N, T = aussen(P, N, T, P*V(1, 1, 0)); w = R.sheet_weights('cape', u, v); b = (.34+.42*v)*2; s = (u-.5)*b; r_ = b/2-np.abs(s); kante = r_[T].mean(1) < .060; out = stoffe(P, N, T, w, u, v, z, 9, [('o_seide', ~kante, np.stack([s/.32, v*1.44/.32], 1)), ('o_borte', kante, np.stack([v*1.44/.24, np.clip(.5-.5*r_/.12, 0, .5)], 1))], .64)+fransen(P, T, u, v, nah(P, w), 'o_faden2', 3, .028, lambda v: v > .4, 560)
    # Bannerstreifen über dem Umhang
    G = gaussian_filter1d(q, 3, axis=0, mode='nearest'); Nn = np.cross(np.gradient(G, axis=0), np.gradient(G, axis=1)); Nn /= np.linalg.norm(Nn, axis=2)[..., None].clip(1e-9); Nn *= np.sign((Nn*(G*V(1, 0, 1))).sum(-1).mean()); mc = lambda A, a, b_: np.stack([map_coordinates(A[..., k], [a, b_], order=1, mode='nearest') for k in range(3)], -1)
    for i, (u0, v0, v1, b, sp) in enumerate(((.10, .02, .74, .10, 0), (.30, .03, .93, .115, 2), (.52, .02, .66, .10, 1), (.70, .03, .88, .11, 0), (.90, .02, .62, .09, 3))):
        def lage(x, v, u0=u0, v0=v0, v1=v1): vv = v0+(v1-v0)*v; return np.clip(u0+x/((.34+.42*vv)*2), 0, 1), vv
        def F_(x, v, o, lage=lage): a, c = lage(x, v); return mc(G, a*(q.shape[0]-1), c*(q.shape[1]-1))+mc(Nn, a*(q.shape[0]-1), c*(q.shape[1]-1))*(o+.012)[:, None]
        out += streifen(F_, lambda P, x, v, lage=lage: R.sheet_weights('cape', *lage(x, v)), (v1-v0)*1.44, b, sp, 50+i, z, (18, 130))
    return zusammen(out)
@baue
def aermel_(z):
    out = []; AE = tuch('aermel'); A = aermel_netz(); tl = [(p-R.A)@R.d for p in A[:, 2]]; tiefe = [np.linalg.norm(A[k, 2]-(R.A+R.d*tl[k])) for k in range(3)]
    for s in (-1, 1):
        if z and s > 0: continue
        f = saum(z, .955, .52, 31+s, 7) if s < 0 else saum(True, .8, .64, 33, 9); P, N, T, u, v = stoffnetz(AE, 1.2, True, (.8, .72), None, None, maske=lambda u, v, P: f(u, v) & loecher(u, v, .66-(.20 if s < 0 else .42)*v, 25+s)); h = (P-R.A)@R.d; ax = R.A+h[:, None]*R.d; P, N, T = aussen(P, N, T, ax); D = P-ax; r = np.linalg.norm(D, axis=1); unten = (D@R.inw)/r.clip(1e-6); t = np.interp(h, tl, tiefe); k = st(.065, .115, r)*st(.0, .5, unten); w = R.blend(R.weights(P, ['clav_r', 'arm_r', 'fore_r'], .075), R.sheet_weights('armb', np.interp(h, tl, [0, .5, 1]), np.clip((r/t-.35)/.65, 0, 1)), k)
        Q = stoffe(P, N, T, w, u, v, z, 12+s, [('o_robe', np.ones(len(T), bool), np.stack([u*.80/.32, v*.72/.32], 1))], .72)+fransen(P, T, u, v, nah(P, w), 'o_faden2', 13+s, .016, lambda v: v > .3, 560); a0, b0 = R.i['armb_0_0'], R.i['arma_0_0']
        for p in Q:
            if s < 0: q = spiegel(p); k_ = (p.joints >= a0) & (p.joints < a0+6); q.joints[k_] = p.joints[k_]-a0+b0; out.append(q)
            else: out.append(p)
    return out
