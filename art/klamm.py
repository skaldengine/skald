"""Die Klamm: Gelände, Steinpfad, Karstgipfel und die Szene selbst. Felsen und Pflanzen kommen aus scripts/klamm.py.
-> games/klamm/models/{klamm,pfad,gipfel}.skraw, games/klamm/klamm.hgt, games/klamm/scenes/klamm.toml
python art/klamm.py [hoehen] [boden] [pfad] [gipfel] [szene]"""
import numpy as np, os, sys, struct
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skraw import Part, write
from terrain import fbm, ss
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); SPIEL = ROOT+'/games/klamm/'
POOL = (0., -36., 17.); STATUE = (-.6, -41.)
FAELLE = [dict(name='fall_rechts', x=10.2, z=-50.5, oben=15.2, b=5.4), dict(name='fall_links', x=-11.6, z=-46.5, oben=17.8, b=2.4)]
def fluss_x(z): return (5.2*np.sin((z+12)*.047)+1.6*np.sin(z*.13+1))*ss(-30, -8, z)
def breite(z): return 7.6+1.5*np.sin(z*.09+2)+1.1*np.sin(z*.21)
def spiegel(z): return -.62*ss(-20.5, -16.5, z)-.5*ss(3, 7, z)-.62*ss(31, 36, z)-.5*ss(64, 70, z)-.006*np.clip(z+20, 0, 200)
def pfad_x(z): return fluss_x(z)-breite(z)/2-3.6-.9*np.sin(z*.11+.6)
def abstand(x, z):
    """Entfernung zur Wand (negativ = im Tal) und zum Fluss"""
    d = x-fluss_x(z); w = np.where(d < 0, 13.5+2.5*np.sin(z*.07+1), 9.5+2.*np.sin(z*.083+3)); rand = np.where(z > POOL[1], np.abs(d)-w, 99)
    p = np.hypot(x-POOL[0], (z-POOL[1])*1.12)-POOL[2]; k = 6.; h = np.clip(.5+.5*(p-rand)/k, 0, 1); return p*(1-h)+rand*h-k*h*(1-h), d
def grob(x, z):
    D, d = abstand(x, z); D = D+2.6*fbm(x*.07, z*.07, 4)+.7*fbm(x*.3, z*.3, 3); wy = spiegel(z); w = breite(z)
    boden = wy+.75+1.5*ss(-9, 2, D)+.35*fbm(x*.16, z*.16, 4)
    t = ss(-2., 1.6, w/2-np.abs(d)+.5*fbm(x*.5, z*.5, 3)); pool = ss(1.5, -3.5, np.hypot(x-POOL[0], (z-POOL[1])*1.12)-POOL[2]+3+.8*fbm(x*.25, z*.25, 4)); t = np.where(z < POOL[1]+4, 0, t); t = np.maximum(t, pool)
    tief = wy-1.05-.35*fbm(x*.3, z*.3, 4)-.5*pool; y = boden+(tief-boden)*t
    # Wand in Stufen, oben Hochwald, der nach außen ansteigt
    hoch = 25+5*fbm(x*.02, z*.02, 4)+ss(18, 90, D)*(16+12*fbm(x*.015+5, z*.015, 4)); steil = 7+6*ss(-36, -16, z); u = np.clip(D/steil, 0, 1); st = u+.055*np.sin(u*19+3*fbm(x*.05, z*.05, 3)); y = y+(hoch-y)*ss(0, 1, np.clip(st, 0, 1))
    y = y+ss(1, 6, D)*(1.6*fbm(x*.12, z*.12, 5, .55, True)+.6*fbm(x*.4, z*.4, 4))
    # Zulauf der Wasserfälle: Rinnen im Hochland, senkrechte Kante
    for f in FAELLE:
        k = ss(f['b']*.5+2.2, f['b']*.5-.2, np.abs(x-f['x']-1.6*np.sin((z-f['z'])*.09)*ss(0, -12, z-f['z']))+.5*fbm(x*.4, z*.4, 3)); hin = ss(f['z']+1.2, f['z']-.4, z); y = y+(f['oben']-.75-.03*(f['z']-z)-y)*k*hin*(z < f['z']+3); vor = k*ss(f['z']-.2, f['z']+1.4, z)*ss(f['z']+9, f['z']+5, z); y = y+(np.minimum(y, -1.6)-y)*vor
    return y, D, d, t
def felder(x, z):
    y, D, d, t = grob(x, z); px = np.abs(x-pfad_x(z)); auf = ss(-24, -19, z); weg = ss(2.4, 1.1, px+.5*fbm(x*.4, z*.4, 3))*auf
    frei = 1-weg; y = y+frei*(.16*fbm(x*.7, z*.7, 4)+.05*fbm(x*2.3, z*2.3, 4))+.012*fbm(x*6, z*6, 3)
    nass = np.abs(d)-breite(z)/2; ufer = ss(2.6, .2, nass+1.1*fbm(x*.35, z*.35, 4))*(D < 3); kies = np.maximum(ufer, np.maximum(t, .75*ss(.28, .5, fbm(x*.21+9, z*.21, 4))*(1-ss(0, 6, D)))); kies = np.maximum(kies*(1-.6*weg), 0)
    moos = np.clip(ss(-.18, .35, fbm(x*.33+30, z*.33, 5)+.25*ss(-8, 3, D))*(1-t), 0, 1)
    return y, kies, moos
