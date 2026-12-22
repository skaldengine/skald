"""Orun: Skelett mit Stoffbahnen, Gewichte, Vorlagen, Teilelager, Zusammenbau. Die Teile selbst stehen in orun_teile.py und orun_stoffe.py."""
from orun_ruestung import *
import orun_kopf as KO, orun_leib as LE, orun_tuch, skraw, pickle, time
from scipy.ndimage import gaussian_filter1d, maximum_filter1d, map_coordinates
from scipy.spatial import cKDTree
DIR = orun_tuch.DIR; ZIEL = lambda z: os.path.join(ROOT, 'cache', 'art', 'models', 'orun_zorn.skraw' if z else 'orun.skraw')
def tuch(n): return np.load(os.path.join(DIR, 'tuch_%s.npz' % n))['P'].astype(F)

# ---------------------------------------------------------------- Skelett: Stoffbahnen, Haar, Behang
CC, CR, SC, SR = 6, 5, 12, 6; ROCK = .82
# Behang am Geweih: Seite, Sprosse, Lage, Länge, Art (z Zettel, g Glocke, j Jadering, w Wirbel)
HANG = [(-1, 0, .30, .20, 'zg'), (-1, 0, .52, .26, 'g'), (-1, 0, .72, .17, 'z'), (-1, 3, .55, .30, 'j'), (-1, 3, .86, .15, 'g'), (-1, 2, .60, .18, 'z'), (-1, 4, .55, .20, 'wg'), (1, 0, .34, .24, 'gz'), (1, 0, .56, .33, 'wz'), (1, 0, .74, .20, 'g'), (1, 3, .55, .17, 'z'), (1, 5, .78, .16, 'j')]
def anker(s, i, t, frei=.006):
    """Punkt unter einer Sprosse des Geweihs"""
    p, r = (GEWEIH_L if s < 0 else GEWEIH_R)[i]; q = spline(np.c_[np.array(p, float), r], 100)[int(t*99)]; return Satz(None, MS).P(q[:3])-V(0, q[3]/100-frei, 0)
def bart_f(u, v): u, v = np.asarray(u, float), np.asarray(v, float); return np.stack([(u-.5)*(.085+.10*np.sin(np.minimum(v*1.5, 1)*np.pi/2)-.10*v**3), 1.605-.66*v, np.interp(v, [0, .1, .25, .5, .75, 1], [-.095, -.128, -.150, -.162, -.160, -.170])+.14*(u-.5)**2], -1)
def haar_f(u, v): u, v = np.asarray(u, float), np.asarray(v, float); x = u-.5; return np.stack([x*(.15+.13*np.sin(np.minimum(v*1.4, 1)*np.pi/2)-.08*v**2), 1.735-.80*v, np.interp(v, [0, .1, .22, .4, .7, 1], [.065, .100, .150, .200, .215, .200])-.32*x**2*(1-.35*v)], -1)
KP = R.W*V(-1, 1, 1)+R.d*V(-1, 1, 1)*.02+V(.02, -.02, 0)       # Gebetskette am linken Handgelenk
def aermel_netz():
    AE = tuch('aermel'); n, m = AE.shape[:2]; T = [AE[np.argmin(AE[:, j, 1]), j] for j in (int(m*.50), int(m*.74), m-1)]; ax = lambda p: R.A+R.d*((p-R.A)@R.d); return np.stack([np.stack([ax(p)+(p-ax(p))*t for t in (.35, .68, 1.)]) for p in T])
