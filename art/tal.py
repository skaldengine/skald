"""Gelände von Weltenflug: Tal, Flusseis, Bergkranz und Laufhöhen. -> cache/art/models/{tal,flusseis,talberge}.skraw, cache/art/tal.hgt.  python art/tal.py"""
import numpy as np, os, sys, struct
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skraw import Part, write
from terrain import fbm, ss
from plan import *
from scipy.spatial import cKDTree
from scipy.ndimage import gaussian_filter, map_coordinates
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); OUT = ROOT+'/cache/art/'
W = [spline(p, .25) for p in (WEG, GASSE, STEG)]; TREE = [cKDTree(w) for w in W]; TAN = np.gradient(W[0], axis=0); TAN /= np.linalg.norm(TAN, axis=1)[:, None]
PF = np.vstack([spline(p, .25) for p in pfade()]); PT = cKDTree(PF)
def wege(x, z):
    q = np.stack([x.ravel(), z.ravel()], 1); d0, i = TREE[0].query(q); side = ((q-W[0][i])*np.stack([-TAN[i, 1], TAN[i, 0]], 1)).sum(1); d = np.minimum(d0, np.minimum(TREE[1].query(q)[0]+.5, TREE[2].query(q)[0]+.9))
    return d.reshape(x.shape), d0.reshape(x.shape), side.reshape(x.shape)
def grob(x, z):
    """Große Formen ohne Kleinkram"""
    f = x-fluss_x(z); west = ss(-42, -150, x+8*fbm(x*.02, z*.02, 3)); ost = ss(58, 165, x+8*fbm(x*.02+5, z*.02, 3)); nord = ss(-52, -88, z+.0*x)
    y = 1.6*fbm(x*.018, z*.018, 4)*ss(10, 60, np.hypot(x+4, z-8))+west*(46+22*fbm(x*.016+3, z*.016, 5))+ost*(40+24*fbm(x*.017+9, z*.017, 5))
    y = y*(1-.55*nord)+nord*(TEMPEL[2]+5*ss(30, 90, np.abs(x))*(1+fbm(x*.03, z*.03, 4)))
    y = y+ss(-125, -200, z)*(16+14*fbm(x*.02, z*.02+3, 5))
    t = np.hypot(x-TEMPEL[0], z-TEMPEL[1]); y = y+(TEMPEL[2]-y)*ss(27, 15, t)
    b = np.hypot(x-BURG[0], (z-BURG[1])*1.05)+4.5*fbm(x*.05, z*.05, 4); k = ss(BURG[3]+20, BURG[3]+1, b)**.8; y = y+(BURG[2]+.8*fbm(x*.1, z*.1, 3)-y)*k; s = 4*k*(1-k); y = y+s*(6.5*fbm(x*.085, z*.085, 6, .55, True)+2.2*np.sin(y*.75+2*fbm(x*.06, z*.06, 3)))
    u = np.hypot(x-TURM[0], z-TURM[1])+2*fbm(x*.09, z*.09, 3); y = y+(TURM[2]-y)*ss(TURM[3]+13, TURM[3]-3, u)
    return y, f
