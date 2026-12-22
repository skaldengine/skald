"""Die Höhle der Quelle: Fels, Boden, Arena, Drachengerippe, Bauten, Lichter. Die Szene selbst schreibt hoehle_szene.py.
python art/hoehle.py [huelle] [grund] [hoehen] [platten] [stein] [bau] [gerippe] [zier] [stoffe] [scans] [szene]      LAUT=1 rechnet auf allen freigegebenen Kernen"""
import os, sys, struct, json, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skraw import Part, write
from sdf import *
from sdf import mesh as netz
from hoehle_form import *
from scipy.ndimage import gaussian_filter, map_coordinates
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); SPIEL = ROOT+'/games/hoehle/'; M = SPIEL+'models/'
GROB = float(os.environ.get('GROB', 1))       # 2 = halbe Auflösung für den Rohbau
def farbe(ao, var=.5, maske=0., n=None): n = n or len(ao); return np.stack([np.broadcast_to(ao, n), np.zeros(n), np.broadcast_to(var, n), np.broadcast_to(maske, n)], -1).astype('f4')
# ---------------------------------------------------------------- Fels
def stuecke(T, m):
    """Teilen, bis ein Stück unter 13 200 Dreiecke und 8,6 m Radius hat: nur dann nimmt die Engine es unverändert als Strahlennetz (skald-asset/mesh.rs), sonst liegen falsche Schatten darauf"""
    if len(T) <= 13200 and np.linalg.norm(np.ptp(m, 0))/2 < 8.3: yield T; return
    a = np.ptp(m, 0).argmax(); k = m[:, a] < (m[:, a].min()+m[:, a].max())/2 if np.linalg.norm(np.ptp(m, 0))/2 >= 8.3 else m[:, a] < np.median(m[:, a]); yield from stuecke(T[k], m[k]); yield from stuecke(T[~k], m[~k])
def schreibe_stuecke(name, mat, netze):
    import glob
    for f in glob.glob(M+name+'*.skraw'): os.remove(f)
    nr = 0
    for P, N, T, c in netze:
        for t in stuecke(T, P[T].mean(1)): v, t = np.unique(t, return_inverse=True); write(M+f'{name}{nr:03d}.skraw', [Part(mat, P[v], N[v], t.reshape(-1, 3), None, c[v])]); nr += 1
    print(name, nr, 'Stücke', flush=True)
def huelle():
    """Fels in Stücken; dahinter liegt ein grober Mantel, der die Sonne von außen abhält"""
    def netze():
        for h, lo, hi in ((.30*GROB, (-60, -3.4, -68), (60, 70, 33.2)), (.17*GROB, (-22, -3.4, 32.2), (22, 18, 108))):
            P, N, T = netz(hohl, lo, hi, h, B=10, grow=2.6); N = -N; T = T[:, ::-1].copy(); m = P[T].mean(1); r = np.hypot(m[:, 0], m[:, 2]); weg = ((r < 20.6) & (m[:, 1] < .3)) | (m[:, 1] > 69) | (m[:, 2] > 107.3) | (m[:, 2] > 33) if lo[2] < 0 else (m[:, 2] > 107.3) | (m[:, 2] < 32.9); T = T[~weg]; v, T = np.unique(T, return_inverse=True); T = T.reshape(-1, 3); P, N = P[v], N[v]; ao = np.ones(len(P), F)
            for R in (.35, .9, 2.2): ao *= .5+.5*np.clip(-ev(hohl, P+N*R)/R, 0, 1)**.8
            # Maske: heller Kalksinter, wo Wasser läuft: in den Fahnen und an der Decke
            w = np.clip(st(.02, .30, noise(P, (.5, .05, .5), 3, .5, 7)+.25*noise(P, .09, 3, .5, 8))*st(1.5, 6, P[:, 1])+.35*st(-.2, -.8, N[:, 1])*st(8, 20, P[:, 1]), 0, 1); print('Hülle', len(P), len(T), flush=True); yield P, N, T, farbe(ao.clip(.18, 1), .5+.5*noise(P, .7, 2), w)
    schreibe_stuecke('hoehle_fels', 'hoehle_fels', netze())
    P, N, T = netz(lambda p: hohl(p)-2.6, (-62, -6, -70), (62, 72, 109), 1.1, B=10, grow=3); m = P[T].mean(1); T = T[(m[:, 1] < 70) & (m[:, 1] > -4)]; write(M+'hoehle_mantel.skraw', [Part('hoehle_fels', P, -N, T[:, ::-1], None, farbe(np.full(len(P), .3)))])