def kachel(x0, z0, size, step, skirt=.6):
    n = int(round(size/step))+1; a = np.linspace(0, size, n); X, Z = np.meshgrid(x0+a, z0+a, indexing='ij'); e = min(step, .08); Y, so, mo = felder(X, Z)
    nx = -(felder(X+e, Z)[0]-felder(X-e, Z)[0])/(2*e); nz = -(felder(X, Z+e)[0]-felder(X, Z-e)[0])/(2*e); N = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    w = 3.; g = np.arange(-w, size+w+.1, .25); gx, gz = np.meshgrid(x0+g, z0+g, indexing='ij'); weit = map_coordinates(gaussian_filter(felder(gx, gz)[0], 4, mode='nearest'), [(X-x0+w)/.25, (Z-z0+w)/.25], order=1); hell = np.clip(1+(Y-weit)*.9, .4, 1)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3); c = np.stack([hell, so, mo, 0*so], -1).reshape(-1, 4); i = np.arange(n*n).reshape(n, n); q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]); ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]]); m = len(ring); s = p[ring]-[0, skirt, 0]; k = np.arange(m); k2 = (k+1) % m; o = n*n
    t = np.concatenate([t, np.stack([ring[k], ring[k2], o+k2], 1), np.stack([ring[k], o+k2, o+k], 1)]); return Part('boden', np.vstack([p, s]), np.vstack([N, N[ring]]), t, None, np.vstack([c, c[ring]]))
def boden():
    from concurrent.futures import ProcessPoolExecutor
    S = 10; J = []
    for i in range(-12, 12):
        for j in range(-12, 12):
            gx, gz = np.meshgrid(i*S+np.arange(1, 10, 2.), j*S+np.arange(1, 10, 2.)); D = abstand(gx, gz)[0].min(); J.append((float(i*S), float(j*S), S, .085 if D < 0 and j < 6 else .14 if D < 12 else .5))
    with ProcessPoolExecutor(4) as ex: V = list(ex.map(kachel, *zip(*J), chunksize=6))
    write(SPIEL+'models/klamm.skraw', V); print('Boden', sum(len(v.tris) for v in V), flush=True)
def hoehen():
    a = np.arange(-120, 120.01, .25); X, Z = np.meshgrid(a, a, indexing='ij'); Y = felder(X, Z)[0].astype('<f4'); open(SPIEL+'klamm.hgt', 'wb').write(struct.pack('<4sIff', b'SKHF', len(a), -120., .25)+Y.tobytes()); print('Höhen', Y.shape, Y.min(), Y.max(), flush=True)
def boden_y(x, z): return felder(np.asarray(x, float), np.asarray(z, float))[0]
def pfad():
    """Alte Steinplatten: unregelmäßige Vielecke, gekippt, abgetreten, manche fehlen"""
    r = np.random.default_rng(4); from scipy.spatial import Voronoi
    P = []; s = np.arange(-22, 74, .62)
    for k, z in enumerate(s):
        for u in np.arange(-1.55, 1.6, .74): P.append((u+(k % 2)*.33+r.uniform(-.2, .2), z+r.uniform(-.2, .2)))
    P = np.array(P); V = Voronoi(P); teile = []
    for i, (u, z) in enumerate(P):
        reg = V.regions[V.point_region[i]]
        if -1 in reg or len(reg) < 4: continue
        rand = abs(u)/1.6; weg = .10+.55*rand**3+.35*ss(.1, .4, fbm(np.array(u*.4), np.array(z*.25+3), 3))
        if r.random() < weg: continue
        q = V.vertices[reg]
        if np.abs(q-P[i]).max() > 1.3: continue
        c = q.mean(0); w = np.arctan2(q[:, 1]-c[1], q[:, 0]-c[0]); q = q[np.argsort(w)]
        # Umriss fein abtasten, Ecken rund, Kanten ausgebrochen
        L = np.vstack([q[j]+(q[(j+1) % len(q)]-q[j])*np.linspace(0, 1, 10, endpoint=False)[:, None] for j in range(len(q))]); L = np.stack([gaussian_filter(L[:, a], 1.6, mode='wrap') for a in (0, 1)], 1)-c
        m = len(L); L *= (.93+.05*fbm(L[:, 0]*5+i, L[:, 1]*5, 3))[:, None]; H = .16; ringe = [(1.0, -H), (1.0, -.035), (.975, -.010), (.93, 0.), (.72, .002), (.48, .003), (.24, .002)]; X = []
        for f, h in ringe: X.append(np.column_stack([L[:, 0]*f, np.full(m, h), L[:, 1]*f]))
        X.append([[0, .002, 0]]); X = np.vstack(X); ob = X[:, 1] > -.03; X[ob, 1] += .010*fbm(X[ob, 0]*4+i*3.1, X[ob, 2]*4, 4)-.012*ss(.35, 0, np.hypot(X[ob, 0], X[ob, 2]))
        T = []
        for a in range(len(ringe)-1):
            o, p = a*m, (a+1)*m; j = np.arange(m); j2 = (j+1) % m; T += [np.stack([o+j, p+j, p+j2], 1), np.stack([o+j, p+j2, o+j2], 1)]
        o = (len(ringe)-1)*m; j = np.arange(m); T.append(np.stack([o+j, np.full(m, len(X)-1), o+(j+1) % m], 1)); T = np.concatenate(T)
        kx, kz = r.normal(0, .035, 2); R = np.array([[1, -kx, 0], [kx, 1, -kz], [0, kz, 1]]); X = X@R.T; wx = c[0]+float(pfad_x(np.array(c[1]))); X = X+[wx, float(boden_y([wx], [c[1]])[0])+.045+r.normal(0, .014), c[1]]
        fn = np.cross(X[T[:, 1]]-X[T[:, 0]], X[T[:, 2]]-X[T[:, 0]]); N = np.zeros_like(X)
        for a in range(3): np.add.at(N, T[:, a], fn)
        if N[-1, 1] < 0: T = T[:, ::-1]; N = -N
        C = np.column_stack([np.where(ob, 1, .55), np.zeros(len(X)), np.full(len(X), r.random()), np.zeros(len(X))]); teile.append(Part('platte', X, N, T, None, C))
    write(SPIEL+'models/pfad.skraw', teile); print('Platten', len(teile), flush=True)