def fields(x, z):
    """Höhe und Masken (Erde, festgetreten, Glut)"""
    y, f = grob(x, z); d, d0, side = wege(x, z); wob = .7*fbm(x*.35, z*.35, 4)
    nah = ss(13, 3, d); y = y*(1-.0*nah)
    # Vom Wind geformter Schnee: lange Wellen mit scharfer Kante, Buckel über Steinen und Büschen
    g = PT.query(np.stack([x.ravel(), z.ravel()], 1))[0].reshape(x.shape); a, b = .93*x+.37*z, -.37*x+.93*z; frei = ss(1.4, 4.5, np.minimum(d, g+.6)+wob*.6)*ss(5.5, 9., np.min([np.hypot(x-h[1], z-h[2]) for h in HAEUSER], 0))*ss(19, 25, np.hypot(x-TEMPEL[0], z-TEMPEL[1]))
    w = a*.36+1.3*fbm(x*.09, z*.09, 4)+.25*fbm(b*.5, a*.2, 3); w = w-np.floor(w); duene = np.where(w < .74, (w/.74)**1.7, 1-ss(0, 1, (w-.74)/.26))*ss(-.35, .35, fbm(x*.055+4, z*.055, 4))
    y = y+frei*(.30*duene+.46*np.clip(fbm(x*.40+2, z*.40, 4, .5)-.08, 0, 1)+.10*np.abs(fbm(a*.7, b*2.2, 4)))
    rau = 1-.85*ss(7, 1.5, d+wob); y = y+(1.15*fbm(x*.075, z*.075, 5)+.38*np.clip(fbm(x*.22+9, z*.22, 5, .55), -.35, 1))*rau*ss(6, 20, np.hypot(x-TEMPEL[0], z-TEMPEL[1])-9)+.055*fbm(x*.6, z*.6, 4)
    for _, hx, hz, _ in HAEUSER: r = np.hypot(x-hx, z-hz); y = y+(grob(np.array([[float(hx)]]), np.array([[float(hz)]]))[0][0, 0]-y)*ss(8.8, 5.6, r)
    r = np.hypot(x-PLATZ[0], z-PLATZ[1]); platz = ss(PLATZ[2]+2.5, PLATZ[2]-1.5, r+1.5*wob); y = y*(1-.8*platz)+.8*platz*grob(x, z)[0]
    # Flussbett mit Böschung, dahinter leicht aufgeworfener Uferschnee
    u = np.abs(f)+1.1*fbm(x*.13, z*.13, 4); y = y+.35*np.exp(-((u-FLUSS_B-3.4)/1.3)**2); y = y+(EIS_Y-1.0-y)*ss(FLUSS_B+3.0, FLUSS_B-.8, u)*(z > -400)
    # Brückenrampen
    bx = np.abs(x-BRUECKE[0]); ramp = ss(BRUECKE[2]+9, BRUECKE[2]-.5, bx)*ss(BRUECKE[2]-3.4, BRUECKE[2]-1.6, bx)*ss(4.6, 2.3, np.abs(z-BRUECKE[1])); y = y+(-.12-y)*ramp
    # Fahrspuren: zwei Rinnen, dazwischen Schnee
    spur = np.exp(-((np.abs(side+.25*fbm(x*.12, z*.12, 3))-.62)/.17)**2)*ss(3, 1.2, d0)*(d0 < 4)*(.7+.5*fbm(x*.7, z*.7, 3)); y = y-.055*spur-.05*ss(2.1, .5, d+wob*.5)
    # Trampelpfade und unzählige alte Fußspuren
    tr = ss(.95, .30, g+.35*wob); y = y-.085*tr; tritt = np.maximum(tr, np.maximum(ss(2.7, 1.0, d+.6*wob), .85*platz)); m = fbm(x*2.1+7, z*2.1, 3, .6); y = y-.034*tritt*np.clip(m*2.4, 0, 1)+.02*tritt*np.clip(-m*2, 0, 1)
    y = y+.016*fbm(x*2.7, z*2.7, 4)+.0035*fbm(x*12, z*12, 3)
    fl = fbm(x*.42+31, z*.42, 5); soil = np.maximum(.75*spur*ss(-.25, .3, fl), .8*ss(.10, .48, fl)*np.maximum(ss(2.6, .5, d), .8*platz)); soil = np.maximum(soil, .8*ss(FLUSS_B+.8, FLUSS_B-.2, u))
    soil = np.maximum(soil, .85*tr*ss(-.05, .35, fbm(x*.9+3, z*.9, 4))); gras = frei*ss(.42, .62, fbm(x*.16+40, z*.16, 5, .55)+.5*(1-duene)*0); soil = np.maximum(soil, .75*gras)
    feuer = np.hypot(x-PLATZ[0], z-PLATZ[1]); melt = ss(1.6, .6, feuer+.45*fbm(x*1.6, z*1.6, 5)); soil = np.maximum(soil, melt); em = ss(.48, .16, feuer+.12*fbm(x*6, z*6, 3)); y = y-.07*melt
    pack = np.maximum(.9*ss(2.4, .7, d+.7*fbm(x*.5, z*.5, 4)), .75*platz); pack = np.maximum(pack, .45*ss(20, 9, np.hypot(x-TEMPEL[0], z-TEMPEL[1])+3*fbm(x*.2, z*.2, 4)))
    return y, soil, np.maximum(pack, .85*tr), em
