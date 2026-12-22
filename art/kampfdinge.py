"""Dinge für den Kampf: Glefe (Platzhalter), Arenaboden, Höhlenschale, Risse, Runenkreis.
python art/kampfdinge.py [glefe boden hoehle riss spalt runen]   schreibt nach games/kampf/models"""
import os, sys
from sdf import *
import skraw
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'games', 'kampf', 'models', '')
R = np.random.RandomState(7)

def farbe(P, ao=1., var=None, maske=0.):
    C = np.zeros((len(P), 4), F); C[:, 0] = ao; C[:, 2] = .45+.35*noise(P, 7, 2, seed=3) if var is None else var; C[:, 3] = maske; return C.clip(0, 1)
def teil(f, lo, hi, h, mat, maske=0.): P, N, T = mesh(f, lo, hi, h); return skraw.Part(mat, P, N, T, None, farbe(P, maske=maske))
def flach(P, T, mat, col=None):
    """offenes, flaches Netz mit Normale nach oben"""
    P = np.asarray(P, F); T = np.asarray(T, np.uint32); n = np.cross(P[T[:, 1]]-P[T[:, 0]], P[T[:, 2]]-P[T[:, 0]])[:, 1]; T = np.where((n < 0)[:, None], T[:, ::-1], T); return skraw.Part(mat, P, np.tile(V(0, 1, 0), (len(P), 1)), T, None, farbe(P) if col is None else col)

def glefe():
    # Griff bei 0, Fuß bei -0.55, Spitze bei 1.20; Schneide nach +z
    x = np.linspace(.60, 1.20, 25); u = (x-.6)/.6; zc = -.055+.16*u**1.7-.02*np.sin(u*3.1); br = .070*(1-u**2.4)**.7*(1+.35*np.exp(-((u-.22)/.16)**2))+.003
    def blatt(p):
        k = np.clip((p[:, 0]-.6)/.6, 0, 1); c = np.interp(p[:, 0], x, zc).astype(F); b = np.interp(p[:, 0], x, br).astype(F); z = (p[:, 2]-c)/b; zahn = .012*np.abs(np.sin(p[:, 0]*62))*np.exp(-((z+1.)/.35)**2)*(k < .75)
        dick = .0135*(1-k*.75)*np.clip(1-np.maximum(z, 0)**1.6, .02, 1)
        return smax(smax(np.abs(p[:, 1])-dick, (np.abs(z)-1)*b*.7-zahn, .003), np.maximum(.58-p[:, 0], p[:, 0]-1.20), .004)+noise(p, 40, 3)*.0012
    schaft = lambda p: cone(p, (-.50, 0, 0), (.62, 0, 0), .0165, .0150)+.0012*np.sin(p[:, 0]*180+np.arctan2(p[:, 1], p[:, 2])*2)*((p[:, 0] > -.42) & (p[:, 0] < .30))
    def bronze(p):
        d = cone(p, (.50, 0, 0), (.66, 0, .0), .024, .030)
        for a in (.50, .545, .60, .655, -.46, -.40, .33): d = np.minimum(d, torus(p, (a, 0, 0), .020, .0065, rot('z', 90)))
        d = np.minimum(d, cone(p, (-.46, 0, 0), (-.55, 0, 0), .026, .006)); return smin(d, ell(p, (.60, 0, -.055), (.045, .014, .035)), .012)+noise(p, 60, 2)*.0008
    skraw.write(OUT+'glefe.skraw', [teil(blatt, (.56, -.05, -.18), (1.22, .05, .22), .0032, 'g_kiefer'), teil(schaft, (-.53, -.03, -.03), (.64, .03, .03), .0030, 'g_schaft'), teil(bronze, (-.57, -.06, -.11), (.69, .06, .06), .0030, 'g_bronze')])