def gipfel():
    """Karstnadeln im Dunst hinter der Klamm"""
    r = np.random.default_rng(11); R = 100*np.exp(np.linspace(0, np.log(16), 520)); th = np.linspace(0, 2*np.pi, 2400, endpoint=False); RR, T = np.meshgrid(R, th, indexing='ij'); X, Z = RR*np.cos(T), RR*np.sin(T)
    K = []
    for _ in range(190):
        a, q = r.uniform(0, 2*np.pi), 170*np.exp(r.uniform(0, 1.9)); K.append((q*np.cos(a), q*np.sin(a), r.uniform(18, 46)*(q/260)**.55, r.uniform(75, 190)*(q/300)**.5))
    K += [(-62, -235, 26, 128), (48, -300, 34, 185), (-8, -420, 46, 240), (118, -250, 24, 118), (-150, -330, 40, 190), (160, -420, 44, 230)]
    def h(x, z):
        wx, wz = x+13*fbm(x*.013, z*.013, 4), z+13*fbm(x*.013+7, z*.013, 4); y = 18+14*fbm(x*.008, z*.008, 5)+ss(100, 125, np.hypot(x, z))*0
        for kx, kz, b, o in K:
            n = np.hypot(x-kx, z-kz) < b*2.4
            if not n.any(): continue
            d = np.hypot(wx[n]-kx, (wz[n]-kz)*1.1)/b; rau = fbm(x[n]*.05, z[n]*.05, 5, .55, True); k = np.clip(1.15-d+.16*rau, 0, 1); f = ss(0, .42, k)*(.80+.2*ss(.4, 1, k))+.06*np.sin(k*24)*ss(0, .3, k)*ss(.9, .5, k); y[n] = np.maximum(y[n], 14+o*f*(1+.10*rau))
        return y-26*ss(135, 100, np.hypot(x, z))
    Y = h(X, Z); e = np.maximum(RR*.0028, .35); nx = -(h(X+e, Z)-h(X-e, Z))/(2*e); nz = -(h(X, Z+e)-h(X, Z-e))/(2*e); n, m = X.shape; i = np.arange(n*m).reshape(n, m); a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)]); p = np.stack([X, Y, Z], -1).reshape(-1, 3); fn = np.cross(p[t[0, 1]]-p[t[0, 0]], p[t[0, 2]]-p[t[0, 0]]); t = t if fn[1] > 0 else t[:, ::-1]
    ny = 1/np.sqrt(1+nx**2+nz**2); gruen = ss(.34, .66, ny+.30*fbm(X*.05, Z*.05, 5)); ao = np.clip(.8+(Y-gaussian_filter(Y, (4, 6), mode=('nearest', 'wrap')))/RR*7, .4, 1); write(SPIEL+'models/gipfel.skraw', [Part('gipfel', p, np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3), t, None, np.stack([ao, 0*ao, .5+.5*fbm(X*.02, Z*.02, 3), gruen], -1).reshape(-1, 4))]); print('Gipfel', len(t), flush=True)
if __name__ == '__main__':
    A = sys.argv[1:] or ['hoehen', 'boden', 'pfad', 'gipfel', 'szene']
    if 'szene' in A:
        A.remove('szene'); import klamm_szene; klamm_szene.szene()
    for a in A: globals()[a]()