def skelett():
    G = gaussian_filter1d(tuch('umhang'), 190/9, axis=0, mode='nearest'); n, m = G.shape[:2]; R.sheet('cape', 'chest', np.stack([[G[int(round(a*(n-1)/(CC-1))), int(round(b*(m-1)/CR))] for b in range(CR+1)] for a in range(CC)]))
    # Rockbahnen: die Knochen hängen fast senkrecht um die Beine, das ausgestellte Netz sitzt starr daran. So fällt der Rock unter Schwerkraft nicht zusammen; sie enden über dem Boden, sonst staucht er sich
    G = gaussian_filter1d(tuch('ober'), 330/14, axis=0, mode='wrap'); n, m = G.shape[:2]; B = []
    for a in range(SC):
        k = int(round(a*n/SC)) % n; q = np.stack([G[k, int(round(b*(m-1)/SR*ROCK))] for b in range(SR+1)]); w = np.arctan2(q[0, 0], -(q[0, 2]-.015)); r = np.hypot(q[:, 0], q[:, 2]-.015); r = np.minimum(r, r[0]+(.205-r[0])*np.linspace(0, 1, SR+1)**.7); B.append(np.stack([np.sin(w)*r, np.linspace(q[0, 1], .19, SR+1), .015-np.cos(w)*r], 1))
    R.sheet('skirt', 'hips', np.array(B))
    g = lambda f, c, r: np.stack([[f(a/(c-1), b/r) for b in range(r+1)] for a in range(c)]).astype(F); R.sheet('bart', 'head', g(bart_f, 3, 4)); R.sheet('haar', 'head', g(haar_f, 4, 4)); A = aermel_netz(); R.sheet('arma', 'fore_l', A*V(-1, 1, 1)); R.sheet('armb', 'fore_r', A)
    for i, (s, k, t, L, a) in enumerate(HANG): p = anker(s, k, t); R.sheet('hang'+chr(97+i), 'head', np.array([[p-V(0, L*b/3, 0) for b in range(4)]], F))
    R.sheet('kette', 'fore_l', np.array([[KP-V(0, .30*b/3, 0) for b in range(4)]], F))
skelett()

# ---------------------------------------------------------------- Gewichte, Einsetzen
KOPF = lambda P: fest(P, head=1.)
def rock_uv(u, v):
    """Rock: je Ecke drei Stoffknochen und das Schienbein ihrer Seite, das den Rock bei weitem Stand mitnimmt; oben fest an der Hüfte"""
    n = len(u); v = np.clip(v, 0, 1); a = (u % 1)*SC; a0 = np.floor(a).astype(int); fa = a-a0; b = np.clip(v/ROCK*SR-.5, 0, SR-1); b0 = np.minimum(np.floor(b).astype(int), SR-1); fb = b-b0; b1 = np.minimum(b0+1, SR-1); c0, c1 = a0 % SC, (a0+1) % SC; g = R.i['skirt_0_0']; K = lambda c, r: g+c*SR+r; t = fa+fb < 1
    J = np.stack([np.where(t, K(c0, b0), K(c1, b1)), K(c1, b0), K(c0, b1)], 1); W = np.stack([np.where(t, 1-fa-fb, fa+fb-1), np.where(t, fa, 1-fb), np.where(t, fb, 1-fa)], 1); s_ = np.sin(u*2*np.pi); k = .74*st(.20, .46, v)*st(.06, .62, np.abs(s_)); h = st(.03, .20, v)
    J4 = np.where(v < .22, R.i['hips'], np.where(s_ > 0, R.i['shin_r'], R.i['shin_l'])); w4 = np.where(v < .22, 1-h, k); return np.c_[J, J4].astype(np.uint8), np.c_[W*(1-w4)[:, None], w4].astype(F)
def rock_w(P): P = np.atleast_2d(P); th = np.arctan2(P[:, 0], -(P[:, 2]-.015)); return rock_uv((th/(2*np.pi)) % 1, (1.035-P[:, 1])/1.0)
def nah(P, w): b = cKDTree(P); return lambda p: (lambda i: (w[0][i], w[1][i]))(b.query(p)[1])
def setzen(L, M, t, sc, w):
    """Vorlage drehen, verschieben, starr anheften; w(Mitte) → Gewichte"""
    out = []; J, W = w(np.asarray(t, F)[None])
    for p in L: out.append(skraw.Part(p.mat, (p.pos@np.asarray(M, F).T*sc+np.asarray(t, F)).astype(F), (p.nrm@np.asarray(M, F).T).astype(F), p.tris, p.uv, p.col.copy(), np.repeat(J, len(p.pos), 0), np.repeat(W, len(p.pos), 0))); q = out[-1]; q.col[:, 3] = np.clip(np.maximum(q.col[:, 3], .8*st(.0, .4, nz(q.pos, (17, 9, 17), 4, .6, 43))), 0, 1)
    return out