def boden():
    # Platten in Ringen, Fugen 1–3 cm tief, Kanten leicht verworfen, innerhalb ±1.5 cm
    n = 520; r = np.concatenate([np.linspace(.02, 22, n), np.linspace(22.2, 46, 60)]); m = 1100; a = np.linspace(0, 2*np.pi, m, endpoint=False); G, A = np.meshgrid(r, a, indexing='ij'); g, w = G.ravel().astype(F), A.ravel().astype(F)
    P = np.stack([np.sin(w)*g, 0*g, np.cos(w)*g], 1).astype(F); q = P*V(1, 0, 1); gw = g+noise(q, .7, 2, seed=1)*.05
    kr = np.array([0, 1.4, 2.6, 4.1, 5.8, 7.6, 9.5, 11.5, 13.6, 15.8, 18.1, 20.5, 60]); i = np.searchsorted(kr, gw, 'right')-1; i = i.clip(0, 11); zahl = np.array([1, 8, 12, 16, 22, 28, 34, 40, 46, 52, 60, 66]); vers = R.uniform(0, 6, 12)
    t = (w+vers[i]+noise(q, .9, 2, seed=5)*.03/np.maximum(g, 1)*3)/(2*np.pi)*zahl[i]; s = np.floor(t); ft = np.abs(t-s-.5)*2; bw = 2*np.pi*np.maximum(g, .3)/zahl[i]; dq = (1-ft)*.5*bw; dr = np.minimum(gw-kr[i], kr[(i+1).clip(0, 12)]-gw); d = np.minimum(np.where(zahl[i] > 1, dq, 9), np.where(i == 0, kr[1]-gw, dr)); d = d+noise(q, 9, 3, seed=8)*.012
    h_ = np.sin(i*12.9898+(s % zahl[i])*78.233)*43758.5453; h_ = h_-np.floor(h_); y = -.026*(1-st(.0, .045, d))+(h_-.5)*.014+noise(q, 3.1, 3, seed=2)*.004+noise(q, 24, 2, seed=4)*.0012
    # Rinne in der Mitte und bei r = 17 ein Runenband
    band = np.exp(-((g-16.95)/.05)**2)+np.exp(-((g-.95)/.03)**2); y = y-.012*band; y = np.where(g > 22, noise(q, .25, 4, seed=11)*.5*st(22, 30, g)+.02*g*st(24, 40, g), y); P[:, 1] = y
    idx = np.arange(len(r)*m).reshape(len(r), m); a_, b_ = idx[:-1], idx[1:]; an, bn = np.roll(a_, -1, 1), np.roll(b_, -1, 1); T = np.concatenate([np.stack([a_, b_, bn], -1).reshape(-1, 3), np.stack([a_, bn, an], -1).reshape(-1, 3)])
    Y = P.reshape(len(r), m, 3); du = np.gradient(Y, axis=0); dv = np.roll(Y, -1, 1)-np.roll(Y, 1, 1); N = np.cross(dv, du).reshape(-1, 3); N = N*np.sign(N[:, 1:2]); N /= ln(N)[:, None].clip(1e-9)
    C = farbe(P, ao=.45+.55*st(-.02, .004, y), var=np.clip(.25+.5*h_+.2*noise(q, 2, 3), 0, 1)); C[:, 3] = np.clip(.75*(1-st(.0, .10, d))+.6*st(.1, .6, noise(q, .35, 3, seed=21)), 0, 1)*(g < 40); keep = N[T].mean(1)[:, 1] > .1
    T = T.astype(np.uint32); c = np.cross(P[T[:, 1]]-P[T[:, 0]], P[T[:, 2]]-P[T[:, 0]])[:, 1] < 0; T[c] = T[c][:, ::-1]; skraw.write(OUT+'kampfboden.skraw', [skraw.Part('stone', P, N.astype(F), T, None, C)])

def hoehle():
    # Schale mit Öffnung oben, von innen gesehen
    n, m = 300, 720; v = np.linspace(-.12, .985, n); a = np.linspace(0, 2*np.pi, m, endpoint=False); G, A = np.meshgrid(v, a, indexing='ij'); v, w = G.ravel(), A.ravel(); c = np.cos(v*np.pi/2); d = np.stack([np.sin(w)*c, np.sin(v*np.pi/2)*1.28, np.cos(w)*c], 1).astype(F)
    rad = 40+7*noise(d, 1.6, 3, seed=5)+3.2*np.abs(noise(d*V(1, .35, 1), 4.2, 4, seed=6))*2+1.1*noise(d, 13, 4, seed=7); P = (d*rad[:, None]).astype(F); P[:, 1] -= 1.; o = ln(P[:, [0, 2]]) > 8.5+1.6*noise(d, 5, 3, seed=9)
    idx = np.arange(n*m).reshape(n, m); a_, b_ = idx[:-1], idx[1:]; an, bn = np.roll(a_, -1, 1), np.roll(b_, -1, 1); T = np.concatenate([np.stack([a_, bn, b_], -1).reshape(-1, 3), np.stack([a_, an, bn], -1).reshape(-1, 3)]); T = T[(o[T].all(1)) | (P[T].mean(1)[:, 1] < 25)].astype(np.uint32)
    f = np.cross(P[T[:, 1]]-P[T[:, 0]], P[T[:, 2]]-P[T[:, 0]]); k = (f*(P[T].mean(1)-V(0, 12, 0))).sum(1) > 0; T[k] = T[k][:, ::-1]; f[k] *= -1; N = np.zeros_like(P)
    for j in range(3): np.add.at(N, T[:, j], f)
    N /= ln(N)[:, None].clip(1e-9); u, i = np.unique(T, return_inverse=True); C = farbe(P, ao=np.clip(.75+.25*noise(d, 6, 2), .3, 1)); C[:, 3] = .5*st(.2, .7, N[:, 1]); skraw.write(OUT+'kampfhoehle.skraw', [skraw.Part('fels', P[u], N[u], i.reshape(-1, 3), None, C[u])])