def grund():
    """Stollenboden aus feinem Gelände: Kies, Lehm, nasse Mulden"""
    s = .07*GROB; zs = np.arange(26.6, 104, s); u = np.arange(-1.25, 1.2501, s/3.2); Z, U = np.meshgrid(zs, u, indexing='ij'); X = weg_x(Z)+U*(weg_w(Z)+.9); Y = grundhoehe(X, Z); e = .05
    nx, nz = -(grundhoehe(X+e, Z)-grundhoehe(X-e, Z))/(2*e), -(grundhoehe(X, Z+e)-grundhoehe(X, Z-e))/(2*e); n, m = X.shape; i = np.arange(n*m).reshape(n, m); a, b, c, d = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel(); T = np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])
    kies = np.clip(st(-.1, .35, rn(X, Z, .5, 4, 3))+st(.55, 1, np.abs(U)), 0, 1); hell = np.clip(1+(Y-gaussian_filter(Y, 9/GROB))*2.5, .45, 1)*np.clip(1.25-.45*np.abs(U)**3, .5, 1); nass = st(.02, -.06, Y-weg_y(Z)); C = np.stack([hell, kies, nass, 0*X], -1).reshape(-1, 4)
    schreibe_stuecke('hoehle_grund', 'hoehle_grund', [(np.stack([X, Y, Z], -1).reshape(-1, 3), np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3), T, C)])
def grundhoehe(x, z): d = np.abs(x-weg_x(z))/weg_w(z); return weg_y(z)+.10*rn(x, z, .35, 3, 1)+.045*rn(x, z, 1.3, 3, 2)+.30*st(.62, 1.15, d)*(1+.6*rn(x, z, .6, 3, 6))-.03+.012*rn(x, z, 5., 3, 4)
def treppe_y(z): return np.clip(np.ceil((z-TREPPE[1])/(TREPPE[0]-TREPPE[1])*STUFEN), 0, STUFEN)*3/STUFEN
def gehhoehe(x, z):
    """Worauf Füße stehen"""
    r = np.hypot(x, z); y = np.where(z > 26.6, grundhoehe(x, z), boden(x, z)); y = np.where((z > TREPPE[1]-.4) & (z <= 26.6) & (np.abs(x) < 5), treppe_y(z)*.0+3*np.clip((z-TREPPE[1]+.15)/(TREPPE[0]-TREPPE[1]), 0, 1), y); return np.where(r < 20.9, 0, y)
def hoehen():
    a = np.arange(-112, 112.01, .25); X, Z = np.meshgrid(a, a, indexing='ij'); Y = gehhoehe(X, Z).astype('<f4'); open(SPIEL+'hoehle.hgt', 'wb').write(struct.pack('<4sIff', b'SKHF', len(a), -112., .25)+Y.tobytes()); r = np.hypot(X, Z); print('Höhen', Y.shape, 'Arena', Y[r < 20].min(), Y[r < 20].max(), flush=True)