def zusammen(L):
    """Teile gleichen Werkstoffs verbinden"""
    d = {}; out = []
    for p in L: d.setdefault(p.mat, []).append(p)
    for m, q in d.items(): o = np.cumsum([0]+[len(p.pos) for p in q]); g = lambda a: np.concatenate([getattr(p, a) for p in q]); out.append(skraw.Part(m, g('pos'), g('nrm'), np.concatenate([p.tris.astype(np.int64)+a for p, a in zip(q, o)]).astype(np.uint32), np.concatenate([np.zeros((len(p.pos), 2), F) if p.uv is None else p.uv for p in q]).astype(F), g('col'), g('joints'), g('weights')))
    return out
def dreh(x, y):
    """Rahmen aus x- und ungefährer y-Richtung"""
    x = np.asarray(x, float); x = x/np.linalg.norm(x); z = np.cross(x, y); z /= np.linalg.norm(z); return np.stack([x, np.cross(z, x), z], 1)
_V = {}; VORL = {'wirbel': (.0007, 560, {0: 'o_wirbel'}), 'glocke': (.0005, 1900, {0: 'o_bronze'}), 'scheibe': (.0006, 1200, {0: 'o_jade'}), 'schnalle': (.0006, 15000, {2: 'o_bronze', 1: 'o_gold', 5: 'o_jade', 0: 'o_bronze'})}
def vorlage(n):
    """Kleinteil, einmal gerechnet und oft gesetzt"""
    if n not in _V:
        c = os.path.join(DIR, 'teile', 'v_%s.pkl' % n); import inspect, hashlib; k = hashlib.md5((str(VORL[n])+inspect.getsource(globals()[n])).encode()).hexdigest(); r = pickle.load(open(c, 'rb')) if os.path.exists(c) else (0, 0)
        if r[0] != k: h, z, m = VORL[n]; r = (k, gussteil(globals()[n](), KASTEN_R[n], h, z, m, KOPF)); pickle.dump(r, open(c, 'wb'))
        _V[n] = r[1]
    return _V[n]
def netz_uv(n, m): i = (np.arange(n-1)[:, None]*m+np.arange(m-1)[None]).ravel(); return np.r_[np.stack([i, i+m, i+m+1], 1), np.stack([i, i+m+1, i+1], 1)]

_R = {}
def robe(th, y, off):
    """Äußerste Stoffschicht rund um die Beine als Fläche r(th, y), leicht geglättet"""
    if not _R:
        A, Y = np.meshgrid(np.linspace(0, 2*np.pi, 181)[:-1], np.linspace(.03, 1.03, 60), indexing='ij'); D = np.stack([np.sin(A), 0*A, -np.cos(A)], -1).reshape(-1, 3); O = np.stack([0*Y, Y, 0*Y+.015], -1).reshape(-1, 3); r = np.full(len(D), .13, F)
        for n in ('ober', 'unter'): q = tuch(n); a, m = q.shape[:2]; i = np.arange(a)[:, None]; j = np.arange(m-1)[None]; x = (i*m+j).ravel(); b = (((i+1) % a)*m+j).ravel(); S = Strahl(q.reshape(-1, 3), np.r_[np.stack([x, b, b+1], 1), np.stack([x, b+1, x+1], 1)]); f, h, _ = S.treffer(O+D*.8, -D, .75); r = np.maximum(r, np.where(h >= 0, .8-f, 0))
        r = maximum_filter1d(r.reshape(A.shape), 5, axis=0, mode='wrap'); _R['r'] = gaussian_filter1d(gaussian_filter1d(r, 2.5, axis=0, mode='wrap'), 1.5, axis=1, mode='nearest')
    th, y = np.broadcast_arrays(np.asarray(th, float), np.asarray(y, float)); r = np.pad(_R['r'], ((0, 1), (0, 0)), 'wrap'); r = map_coordinates(r, [(th/(2*np.pi)*180) % 180, np.clip((y-.03)/1.0*59, 0, 59)], order=1, mode='nearest')+off; return np.stack([np.sin(th)*r, y, -np.cos(th)*r+.015], -1)

