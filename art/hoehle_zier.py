"""Zierrat und Lichter der Höhle aus einfachen Netzen: Lampen, Glocke, Ketten, Banner, Gebetsfahnen, Kristalle, Pilze. Aufruf über art/hoehle.py zier"""
import os, numpy as np
from skraw import Part, write
from sdf import noise, st
M = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/games/hoehle/models/'
def gitter(n, m, zu=False):
    """Dreiecke eines Gitters n × m, zu = zweite Richtung geschlossen"""
    i = np.arange(n*m).reshape(n, m); j = np.roll(i, -1, 1) if zu else i[:, 1:]; i = i if zu else i[:, :-1]; a, b, c, d = i[:-1].ravel(), i[1:].ravel(), j[1:].ravel(), j[:-1].ravel(); return np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])
def richtig(P, N, T):
    """Umlaufsinn nach den Normalen ausrichten"""
    f = np.cross(P[T[:, 1]]-P[T[:, 0]], P[T[:, 2]]-P[T[:, 0]]); s = (f*N[T[:, 0]]).sum(1) < 0; T = T.copy(); T[s] = T[s][:, ::-1]; return T[np.linalg.norm(f, axis=1) > 1e-12]
def drehkoerper(prof, n=24, mat='hoehle_eisen', mitte=(0, 0, 0), var=.5, maske=0.):
    """prof = [(r, y)…], außen in Laufrichtung links"""
    p = np.array(prof, float); a = np.arange(n+1)*2*np.pi/n; X = np.stack([p[:, None, 0]*np.cos(a), np.repeat(p[:, 1:], n+1, 1), p[:, None, 0]*np.sin(a)], -1); d = np.gradient(p, axis=0); nn = np.stack([d[:, 1], -d[:, 0]], 1); nn /= np.linalg.norm(nn, axis=1, keepdims=True).clip(1e-9)
    N = np.stack([nn[:, None, 0]*np.cos(a), np.repeat(nn[:, 1:], n+1, 1), nn[:, None, 0]*np.sin(a)], -1).reshape(-1, 3); X = X.reshape(-1, 3)+np.array(mitte); return Part(mat, X, N, richtig(X, N, gitter(len(p), n+1)), None, np.stack([np.ones(len(X)), np.zeros(len(X)), np.repeat(np.broadcast_to(var, len(p)), n+1), np.full(len(X), maske)], -1))
def rohr(pts, r, n=8, mat='hoehle_eisen', col=(1, 0, .5, 0)):
    p = np.asarray(pts, float); r = np.broadcast_to(r, len(p)); t = np.gradient(p, axis=0); t /= np.linalg.norm(t, axis=1, keepdims=True).clip(1e-9); u = np.cross(t, [.13, .27, .95]); u /= np.linalg.norm(u, axis=1, keepdims=True).clip(1e-9); v = np.cross(t, u); a = np.arange(n)*2*np.pi/n
    N = u[:, None]*np.cos(a)[None, :, None]+v[:, None]*np.sin(a)[None, :, None]; X = (p[:, None]+N*r[:, None, None]).reshape(-1, 3); N = N.reshape(-1, 3); return Part(mat, X, N, richtig(X, N, gitter(len(p), n, True)), None, np.tile(col, (len(X), 1)))
def kugel(c, r, mat, maske=0.): a = np.linspace(np.pi, 0, 6); return drehkoerper([(r*np.sin(x), r*np.cos(x)) for x in a], 8, mat, c, .5, maske)
def ring(c, R, r, n, m, mat, maske=0., achse='y'):
    a, b = np.meshgrid(np.arange(n+1)*2*np.pi/n, np.arange(m+1)*2*np.pi/m, indexing='ij'); P = np.stack([(R+r*np.cos(b))*np.cos(a), r*np.sin(b), (R+r*np.cos(b))*np.sin(a)], -1).reshape(-1, 3); N = np.stack([np.cos(b)*np.cos(a), np.sin(b), np.cos(b)*np.sin(a)], -1).reshape(-1, 3)
    if achse == 'z': P, N = P[:, [0, 2, 1]], N[:, [0, 2, 1]]
    return Part(mat, P+np.array(c), N, richtig(P, N, gitter(n+1, m+1)), None, np.tile([1, 0, .5, maske], (len(P), 1)))