# ---------------------------------------------------------------- Arena
KP = 90
def drachenkopf(_m=[]):
    """Zeichnung des Kopfes, 12 × 5 m, 90 Punkte je Meter: Höhe, eingeritzte Linien, Umriss"""
    if _m: return _m[0]
    from PIL import Image, ImageDraw; from scipy.ndimage import distance_transform_edt; from scipy.interpolate import splprep, splev
    def kurve(P, zu=False, n=160): P = np.array(P+[P[0]] if zu else P, float); t, _ = splprep(P.T, s=0, per=zu, k=min(3, len(P)-1)); return np.stack(splev(np.linspace(0, 1, n), t), 1)
    px = lambda P: [((x+2)*KP, (2.55-y)*KP) for x, y in P]; G = (12*KP, int(5.1*KP)); H = np.zeros(G[::-1]); L = np.ones(G[::-1]); B = np.zeros(G[::-1])
    def flaeche(P, hoch, weich, luecke=.05):
        nonlocal H, L, B
        b = Image.new('L', G); ImageDraw.Draw(b).polygon(px(P), fill=255); m = np.asarray(b) > 0; e = distance_transform_edt(m)/KP; aussen = distance_transform_edt(~m)/KP; L = np.where(~m & (aussen < luecke), 0, L); H = np.where(m, hoch*np.sqrt(np.clip(1-(1-np.clip(e/weich, 0, 1))**2, 0, 1)), H*(aussen > luecke*.8)); L = np.where(m, 1, L); B = np.where(m | (aussen < luecke), 1, B)
    def strang(P, b0, b1, hoch):
        C = kurve(P); t = np.linspace(0, 1, len(C)); d = np.gradient(C, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True); n = np.stack([-d[:, 1], d[:, 0]], 1); w = (b0+(b1-b0)*t)*np.minimum(1, .25+t*4)*(1-t**6); flaeche(np.vstack([C+n*w[:, None], (C-n*w[:, None])[::-1]]), hoch, max(b0*.8, .05), .045)
    def ritz(P, b=.05): nonlocal L, H; k = Image.new('L', G); ImageDraw.Draw(k).line(px(kurve(P)), fill=255, width=int(b*KP)); m = np.asarray(k) > 0; L[m] = 0; H[m] *= .4
    # Mähne: Flammensträhnen hinter dem Kiefer, von hinten nach vorn übereinander
    for i, (y0, y1, x1) in enumerate(((-1.35, -2.25, 8.2), (-1.0, -1.85, 9.2), (1.0, 1.75, 9.4), (.75, 1.2, 9.0), (-.65, -1.25, 8.9), (.45, .62, 8.7), (-.3, -.55, 8.7), (.1, .05, 8.4))): strang([(5.3, y0), (6.4, y0*1.25), (7.5, y1+.18*(-1)**i), (x1, y1)], .30, .03, .5)
    # Hörner mit Sprossen, Ohr
    strang([(5.2, 1.25), (6.2, 1.95), (7.4, 1.9), (8.9, 2.32)], .19, .03, .7); strang([(6.5, 1.98), (7.0, 2.25), (7.7, 2.36)], .11, .02, .65); strang([(4.9, 1.3), (5.5, 1.85), (6.0, 2.36)], .13, .02, .65); strang([(5.6, .75), (6.2, 1.15), (6.9, 1.2)], .20, .02, .7)
    # Unterkiefer, Zunge, Oberkopf
    flaeche(kurve([(4.9, -.25), (4.1, -.52), (3.0, -.92), (2.0, -1.12), (1.35, -.86), (1.12, -1.05), (1.5, -1.48), (2.8, -1.62), (4.3, -1.42), (5.6, -1.15), (6.0, -.5)], True), .75, .35); strang([(4.2, -.42), (3.0, -.62), (1.9, -.55), (.9, -.75), (.4, -.45)], .13, .02, .5)
    for x, y in ((1.75, -1.0), (2.25, -1.02), (2.75, -.93), (3.25, -.78)): flaeche([(x-.13, y-.08), (x+.13, y-.06), (x-.04, y+.40)], .8, .08, .03)
    flaeche(kurve([(7.0, .35), (5.9, 1.25), (4.95, 1.55), (4.3, 1.28), (3.5, .92), (2.6, .88), (1.75, 1.22), (1.15, 1.12), (.85, .72), (1.05, .36), (1.8, .30), (2.9, .12), (3.9, -.10), (4.7, -.45), (5.6, -1.0), (6.6, -1.35), (7.2, -.6)], True, 240), .95, .55)
    for x, y, l in ((1.3, .36, .62), (1.8, .32, .40), (2.25, .24, .42), (2.7, .17, .36), (3.15, .07, .32), (3.55, 0, .26)): flaeche([(x-.14, y+.05), (x+.13, y+.02), (x-.02, y-l)], .8, .08, .03)
    # Einschnitte: Nüster, Auge, Braue, Wange, Schnauzenfalten
    t = np.linspace(0, 2*np.pi, 40); ritz([(1.15, .84), (1.35, .98), (1.62, .90), (1.55, .74)], .07); ritz([(3.95, .72), (4.35, .98), (4.85, .92), (5.1, .66), (4.6, .56), (3.95, .72)], .06); flaeche(np.stack([4.5+.15*np.cos(t), .77+.13*np.sin(t)], 1), 1.1, .1, .02); ritz([(3.6, .80), (4.2, 1.18), (4.9, 1.22), (5.5, .92)], .06); ritz([(5.2, .35), (5.6, -.1), (5.4, -.6)], .06); ritz([(5.8, .55), (6.2, -.05), (6.1, -.75)], .06); ritz([(4.9, -.02), (4.0, .22), (3.0, .42), (2.0, .60)], .05)
    for x in (2.2, 2.6, 3.0): ritz([(x, .84), (x+.12, .68), (x+.05, .56)], .045)
    # Barteln
    strang([(1.35, .55), (.5, 1.1), (-.1, 2.0), (-1.2, 2.1), (-1.7, 1.6)], .075, .02, .7); strang([(1.6, -1.4), (1.0, -1.9), (0, -1.9), (-.9, -2.25)], .065, .02, .6)
    _m.append((H, L, B)); return _m[0]