# ---------------------------------------------------------------- Teilelager und Zusammenbau
ROH = {}; TEILE = {}
def baue(f): n = f.__name__; ROH[n] = f; TEILE[n] = lambda z: hole(n, z); return f
def hole(n, z, neu=()):
    """Teil aus dem Lager oder neu, wenn sich sein Quelltext geändert hat"""
    import inspect, hashlib; f = ROH[n]; c_ = os.path.join(DIR, 'teile', '%s_%d.pkl' % (n, z)); k = hashlib.md5(inspect.getsource(f).encode()).hexdigest(); r = None; t = time.time()
    if os.path.exists(c_) and n not in neu and 'alle' not in neu: a, r = pickle.load(open(c_, 'rb')); r = r if a == k else None
    if r is None: r = f(z); pickle.dump((k, r), open(c_, 'wb'), 5); print('%-12s %8d Dreiecke %5.1f s' % (n, sum(len(p.tris) for p in r), time.time()-t), flush=True)
    return r
HAAR = {'o_bart2', 'o_haar2', 'o_faden', 'o_faden2', 'o_faden3', 'o_quaste', 'o_moosblatt', 'o_flechte'}
NADELN = {'o_seide': .020, 'o_robe': .020, 'o_borte': .020, 'o_leinen': .022, 'o_banner': .014}
def verdecken(L):
    """Verdeckung über alle Teile: nah und kräftig, dazu weiter und schwach. Haare zählen nur halb"""
    P = np.concatenate([p.pos for p in L]); o = np.cumsum([0]+[len(p.pos) for p in L]); T = np.concatenate([p.tris.astype(np.int64)+a for p, a in zip(L, o)]); S = Strahl(P, T)
    for p in L: h = p.mat in HAAR; a = verdeckung(S, p.pos, p.nrm, 8 if h else 22, .035 if h else .05, .0006); b = 1. if h else verdeckung(S, p.pos, p.nrm, 10, .16, .001, 7); k = a**(.6 if h else 1.15)*(1 if h else .45+.55*b); p.col[:, 0] = np.clip(k, .30 if p.mat in NADELN else .10, 1)
def nadeln(L):
    """Hält Stoff im groben Strahlennetz an seinen Falten fest: Ecken, die zwei Werkstoffe teilen, rührt die Maschine nicht an.
    In regelmäßigem Abstand bekommt je eine Stoffecke ein winziges, verdecktes Dreieck aus einem anderen Werkstoff"""
    out = []
    for p in L:
        if p.mat not in NADELN or len(p.tris) < 3000: continue
        d = NADELN[p.mat]; z = np.floor(p.pos/d).astype(np.int64); m = np.abs(p.pos-(z+.5)*d).sum(1); o = np.lexsort((m, z[:, 2], z[:, 1], z[:, 0])); k = np.r_[True, np.any(np.diff(z[o], axis=0) != 0, axis=1)]; i = o[k]; Q = p.pos[i]; b = cKDTree(Q); weg = np.zeros(len(Q), bool)
        for a, c in sorted(b.query_pairs(d*.55)): weg[c] |= not weg[a]
        i = i[~weg]; q, N = p.pos[i], p.nrm[i]; x = np.cross(N, V(.31, .9, .3)); x /= np.linalg.norm(x, axis=1)[:, None].clip(1e-6); P = np.stack([q, q-N*.0004+x*.0002, q-N*.0004-x*.0002], 1).reshape(-1, 3).astype(F); C = np.repeat(p.col[i], 3, 0); C[:, 0] = .1; out.append(skraw.Part('o_dunkel', P, np.repeat(N, 3, 0), np.arange(len(P), dtype=np.uint32).reshape(-1, 3), np.zeros((len(P), 2), F), C, np.repeat(p.joints[i], 3, 0), np.repeat(p.weights[i], 3, 0)))
    return out