def strahl(p0, ri, L, b0, r, k=26):
    """gezackter Riss als schmales Band"""
    p = np.array(p0, F); w = ri; Q = []
    for i in range(k+1): Q.append(p.copy()); w += r.normal(0, .34)+.12*(ri-w); p = p+V(np.sin(w), 0, np.cos(w))*L/k
    Q = np.array(Q); t = np.gradient(Q, axis=0); s = np.stack([t[:, 2], 0*t[:, 0], -t[:, 0]], 1); s /= ln(s)[:, None].clip(1e-6); u = np.linspace(0, 1, k+1); b = b0*(1-u)**.8*(1+.5*r.uniform(-1, 1, k+1))+.002
    P = np.concatenate([Q-s*b[:, None], Q+s*b[:, None]]); i = np.arange(k); T = np.concatenate([np.stack([i, i+1, i+k+2], 1), np.stack([i, i+k+2, i+k+1], 1)]); return P, T, Q
def band(L, name, mat='glutriss'):
    P = []; T = []; o = 0
    for p, t in L: P.append(p); T.append(t+o); o += len(p)
    P = np.concatenate(P); P[:, 1] += .012; skraw.write(OUT+name+'.skraw', [flach(P, np.concatenate(T), mat)])
def riss():
    # Einschlag: Radius 1, sternförmig verzweigt
    r = np.random.RandomState(3); L = []
    for i in range(11):
        a = i/11*2*np.pi+r.normal(0, .15); p, t, q = strahl((np.sin(a)*.06, 0, np.cos(a)*.06), a, r.uniform(.6, 1.05), .024, r); L.append((p, t))
        for k in (8, 15): s = r.choice((-1, 1)); p, t, _ = strahl(q[k], a+s*r.uniform(.5, 1.), r.uniform(.2, .42), .011, r, 12); L.append((p, t))
    band(L, 'riss')
def spalt():
    # langer Riss nach vorn (-z), 1 m lang: im Spiel aneinandergesetzt
    r = np.random.RandomState(5); L = []; n = 40; z = -np.linspace(0, 1, n); x = np.cumsum(r.normal(0, .016, n)); x = x-np.linspace(0, x[-1], n); b = .030*(1+.6*r.uniform(-1, 1, n)); P = np.concatenate([np.stack([x-b, 0*x, z], 1), np.stack([x+b, 0*x, z], 1)]); i = np.arange(n-1); T = np.concatenate([np.stack([i, i+1, i+n+1], 1), np.stack([i, i+n+1, i+n], 1)]); L.append((P.astype(F), T))
    for k in range(3, 38, 5): s = r.choice((-1, 1)); p, t, _ = strahl((x[k], 0, z[k]), np.pi+s*r.uniform(.6, 1.2), r.uniform(.18, .5), .012, r, 14); L.append((p, t))
    band(L, 'spalt')
def runen():
    # Bannkreis, Radius 1: zwei Ringe, Zeichen dazwischen
    r = np.random.RandomState(9); L = []
    def bogen(ra, b, a0, a1, k): a = np.linspace(a0, a1, k+1); d = np.stack([np.sin(a), 0*a, np.cos(a)], 1); P = np.concatenate([d*(ra-b), d*(ra+b)]); i = np.arange(k); L.append((P.astype(F), np.concatenate([np.stack([i, i+1, i+k+2], 1), np.stack([i, i+k+2, i+k+1], 1)])))
    bogen(.985, .010, 0, 2*np.pi, 260); bogen(.80, .005, 0, 2*np.pi, 220); bogen(.76, .002, 0, 2*np.pi, 220)
    for i in range(24):
        a = i/24*2*np.pi
        for k in range(r.randint(2, 5)): ra = r.uniform(.83, .95); s = r.uniform(.02, .06); q = r.uniform(-.06, .06); bogen(ra, .0045, a+q-s, a+q+s, 6)
        q = r.uniform(-.03, .03); d = V(np.sin(a+q), 0, np.cos(a+q)); n = V(d[2], 0, -d[0])*.004; L.append((np.array([d*.83-n, d*.95-n, d*.83+n, d*.95+n], F), np.array([[0, 1, 3], [0, 3, 2]])))
    band(L, 'runen')
def feuerbogen():
    # Fliegende Sichel, 3,6 m breit, Spitze voran nach -z: drei gegeneinander gekippte Blätter mit zerrissener Hinterkante
    r = np.random.RandomState(4); L = []; n = 56; u = np.linspace(-1, 1, n)
    for kipp, tief, b in ((.15, .20, 1.), (.9, .15, .8), (-.6, .12, .75)):
        dick = tief*(1-np.abs(u)**2.2)*(1+.30*r.uniform(-1, 1, n)*(1-np.abs(u)))+.004; vorn = np.stack([u*1.8, u*.22, u*u*.85], 1)
        hinten = vorn+np.stack([-u*.10*dick, np.sin(kipp)*dick, np.cos(kipp)*dick], 1); i = np.arange(n-1)
        L.append((np.concatenate([vorn, hinten]).astype(F), np.concatenate([np.stack([i, i+1, i+n+1], 1), np.stack([i, i+n+1, i+n], 1)])))
    band(L, 'feuerbogen')
if __name__ == '__main__':
    for n in sys.argv[1:] or ['glefe', 'boden', 'hoehle', 'riss', 'spalt', 'runen', 'feuerbogen']: globals()[n]()