def ring_relief(x, z, linien=False):
    """Gemeißelter Drache, der sich zwischen 9.6 und 15 m um die Arena legt und in den eigenen Schwanz beißt. Höhe 0…1"""
    r = np.hypot(x, z); a = (np.arctan2(z, x)+np.pi/2) % (2*np.pi); k = a/(2*np.pi)                     # 0 = hinten beim Wächter, dort liegt der Kopf
    mitte = 12.25+.75*np.sin(a*9)*np.clip(np.minimum(k*9, (1-k)*7), 0, 1); b = np.interp(k, [0, .035, .075, .11, .35, .7, .93, 1], [.2, 1.05, 1.30, .95, 1.15, .95, .45, .08]); d = (r-mitte)/b; h = np.sqrt(np.clip(1-d*d, 0, 1))*.8
    # Schuppen und Bauchplatten
    s = a*12.25; sch = lambda f, q: np.abs(((s*f+q) % 1)-.5)*2; zeile = np.floor((d+1)*3.5); sp = (s*2.1+.5*(zeile % 2)) % 1; dy = ((d+1)*3.5) % 1; schuppe = np.clip(1-np.hypot((sp-.5)*1.7, dy-.95), 0, 1); koerper = (np.abs(d) < 1)*(k > .085); h = h+koerper*(.20*st(.1, .55, schuppe)*(d > -.45)-.16*(sch(1.6, 0) < .16)*(d <= -.45))
    # Rückenkamm außen: Zacken; Wolkenbänder daneben
    kam = 1-np.abs((r-mitte-b*1.22)/(.30*b)); za = np.abs(((s*1.3) % 1)-.5)*2; h = np.maximum(h, np.where((k > .09) & (k < .97), np.clip(kam-za*.7, 0, 1)*.6, 0))
    # Beine mit Krallen an vier Stellen
    for q in (.16, .30, .62, .78):
        for j in (-1, 1):
            da = (k-q)*2*np.pi*12.25; t = (r-mitte)*j; bein = np.hypot(da-.8*np.sin(t*1.2), 0*t)-.30*np.clip(1.6-t*.35, .4, 2); h = np.maximum(h, np.where((t > .5) & (t < 2.0), np.sqrt(np.clip(-bein/.35, 0, 1))*.6, 0))
            for w in (-.45, -.15, .15, .45): cx = .8*np.sin(2.4)+w*(t-1.4)*1.3; h = np.maximum(h, np.where((t > 1.8) & (t < 2.55), np.sqrt(np.clip(1-np.abs(da-cx)/.12, 0, 1))*.55*(2.7-t), 0))
    # Kopf: gezeichnet, siehe drachenkopf()
    da = a*12.25; da = np.where(da > 60, da-2*np.pi*12.25, da); H, L, B = drachenkopf(); q = np.stack([(da.ravel()+2)*KP, (2.55-(r.ravel()-12.25))*KP]); hk, lk, bk = (map_coordinates(m, q[::-1], order=1, mode='constant').reshape(h.shape) for m in (H, L, B)); im_kopf = bk > .5; h = np.where((da > -2) & (da < 7.3) & (h < .81), np.where(da < 6.6, 0, h), h); h = np.maximum(h, hk); linie = np.where(im_kopf, lk, np.where(koerper, np.where(d > -.45, st(.03, .13, schuppe), st(.10, .22, sch(1.6, 0))), 1))
    # Rahmen: zwei Bänder mit Perlen und Mäander
    for R in (9.55, 15.05): h = np.maximum(h, .55*st(.24, .16, np.abs(r-R))); h = np.maximum(h, .8*np.sqrt(np.clip(1-(np.hypot(r-R-.0, (((a*R*1.6) % 1)-.5)/1.6)/.17)**2, 0, 1)))
    # Wolken im Grund
    g = np.sin(a*36+3*np.sin(r*2.1))*np.sin(r*4.6+2*np.sin(a*18)); wolke = .28*st(.35, .6, np.abs(np.sin(6*g)))*st(.25, .5, g); im = (r > 9.9) & (r < 14.75); h = np.where(im, np.maximum(h, wolke*(h < .05)), h*((r > 9.2) & (r < 15.4))); return (h, np.where((r > 9.75) & (r < 14.85), linie, 1)) if linien else h