def heil(n, z, neu):
    if not os.environ.get('WEITER'): return hole(n, z, neu)
    try: return hole(n, z, neu)
    except Exception: import traceback; print('FEHLER', n, traceback.format_exc()[-900:], flush=True); return []
def sammeln(z, neu=()): return [(n, heil(n, z, neu)) for n in ROH if n not in os.environ.get('OHNE', '').split() and not (os.environ.get('NUR') and n not in os.environ['NUR'].split())]
def bau(z, neu=()):
    A = sammeln(z, neu); L = [p for _, q in A for p in q]; print('  '+', '.join('%s %d' % (n, sum(len(p.tris) for p in q)) for n, q in A)); verdecken(L); N = nadeln(L); L += N; d = {}
    for p in L: d.setdefault(p.mat, []).append(p)
    skraw.write(ZIEL(z), [p for m in sorted(d) for p in d[m]], R.bones()); print('Dreiecke', sum(len(p.tris) for p in L), 'Nadeln', sum(len(p.tris) for p in N), 'Knochen', len(R.b), 'Werkstoffe', len(d), sorted(d), flush=True)
VF = {'o_jade': (.25, .45, .33), 'o_gold': (.6, .4, .15), 'o_naht': (.7, .45, .15), 'o_bronze': (.20, .13, .07), 'o_gruenspan': (.13, .22, .17), 'o_knochen': (.45, .38, .27), 'o_zahn': (.5, .42, .28), 'o_geweih': (.28, .22, .15), 'o_haut': (.25, .24, .20), 'o_nagel': (.3, .22, .12), 'o_sinter': (.5, .48, .40), 'o_wurzel': (.14, .11, .08), 'o_bruchholz': (.35, .26, .16), 'o_moos': (.07, .11, .03), 'o_moosblatt': (.09, .15, .04), 'o_stein': (.28, .28, .26), 'o_seide': (.02, .03, .027), 'o_robe': (.05, .055, .045), 'o_borte': (.20, .13, .06), 'o_leinen': (.24, .22, .17), 'o_leinen2': (.2, .18, .14), 'o_banner': (.28, .18, .08), 'o_papier': (.5, .42, .25), 'o_bart': (.45, .44, .40), 'o_bart2': (.55, .54, .50), 'o_haar': (.35, .34, .31), 'o_haar2': (.45, .44, .40), 'o_glut': (.2, 1.4, .8), 'o_riss': (.2, 1.2, .7), 'o_glutrand': (.2, 1.2, .7), 'o_schuppe': (.10, .22, .16), 'o_kralle': (.05, .045, .04), 'o_fleisch': (.12, .03, .02), 'o_rippe': (.45, .38, .27), 'o_wirbel': (.40, .33, .22), 'o_flechte': (.25, .28, .18), 'o_leder': (.05, .035, .025)}
def bild(z, datei, winkel=(0, 45, 90, 180, -45), **k):
    """Vorschau aller Teile ohne Grafikkarte"""
    L = [p for _, q in sammeln(z) for p in q]; o = np.cumsum([0]+[len(p.pos) for p in L]); rundum(np.concatenate([p.pos for p in L]), np.concatenate([p.nrm for p in L]), np.concatenate([p.tris.astype(np.int64)+a for p, a in zip(L, o)]), np.concatenate([np.broadcast_to(np.array(VF.get(p.mat, (.1, .1, .1)), F), p.pos.shape) for p in L]), os.path.join(ROOT, 'cache', 'bilder', datei), w=winkel, **k)