def patch(x0, z0, size, step, skirt=.6):
    n = int(round(size/step))+1; a = np.linspace(0, size, n); X, Z = np.meshgrid(x0+a, z0+a, indexing='ij'); e = min(step, .06); Xe, Ze = np.meshgrid(np.r_[x0-e, x0+a, x0+size+e], np.r_[z0-e, z0+a, z0+size+e], indexing='ij')
    Y, so, pk, em = fields(X, Z); nx = -(fields(X+e, Z)[0]-fields(X-e, Z)[0])/(2*e); nz = -(fields(X, Z+e)[0]-fields(X, Z-e)[0])/(2*e); N = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    so = np.maximum(so, .9*ss(.95, 1.5, np.hypot(nx, nz)+.5*fbm(X*.3, Z*.3, 4)))   # an Steilhängen hält kein Schnee
    # Mulden dunkler. Der weite Blick braucht die Nachbarn, sonst sieht man den Rand jeder Kachel
    w = 3.; g = np.arange(-w, size+w+.1, .2); gx, gz = np.meshgrid(x0+g, z0+g, indexing='ij'); weit = map_coordinates(gaussian_filter(fields(gx, gz)[0], 4.5, mode='nearest'), [(X-x0+w)/.2, (Z-z0+w)/.2], order=1)
    rand = np.minimum(np.minimum(X-x0, x0+size-X), np.minimum(Z-z0, z0+size-Z)); k = max(int(round(.9/step)), 1); hell = np.clip(1+(Y-weit)*2.6+(Y-gaussian_filter(Y, max(k/4, .6), mode='nearest'))*6*ss(0, .7, rand), .45, 1)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3); c = np.stack([hell, so, pk, em], -1).reshape(-1, 4); i = np.arange(n*n).reshape(n, n); q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]); ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]]); m = len(ring); s = p[ring]-[0, skirt, 0]; k = np.arange(m); k2 = (k+1) % m; o = n*n
    t = np.concatenate([t, np.stack([ring[k], ring[k2], o+k2], 1), np.stack([ring[k], o+k2, o+k], 1)]); return Part('terrain', np.vstack([p, s]), np.vstack([N, N[ring]]), t, None, np.vstack([c, c[ring]]))
def eis():
    s = np.arange(-200, 200, .13); u = np.linspace(-FLUSS_B-2.2, FLUSS_B+2.2, 118); U, Z = np.meshgrid(u, s, indexing='ij'); X = fluss_x(Z)+U
    def h(X, Z): r = fbm(X*.35, Z*.35, 5, .5, True); return EIS_Y+.045*fbm(X*.25, Z*.25, 4)-.05*np.clip(r-.72, 0, 1)*3+.012*fbm(X*2, Z*2, 4)
    Y = h(X, Z); e = .05; N = np.stack([-(h(X+e, Z)-h(X-e, Z))/(2*e), np.ones_like(X), -(h(X, Z+e)-h(X, Z-e))/(2*e)], -1); a, b = X.shape; i = np.arange(a*b).reshape(a, b); q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4); t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    schnee = ss(.02, .34, fbm(X*.11+3, Z*.11, 5, .6)+.35*ss(FLUSS_B-2.5, FLUSS_B+.8, np.abs(U))); C = np.stack([np.ones_like(X), schnee, .5+.5*fbm(X*.5, Z*.5, 3), 0*X], -1); write(OUT+'models/flusseis.skraw', [Part('flusseis', np.stack([X, Y, Z], -1).reshape(-1, 3), N.reshape(-1, 3), t, None, C.reshape(-1, 4))])