def siegel(x, z):
    """Mitte: Siegel der Quelle, acht Blütenblätter um einen Wirbel"""
    r = np.hypot(x, z); a = np.arctan2(z, x); bl = np.cos(a*4)**2; h = .7*st(.0, .25, 2.55*(.55+.45*np.abs(np.cos(a*4)))**.8-r)*st(.9, 1.05, r); h -= .5*st(.10, .03, np.abs(np.sin(a*4))*r)*(r > 1)*(r < 2.5); sp = np.sin(a*3-r*7); h = np.where(r < .95, .6*st(-.2, .4, sp), h); h = np.maximum(h, .7*st(.13, .06, np.abs(r-2.85))); return h*(r < 3.1)
def platten():
    """Große Steinplatten in Ringen, jede ein eigener Block mit Fase, viele gesprungen, gekippt, ausgetreten"""
    r_ = np.random.default_rng(11); teile = []; RINGE = [(0, 3.15, 1, .0), (3.15, 5.4, 9, .25), (5.4, 7.5, 13, .05), (7.5, 9.3, 17, .3), (9.3, 12.2, 19, .1), (12.2, 15.3, 24, .4), (15.3, 17.7, 27, .2), (17.7, 19.5, 33, .6), (19.5, 20.95, 40, .35)]
    puh = lambda x, z: .55*rn(x, z, .16, 3, 2)+.45*rn(x, z, .7, 3, 3)
    def platte(a0, a1, r0, r1, j0, j1, dy, kx, kz, var):
        """a = Winkel, j = Zickzack der Bruchkante links und rechts"""
        fein = (r1 > 9.2 and r0 < 15.4) or r0 < 1; s = (.042 if fein else .13)*GROB; rm = (r0+r1)/2; nu = max(int(np.ceil((a1-a0)*rm/s)), 6); nv = max(int(np.ceil((r1-r0)/s)), 5); fug = .011
        def achse(n, w): e = np.array([0, .010, .028, .06])/w; i = np.linspace(.10/w, 1-.10/w, n); return np.r_[e, i, 1-e[::-1]], np.r_[-.034, -.012, -.003, 0, np.zeros(n), 0, -.003, -.012, -.034]
        u, fu = achse(nu, (a1-a0)*rm); v, fv = achse(nv, r1-r0); Uu, Vv = np.meshgrid(u, v, indexing='ij'); R = r0+fug+(r1-r0-2*fug)*Vv; l = a0+j0(R)+fug/R; q = a1+j1(R)-fug/R; A = l+(q-l)*Uu
        R = R+.012*np.sin(A*rm*2.3+var*20); X, Z_ = R*np.cos(A), R*np.sin(A); fase = np.minimum(fu[:, None], fv[None])*(1+1.6*np.clip(rn(X, Z_, 2.2, 3, 8), -.4, 1)); re, li = ring_relief(X, Z_, True) if fein and r0 > 1 else (siegel(X, Z_), 1) if r0 < 1 else (0*X, 1)
        ab = np.clip(.62+.55*rn(X, Z_, .45, 4, 12), .18, 1); Y = fase+dy+kx*(X-rm*np.cos((a0+a1)/2))+kz*(Z_-rm*np.sin((a0+a1)/2))+.052*re*ab-.022*(fein and r0 > 1)+.006*rn(X, Z_, 1.1, 4, 4)+.003*rn(X, Z_, 6, 3, 5)-.014*st(.05, .4, puh(X, Z_)); Y = np.clip(Y, -.05, .038)
        n, m = X.shape; P = np.stack([X, Y, Z_], -1); du = np.gradient(P, axis=0); dv = np.gradient(P, axis=1); N = np.cross(dv, du); N *= np.sign(N[..., 1:2]+1e-9); N /= np.linalg.norm(N, axis=-1, keepdims=True).clip(1e-9)
        i = np.arange(n*m).reshape(n, m); a, b, c, d = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel(); T = np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)]); fn = np.cross(P.reshape(-1, 3)[T[:, 1]]-P.reshape(-1, 3)[T[:, 0]], P.reshape(-1, 3)[T[:, 2]]-P.reshape(-1, 3)[T[:, 0]]); T = T if fn[:, 1].sum() > 0 else T[:, ::-1]
        # Pfützen stehen in Senken, das Relief ragt heraus; Ruß und Schmutz im Grund des Reliefs
        nass = np.clip(np.maximum(st(.0, .28, puh(X, Z_)-.10*re), 0), 0, 1); ao = np.clip(.62+.38*st(-.03, -.002, fase), .3, 1)*np.clip(.34+.75*np.clip(re*(.4+.6*ab)*1.9, 0, 1) if fein else 1, 0, 1); C = np.stack([ao, 0*X, np.full(X.shape, var), nass], -1).reshape(-1, 4); P = P.reshape(-1, 3); N = N.reshape(-1, 3)
        if fein: C.reshape(X.shape+(4,))[..., 3] = np.clip(st(.14, .24, re)*li*st(-.95, -.70, rn(X, Z_, .55, 4, 12)+.6*rn(X, Z_, 2.6, 3, 15)), 0, 1)       # eingelegte Bronze, stellenweise herausgebrochen
        ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]]); k = len(ring); o = len(P); U_ = P[ring]*[1, 0, 1]+[0, -.16, 0]; j = np.arange(k); jj = (j+1) % k; S = np.concatenate([np.stack([ring[j], ring[jj], o+jj], 1), np.stack([ring[j], o+jj, o+j], 1)]); mi = P.mean(0); nn = (P[ring]-mi)*[1, 0, 1]; nn /= np.linalg.norm(nn, axis=1, keepdims=True); fn = np.cross(P[S[0, 1]]-P[S[0, 0]], U_[S[0, 2]-o]-P[S[0, 0]]); S = S if fn@nn[0] > 0 else S[:, ::-1]
        # Seiten bekommen eigene Punkte, damit die Kante hart bleibt
        P2 = np.vstack([P, U_, P[ring]]); S = np.where(S < o, 0, S); S = np.concatenate([np.stack([o+k+j, o+k+jj, o+jj], 1), np.stack([o+k+j, o+jj, o+j], 1)]); fn = np.cross(P2[S[0, 1]]-P2[S[0, 0]], P2[S[0, 2]]-P2[S[0, 0]]); S = S if fn@nn[0] > 0 else S[:, ::-1]
        teile.append(Part('hoehle_platte_ring' if fein else 'hoehle_platte', P2, np.vstack([N, nn, nn]), np.concatenate([T, S]), None, np.vstack([C, np.tile([.25, 0, var, 0], (k, 1)), np.tile([.45, 0, var, 0], (k, 1))])))
    null = lambda R: 0*R
    for r0, r1, n, o in RINGE:
        if n == 1: platte(0, 2*np.pi-1e-4, .02, r1, null, null, 0, 0, 0, .5); continue
        g = o+np.arange(n+1)*2*np.pi/n; g[1:-1] += r_.uniform(-.13, .13, n-1)*2*np.pi/n
        for i in range(n):
            a0, a1 = g[i], g[i+1]; var = r_.random(); stueck = [(a0, a1, null, null)]
            if r_.random() < .38:        # Sprung quer durch die Platte
                ph = r_.uniform(0, 6, 3); m = a0+(a1-a0)*r_.uniform(.3, .7); rm = (r0+r1)/2; zz = lambda R, ph=ph, rm=rm, sl=r_.uniform(-.5, .5): (sl*(R-rm)+.10*np.sin(R*5+ph[0])+.05*np.sin(R*13+ph[1])+.022*np.sin(R*37+ph[2]))/rm; stueck = [(a0, m, null, zz), (m, a1, zz, null)]
            for b0, b1, j0, j1 in stueck:
                if r1 > 17.8 and r_.random() < .05: continue
                platte(b0, b1, r0, r1, j0, j1, r_.normal(0, .006), *r_.normal(0, .0035, 2), np.clip(var+r_.normal(0, .08), 0, 1))
    print('Platten', len(teile), sum(len(t.pos) for t in teile), flush=True); 
    for name, mat in (('hoehle_arena', 'hoehle_platte'), ('hoehle_ring', 'hoehle_platte_ring')):
        T_ = [t for t in teile if t.mat == mat]; o = np.cumsum([0]+[len(t.pos) for t in T_]); schreibe_stuecke(name, mat, [(np.vstack([t.pos for t in T_]), np.vstack([t.nrm for t in T_]), np.vstack([t.tris+a for t, a in zip(T_, o)]), np.vstack([t.col for t in T_]))])
if __name__ == '__main__':
    A = sys.argv[1:] or ['scans', 'hoehen', 'huelle', 'grund', 'platten', 'stein', 'bau', 'gerippe', 'koepfe', 'zier', 'szene', 'stoffe']
    import hoehle_dinge as D
    for a in A:
        if a == 'szene': import hoehle_szene; hoehle_szene.szene()
        else: (globals().get(a) or getattr(D, a))()