def glied(c, L, d, dreh):
    """Kettenglied: gestrecktes Oval, um die y-Achse gedreht"""
    n = 18; a = np.arange(n+1)*2*np.pi/n; R = L*.29; p = np.stack([np.cos(a)*R, np.sin(a)*R+np.sign(np.sin(a))*(L/2-R-d/2)*np.minimum(np.abs(np.sin(a))*4, 1), 0*a], 1); w = np.radians(dreh); D = np.array([[np.cos(w), 0, np.sin(w)], [0, 1, 0], [-np.sin(w), 0, np.cos(w)]]); return rohr(p@D.T+np.array(c), d, 7, 'hoehle_eisen', (.9, 0, .5, 0))
def prisma(c, d, L, R, r):
    """Kristall mit harten Kanten"""
    c = np.array(c, float); d = np.array(d, float); d /= np.linalg.norm(d); u = np.cross(d, [.3, .1, .9]); u /= np.linalg.norm(u); v = np.cross(d, u); a = np.arange(6)*np.pi/3+r.uniform(0, 1); w = R*r.uniform(.75, 1.2, 6); k = np.cos(a)[:, None]*u+np.sin(a)[:, None]*v; A = c+k*w[:, None]*.85; B = c+d*L*r.uniform(.72, .85)+k*w[:, None]; S = c+d*L+u*R*r.uniform(-.3, .3); P, N, T, C = [], [], [], []
    ph = r.uniform(0, 9, 4); hell = r.uniform(.75, 1.05); ax = c+d*L*.5
    for i in range(6):
        j = (i+1) % 6; fl = r.uniform(.62, 1.05)            # jede Fläche fängt das Licht von innen anders
        for q, zeilen, t0, t1 in (([A[i], A[j], B[j], B[i]], 9, 0, .78), ([B[i], B[j], S, S], 4, .78, 1)):
            n = np.cross(q[1]-q[0], q[2]-q[0]); n /= np.linalg.norm(n); f = 1 if n@(np.mean(q[:3], 0)-ax) > 0 else -1; U, V = np.meshgrid([0, .05, .3, .5, .7, .95, 1], np.linspace(0, 1, zeilen), indexing='ij'); X = (q[0]*(1-U[..., None])+q[1]*U[..., None])*(1-V[..., None])+(q[3]*(1-U[..., None])+q[2]*U[..., None])*V[..., None]
            t = t0+(t1-t0)*V; rand = np.maximum(st(.10, 0, U), st(.90, 1, U)); schleier = np.sin(X@np.array([31., 17, 23])/L**.5+ph[0])*np.sin(X@np.array([-13., 29, 9])/L**.5+ph[1]); g = hell*fl*(.98-.80*st(.05, .75, t)+.10*st(.86, 1, t))+.17*rand+.13*np.clip(schleier, -.6, 1); o = len(P); P += list(X.reshape(-1, 3)); N += [n*f]*U.size; C += [[1, 0, x, 0] for x in np.clip(g, .06, 1).ravel()]; T += list((gitter(*U.shape)[:, ::f]*1+o) if True else [])
    P, N, T = np.array(P), np.array(N), np.array(T); T = richtig(P, N, T)
    return Part('hoehle_jade', P, N, T, None, C)
def tuch(X, col, mat, da=None):
    """Tuch aus Gitterpunkten (n, m, 3), da = welche Punkte es noch gibt"""
    n, m = X.shape[:2]; du, dv = np.gradient(X, axis=0), np.gradient(X, axis=1); N = np.cross(dv, du); N /= np.linalg.norm(N, axis=-1, keepdims=True).clip(1e-9); T = gitter(n, m)
    if da is not None: T = T[da.ravel()[T].all(1)]
    P, N = X.reshape(-1, 3), N.reshape(-1, 3); return Part(mat, P, N, richtig(P, N, T), None, col.reshape(-1, 4))
def zusammen(teile):
    raus = []
    for mat in dict.fromkeys(p.mat for p in teile): V = [p for p in teile if p.mat == mat and len(p.tris)]; o = np.cumsum([0]+[len(p.pos) for p in V]); raus.append(Part(mat, np.vstack([p.pos for p in V]), np.vstack([p.nrm for p in V]), np.vstack([p.tris+a for p, a in zip(V, o)]), None, np.vstack([p.col for p in V])))
    return raus