def berge():
    R = np.concatenate([np.linspace(168, 260, 110), 260*np.exp(np.linspace(0, np.log(2600/260), 420))[1:]]); th = np.linspace(0, 2*np.pi, 2000, endpoint=False); RR, T = np.meshgrid(R, th, indexing='ij')
    def mh(x, z):
        r = np.hypot(x, z); inner = grob(x*np.minimum(1, 198/r), z*np.minimum(1, 198/r))[0]; a = np.arctan2(z, x); wall = .55+.35*np.sin(a*2+2.4)+.25*np.sin(a*3+.4); offen = 1-.75*np.exp(-((a-np.pi/2+.25)/.38)**2)
        m = (ss(190, 900, r)*(230+210*wall)+ss(700, 2000, r)*330)*offen
        wx, wz = x+110*fbm(x*.0026+7, z*.0026, 4), z+110*fbm(x*.0026, z*.0026+9, 4); q = lambda f, o, g: fbm(wx*f, wz*f, o, g, True); big = np.clip(q(.0019, 3, .40)*.62+.42, 0, 1); rid = np.clip(q(.0052, 7, .46)*.5+.5, 0, 1); h = m*(.10+.78*big**1.5*(.55+.45*rid)+.10*rid*big)+ss(190, 420, r)*14*fbm(x*.024, z*.024, 6, .55, True)
        return inner+h*1.05-3.0*ss(200, 172, r)
    X, Z = RR*np.cos(T), RR*np.sin(T); Y = mh(X, Z); e = np.maximum(RR*.002, .3); nx = -(mh(X+e, Z)-mh(X-e, Z))/(2*e); nz = -(mh(X, Z+e)-mh(X, Z-e))/(2*e); n, m = X.shape
    i = np.arange(n*m).reshape(n, m); a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]; t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    pos = np.stack([X, Y, Z], -1).reshape(-1, 3); fn = np.cross(pos[t[0, 1]]-pos[t[0, 0]], pos[t[0, 2]]-pos[t[0, 0]]); t = t if fn[1] > 0 else t[:, ::-1]; ao = np.clip(.75+(Y-(np.roll(Y, 9, 1)+np.roll(Y, -9, 1))/2)/RR*6, .4, 1)
    write(OUT+'models/talberge.skraw', [Part('mountain', pos, np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3), t, None, np.stack([ao, 0*ao, 0*ao+.5, 0*ao], -1).reshape(-1, 4))])
def boden():
    from concurrent.futures import ProcessPoolExecutor
    S = 10; J = []; H = np.array([(h[1], h[2]) for h in HAEUSER])
    for i in range(-20, 20):
        for j in range(-20, 20):
            cx, cz = i*S+5., j*S+5.; d = min(t.query((cx, cz))[0] for t in TREE); h = np.hypot(*(H-[cx, cz]).T).min(); f = abs(cx-float(fluss_x(cz))); b = np.hypot(cx-BURG[0], cz-BURG[1]); near = d < 9 and cz < 130; mid = d < 32 or h < 20 or f < 18 or np.hypot(cx-TEMPEL[0], cz-TEMPEL[1]) < 32
            J.append((float(i*S), float(j*S), S, .07 if near else .16 if mid else .30 if b < 60 or d < 75 else .7))
    with ProcessPoolExecutor(4) as ex: V = list(ex.map(patch, *zip(*J), chunksize=6))
    write(OUT+'models/tal.skraw', V)
def hoehen():
    """Laufhöhe: wie das Gelände, aber mit Eis und Brücke, damit Figuren darauf gehen können"""
    a = np.arange(-200, 200.01, .25); X, Z = np.meshgrid(a, a, indexing='ij'); Y = np.maximum(fields(X, Z)[0], np.where(np.abs(X-fluss_x(Z)) < FLUSS_B+2, EIS_Y, -99)); m = (np.abs(X-BRUECKE[0]) < BRUECKE[2]+.6) & (np.abs(Z-BRUECKE[1]) < 1.75); Y = np.where(m, np.maximum(Y, bruecke_y(X)), Y).astype('<f4')
    open(OUT+'tal.hgt', 'wb').write(struct.pack('<4sIff', b'SKHF', len(a), -200., .25)+Y.tobytes()); print('Höhen', Y.shape, Y.min(), Y.max(), flush=True)
if __name__ == '__main__':
    A = sys.argv[1:] or ['hoehen', 'eis', 'berge', 'boden']
    for n in A: globals()[n]()