def zier():
    r = np.random.default_rng(3)
    def lampen(name, n, b, t, kerzen):
        """Butterlampen: Schälchen aus Bronze und Kerzenstümpfe mit Flamme"""
        P, K = [], []
        for i in range(n):
            for _ in range(60):
                x, z = r.uniform(-b, b), r.uniform(-t, t)
                if all(np.hypot(x-a, z-c) > .10 for a, c in K): break
            K.append((x, z)); s = r.uniform(.8, 1.35)
            if r.random() < kerzen:
                H = r.uniform(.06, .30); R = r.uniform(.026, .048); P.append(drehkoerper([(R*1.7, 0), (R*1.2, .012), (R, .03), (R*r.uniform(.9, 1), H*.6), (R*.95, H), (R*.6, H-.006), (0, H-.012)], 12, 'hoehle_wachs', (x, 0, z), [.10, .10, .12, .16+.10*(H < .12), .62, .95, 1])); yf = H
                for _ in range(r.integers(1, 5)): w = r.uniform(0, 6.28); l = H*r.uniform(.25, .8); e = R*np.array([np.cos(w), 0, np.sin(w)]); P.append(rohr([np.array([x, H-.003, z])+e*.9, np.array([x, H-.02, z])+e*1.0, np.array([x, H-l, z])+e*1.03, np.array([x, H-l-.008, z])+e*1.0], [.004, .0055, .0075, .002], 6, 'hoehle_wachs', (1, 0, .30, 0)))
            else: R = .055*s; P.append(drehkoerper([(R*.55, 0), (R*.35, .02*s), (R*.7, .03*s), (R, .055*s), (R*1.04, .062*s), (R*.9, .058*s), (R*.4, .045*s), (0, .044*s)], 10, 'hoehle_bronze', (x, 0, z), .5, r.uniform(0, .6))); yf = .05*s
            if r.random() < .88: h = r.uniform(.045, .075)*s; P.append(drehkoerper([(.002, yf), (.0095*s, yf+h*.22), (.0105*s, yf+h*.38), (.006*s, yf+h*.68), (.0005, yf+h)], 6, 'hoehle_flamme', (x, 0, z), .5))
        write(M+name+'.skraw', zusammen(P))
    lampen('hoehle_lampen0', 14, .60, .20, .35); lampen('hoehle_lampen1', 30, 1.1, .34, .5); lampen('hoehle_lampen2', 7, .24, .18, .7)
    # Ampel: Bronzeschale an drei Ketten. Lotoslicht: schwimmende Blüte mit Kerze
    fl = lambda y, h, w: drehkoerper([(.002, y), (w*.9, y+h*.22), (w, y+h*.38), (w*.55, y+h*.68), (.0005, y+h)], 7, 'hoehle_flamme')
    P = [drehkoerper([(0, -.95), (.05, -.94), (.10, -.86), (.24, -.76), (.30, -.62), (.33, -.58), (.30, -.57), (.22, -.70), (0, -.74)], 22, 'hoehle_bronze', var=.5, maske=.4), ring((0, -.62, 0), .315, .02, 26, 6, 'hoehle_bronze'), fl(-.72, .30, .052)]
    for i in range(3): a = i*2.094; e = np.array([np.cos(a)*.31, -.6, np.sin(a)*.31]); P += [glied(e*(1-t)+np.array([0, t*.02, 0]), .11, .008, (j % 2)*90) for j, t in enumerate(np.linspace(0, 1, 9))]
    P.append(rohr([(0, .0, 0), (0, 5, 0), (0, 10, 0)], .014, 5)); write(M+'hoehle_ampel.skraw', zusammen(P))
    P = [fl(.13, .11, .017), drehkoerper([(.05, 0), (.05, .13), (.03, .135), (0, .13)], 12, 'hoehle_wachs', var=.7)]
    for j, (m, rr, hh) in enumerate(((9, .24, .07), (7, .16, .12))):
        for i in range(m): a = i*2*np.pi/m+j*.3; u, v = np.meshgrid(np.linspace(-1, 1, 7), np.linspace(0, 1, 7), indexing='ij'); w = .085*np.sin(np.pi*np.clip(v*.86+.14, 0, 1)); q = .04+rr*v; X = np.stack([q*np.cos(a)-u*w*np.sin(a), -.01+hh*v**1.6+.03*u*u, q*np.sin(a)+u*w*np.cos(a)], -1); P.append(tuch(X, np.stack([.5+.5*v, 0*u, .55+0*u, 0*u], -1), 'hoehle_tuch_weiss'))
    write(M+'hoehle_lotos.skraw', zusammen(P))
    # Glocke mit Buckeln, hängt am Ursprung
    G = [drehkoerper([(0, -.20), (.45, -.40), (.55, -1.2), (.70, -1.70), (.80, -1.80), (.84, -1.78), (.78, -1.72), (.66, -1.45), (.60, -1.1), (.56, -.6), (.52, -.28), (.42, -.12), (.18, -.03), (0, -.02)], 40, 'hoehle_bronze', var=.5, maske=.55)]
    for h, R in ((-.42, .555), (-.52, .565), (-.62, .575)): G += [kugel((R*np.cos(a), h, R*np.sin(a)), .032, 'hoehle_bronze', .2) for a in np.arange(16)*np.pi/8]
    G += [ring((0, h, 0), R, .016, 40, 8, 'hoehle_bronze', .3) for h, R in ((-.72, .578), (-1.32, .635))]+[ring((0, .07, 0), .10, .03, 16, 8, 'hoehle_bronze', 0, 'z')]; write(M+'hoehle_glocke.skraw', zusammen(G))
    for name, L, gl, d in (('hoehle_kette', 6., .34, .034), ('hoehle_kette_dick', 9., 1.05, .13)): write(M+name+'.skraw', zusammen([glied((0, -i*gl*.74-gl/2, 0), gl, d, (i % 2)*90+r.normal(0, 6)) for i in range(int(L/(gl*.74)))]))
    # Banner: langes Tuch, ausgefranst, mit Löchern
    for k, mat in enumerate(('hoehle_tuch_rot', 'hoehle_tuch_blau')):
        b, L = 1.1, 8.5-1.5*k; u, v = np.meshgrid(np.linspace(-1, 1, 72), np.linspace(0, 1, 300), indexing='ij'); x = u*b*(1-.05*v); f = .16*np.sin(u*5+v*3)*(.3+v)+.10*np.sin(u*11+1+v*2)*(.4+.6*v)+.35*np.sin(v*4)*v*.4; rn = lambda a, c, q, s: noise(np.stack([a, c, 0*a], -1).reshape(-1, 3), q, 4, .6, s).reshape(a.shape)
        da = (v < .90+.10*rn(u*b*3, 0*u, 1.3, k)-.05*np.abs(np.sin(u*9))) & (rn(x, v*L, 1.6, k+4) > -.52+.30*v); r_ = np.hypot(u*b, (v-.30)*L); w_ = np.arctan2(u*b, (v-.30)*L); zei = (np.abs(r_-.78) < .055) | ((np.abs(np.sin(w_*1.5+r_*4.2)) < .30) & (r_ < .70) & (r_ > .12)) | ((r_ < .09)); borte = (np.abs(np.abs(u)-.90) < .045) | (np.abs(v-.035) < .008) | (np.abs(v-.60) < .006) | ((np.abs(((v*L*1.6+np.abs(u)*.8) % 1)-.5) < .12) & (np.abs(v-.70) < .06) & (np.abs(u) < .86)); X = np.stack([x, -v*L, f], -1); col = np.stack([.75+.25*np.cos(f*9), 0*u, .5+0*u, .35*v**1.4], -1); gold = zei | borte
        write(M+f'hoehle_banner{k}.skraw', zusammen([tuch(X, col, mat, da), *[tuch(X+[0, 0, e], col, 'hoehle_tuch_gelb', da & gold) for e in (.012, -.012)], rohr([(-1.25, .03, 0), (-.4, .04, 0), (.4, .04, 0), (1.25, .03, 0)], .045, 8)]))
    # Gebetsfahnen an durchhängender Schnur, entlang x von 0 bis L
    F5 = ['hoehle_tuch_blau', 'hoehle_tuch_weiss', 'hoehle_tuch_rot', 'hoehle_tuch_gruen', 'hoehle_tuch_gelb']
    for k, (L, tief) in enumerate(((14., 1.9), (24., 3.6), (54., 7.5))):
        s = np.linspace(0, 1, 60); y = lambda t: -4*tief*t*(1-t); P = [rohr(np.stack([s*L, y(s), 0*s], 1), .014, 5, 'hoehle_seil', (1, 0, .5, 0))]; t = .015; j = 0
        while t < .985:
            w, h = r.uniform(.30, .42), r.uniform(.38, .55)
            if r.random() > .08: u, v = np.meshgrid(np.linspace(0, 1, 5), np.linspace(0, 1, 6), indexing='ij'); X = t*L+u*w; da = r.random(u.shape) > .04; P.append(tuch(np.stack([X, y(X/L)-v*h*(1-.12*r.random()*u), .05*np.sin(u*4+j)*v+r.normal(0, .06)*v], -1), np.stack([.9+0*u, 0*u, np.full(u.shape, r.random()), .10*v], -1), F5[j % 5], da if r.random() < .3 else None))
            t += (w+r.uniform(.02, .09))/L; j += 1
        write(M+f'hoehle_fahnen{k}.skraw', zusammen(P))
    # Jadekristalle: sechseckige Säulen in Drusen
    for k, (n, L) in enumerate(((11, 1.5), (18, 1.1), (17, 2.4))):
        P = []
        for i in range(n): a = r.uniform(0, 6.28); q = r.uniform(0, .32)*L; n_ = q/L*2.1+.06; P.append(prisma((np.cos(a)*q, -.12*L, np.sin(a)*q), (np.cos(a)*n_, 1, np.sin(a)*n_), L*(.28+.80*r.uniform(0, 1)**2.2)*(1.1-q/L), L*r.uniform(.035, .095), r))
        write(M+f'hoehle_kristall{k}.skraw', zusammen(P))
    # Hängende Wurzeln: dicke Stränge, die sich winden und in Haarwurzeln auslaufen
    for k, (n, L, R0) in enumerate(((5, 7., .16), (9, 4.5, .07), (4, 9.5, .22))):
        P = []
        def strang(p, d, L, R0, tiefe):
            m = int(L/.16)+4; pts = [np.array(p, float)]; d = np.array(d, float); w = r.uniform(0, 6, 2); q = r.uniform(.8, 1.6, 2)
            for i in range(m): d = d+r.normal(0, .10, 3)+np.array([.05*np.sin(i*.16*q[0]+w[0]), -.10, .05*np.cos(i*.16*q[1]+w[1])]); d /= np.linalg.norm(d); pts.append(pts[-1]+d*L/m)
            t = np.linspace(0, 1, len(pts)); P.append(rohr(pts, R0*((1-t)**.7*.95+.05)*(1+.14*np.sin(t*L*4+w[0])), 9 if R0 > .05 else 5, 'hoehle_wurzel', (.85, 0, .5, 0)))
            for _ in range(int(L*(1.1 if tiefe < 2 else .5)) if tiefe < 3 else 0): i = r.integers(1, max(int(m*.8), 2)); strang(pts[i], [r.normal(0, .7), -.5, r.normal(0, .7)], L*r.uniform(.15, .42), R0*(1-t[i])*r.uniform(.25, .5)+.004, tiefe+1)
        for i in range(n): a = r.uniform(0, 6.28); q = r.uniform(0, .6); strang((np.cos(a)*q, .5, np.sin(a)*q), (np.cos(a)*.3, -1, np.sin(a)*.3), L*r.uniform(.45, 1), R0*r.uniform(.5, 1.1), 0)
        write(M+f'hoehle_wurzel{k}.skraw', zusammen(P))
    for k in range(2):      # Leuchtpilze
        P = []
        for i in range(9+4*k): x, z = r.normal(0, .16, 2); H = r.uniform(.05, .22); R = H*r.uniform(.28, .5); a, b = r.normal(0, .04, 2); P += [rohr([(x, -.03, z), (x+a*.4, H*.5, z+b*.4), (x+a, H, z+b)], [R*.24, R*.17, R*.15], 6, 'hoehle_pilz', (.8, 0, .28, 0)), drehkoerper([(R*.2, H+R*.1), (R*.9, H-R*.07), (R, H-R*.05), (R*.85, H+R*.22), (R*.45, H+R*.52), (0, H+R*.62)], 12, 'hoehle_pilz', (x+a, 0, z+b), .95)]
        write(M+f'hoehle_pilze{k}.skraw', zusammen(P))
    a = np.arange(40)*2*np.pi/40; i = np.arange(40); P = np.vstack([[0, 0, 0], np.stack([np.cos(a), 0*a, np.sin(a)], 1)]); N = np.tile([0, -1., 0], (41, 1)); write(M+'hoehle_himmel.skraw', [Part('hoehle_himmel', P, N, richtig(P, N, np.stack([0*i, i+1, (i+1) % 40+1], 1)))])
