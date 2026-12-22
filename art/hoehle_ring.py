"""Bronzedrache und Siegel im Arenaboden: gezeichnet als Relief, gebacken zu zwei Textursätzen (hoehle_ring 8192×1024 rund um den Kreis, hoehle_siegel 1024²).
s = Weg am Kreis mit Halbmesser 12.25 m, y = Abstand davon nach außen. Kopf bei s 0…7, Schwanz läuft auf ihn zu"""
import os, sys, numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates, zoom
from scipy.interpolate import splprep, splev
from sdf import st, noise
Image.MAX_IMAGE_PIXELS = None; RM, R0, R1 = 12.25, 9.25, 15.35; UM = 2*np.pi*RM; TEX = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/games/hoehle/textures/'; SR = 3.2
def kurve(P, zu=False, n=120): P = np.array(list(P)+[P[0]] if zu else P, float); t, _ = splprep(P.T, s=0, per=zu, k=min(3, len(P)-1)); return np.stack(splev(np.linspace(0, 1, n), t), 1)
class Tafel:
    """H = Höhe 0…1, L = 0 in Fugen und Ritzen"""
    def __init__(t, b, h, k, x0, y0, rund=False): t.H, t.L = np.zeros((h, b), 'f4'), np.ones((h, b), 'f4'); t.k, t.x0, t.y0, t.rund = k, x0, y0, rund
    def fenster(t, P, rand):
        q = (np.asarray(P)-[t.x0, t.y0])*t.k; lo = np.floor(q.min(0)-rand*t.k).astype(int); hi = np.ceil(q.max(0)+rand*t.k).astype(int); h, b = t.H.shape; y = np.arange(max(lo[1], 0), min(hi[1], h)); x = np.arange(lo[0], hi[0]); x = x % b if t.rund else x[(x >= 0) & (x < b)]; x0 = lo[0] if t.rund else max(lo[0], 0); return np.ix_(y, x), (len(x), len(y)), [tuple(p) for p in q-[x0, max(lo[1], 0)]]
    def flaeche(t, P, hoch=.6, weich=.2, luecke=.04):
        i, g, q = t.fenster(P, luecke+.02)
        if min(g) < 1: return
        b = Image.new('L', g); ImageDraw.Draw(b).polygon(q, fill=255); m = np.asarray(b) > 0; e = distance_transform_edt(m)/t.k; a = distance_transform_edt(~m)/t.k; t.L[i] = np.where(m, 1, np.where(a < luecke, 0, t.L[i])); t.H[i] = np.where(m, hoch*np.sqrt(np.clip(1-(1-np.clip(e/weich, 0, 1))**2, 0, 1)), t.H[i]*(a > luecke*.8))
    def strang(t, P, b0, b1, hoch=.6, spitz=6, luecke=.035):
        C = kurve(P); u = np.linspace(0, 1, len(C)); d = np.gradient(C, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True); n = np.stack([-d[:, 1], d[:, 0]], 1); w = (b0+(b1-b0)*u)*np.sqrt(np.clip(u*12+.1, 0, 1))*(1-u**spitz); t.flaeche(np.vstack([C+n*w[:, None], (C-n*w[:, None])[::-1]]), hoch, max(b0*.8, .04), luecke)
    def ritz(t, P, b=.05, tief=.4, glatt=True):
        C = kurve(P) if glatt else np.asarray(P, float); i, g, q = t.fenster(C, b)
        if min(g) < 1: return
        k = Image.new('L', g); ImageDraw.Draw(k).line(q, fill=255, width=max(int(b*t.k), 1), joint='curve'); m = np.asarray(k) > 0; t.L[i] = np.where(m, 0, t.L[i]); t.H[i] = np.where(m, t.H[i]*tief, t.H[i])
def mitte(s): a = s/RM; k = a/(2*np.pi) % 1; return .75*np.sin(a*9)*np.clip(np.minimum(k*9, (1-k)*7), 0, 1)
def breite(s): return np.interp(s/UM % 1, [0, .035, .075, .11, .35, .7, .93, 1], [.2, .95, 1.12, 1.0, 1.12, .92, .42, .10])
def kopf(t):
    for i, (y0, y1, x1) in enumerate(((-1.35, -2.25, 8.2), (-1.0, -1.85, 9.2), (1.0, 1.75, 9.4), (.75, 1.2, 9.0), (-.65, -1.25, 8.9), (.45, .62, 8.7), (-.3, -.55, 8.7), (.1, .05, 8.4))): P = [(5.3, y0), (6.4, y0*1.25), (7.5, y1+.18*(-1)**i), (x1, y1)]; t.strang(P, .30, .03, .55); t.ritz([(x-.1, y+.05) for x, y in P[1:]], .03, .7)
    t.strang([(5.2, 1.25), (6.2, 1.95), (7.4, 1.9), (8.9, 2.32)], .19, .03, .75); t.strang([(6.5, 1.98), (7.0, 2.25), (7.7, 2.36)], .11, .02, .7); t.strang([(4.9, 1.3), (5.5, 1.85), (6.0, 2.36)], .13, .02, .7); t.strang([(5.6, .75), (6.2, 1.15), (6.9, 1.2)], .20, .02, .75)
    for x in np.arange(5.7, 8.2, .22): y = np.interp(x, [5.2, 6.2, 7.4, 8.9], [1.25, 1.93, 1.93, 2.3]); t.ritz([(x, y-.12), (x+.05, y+.12)], .025, .75, False)
    t.flaeche(kurve([(4.9, -.25), (4.1, -.52), (3.0, -.92), (2.0, -1.12), (1.35, -.86), (1.12, -1.05), (1.5, -1.48), (2.8, -1.62), (4.3, -1.42), (5.6, -1.15), (6.0, -.5)], True), .75, .35); t.strang([(4.2, -.42), (3.0, -.62), (1.9, -.55), (.9, -.75), (.4, -.45)], .13, .02, .5); t.ritz([(1.7, -1.32), (2.9, -1.42), (4.4, -1.18), (5.3, -.9)], .035)
    for x, y in ((1.75, -1.0), (2.25, -1.02), (2.75, -.93), (3.25, -.78)): t.flaeche([(x-.13, y-.08), (x+.13, y-.06), (x-.04, y+.40)], .8, .08, .03)
    for i in range(5): t.strang([(3.0+i*.5, -1.45+i*.07), (3.3+i*.5, -1.8+i*.05), (3.9+i*.5, -1.95+i*.03)], .10, .01, .5)                      # Bart am Kiefer
    t.flaeche(kurve([(7.0, .35), (5.9, 1.25), (4.95, 1.55), (4.3, 1.28), (3.5, .92), (2.6, .88), (1.75, 1.22), (1.15, 1.12), (.85, .72), (1.05, .36), (1.8, .30), (2.9, .12), (3.9, -.10), (4.7, -.45), (5.6, -1.0), (6.6, -1.35), (7.2, -.6)], True, 240), .95, .55)
    for x, y, l in ((1.3, .36, .62), (1.8, .32, .40), (2.25, .24, .42), (2.7, .17, .36), (3.15, .07, .32), (3.55, 0, .26)): t.flaeche([(x-.14, y+.05), (x+.13, y+.02), (x-.02, y-l)], .8, .08, .03)
    u = np.linspace(0, 2*np.pi, 40); t.ritz([(1.15, .84), (1.35, .98), (1.62, .90), (1.55, .74)], .07); t.ritz([(3.95, .72), (4.35, .98), (4.85, .92), (5.1, .66), (4.6, .56), (3.95, .72)], .06); t.flaeche(np.stack([4.5+.15*np.cos(u), .77+.13*np.sin(u)], 1), 1, .1, .02); t.ritz([(3.6, .80), (4.2, 1.18), (4.9, 1.22), (5.5, .92)], .06); t.ritz([(3.5, .98), (4.2, 1.33), (4.9, 1.38), (5.6, 1.05)], .03, .7)
    for k in range(4): t.ritz([(5.2+k*.42, .42-k*.02), (5.6+k*.42, -.1-k*.04), (5.4+k*.42, -.65-k*.1)], .045)
    t.ritz([(4.9, -.02), (4.0, .22), (3.0, .42), (2.0, .60)], .05); t.ritz([(5.0, -.2), (4.0, .08), (3.0, .28), (2.0, .44)], .025, .7)
    for x in (2.2, 2.6, 3.0): t.ritz([(x, .84), (x+.12, .68), (x+.05, .56)], .045)
    t.strang([(1.35, .55), (.5, 1.1), (-.1, 2.0), (-1.2, 2.1), (-1.7, 1.6)], .075, .02, .7); t.strang([(1.6, -1.4), (1.0, -1.9), (0, -1.9), (-.9, -2.25)], .065, .02, .6)
def bein(t, s, j):
    """Bein auf der freien Seite: Schenkel nach hinten, Unterschenkel nach vorn, Klauen greifen"""
    m = float(mitte(s)); q = lambda P: [(s+x*1.25, m+j*y*1.25) for x, y in P]
    for k in range(4): t.strang(q([(.75, .95+k*.10), (1.25, 1.0+k*.22), (1.9, 1.0+k*.2), (2.4, 1.25+k*.17)]), .11, .01, .45)
    t.strang(q([(.35, 1.45), (-.2, 1.75), (-.65, 1.72)]), .24, .17, .7, 30)
    for w, l in ((1.2, .75), (1.62, .95), (2.05, .8), (2.35, .45)): t.strang(q([(-.55, 1.72), (-.55-l*.55, (w+1.72)/2+.13), (-.55-l*.95, w), (-.55-l*1.05, w-.18)]), .105, .02, .8)
    t.strang(q([(-.5, 1.75), (-.2, 2.1), (.12, 2.12)]), .09, .02, .8)
    t.strang(q([(-.45, .25), (.2, .75), (.75, 1.15), (.4, 1.5), (-.15, 1.72)]), .40, .15, .85, 30)
    for k in range(7): x, y = np.interp(k, [0, 3, 6], [.05, .72, .15]), np.interp(k, [0, 3, 6], [.72, 1.15, 1.62]); t.ritz(q([(x-.17, y-.10), (x+.02, y+.02), (x+.12, y+.18)]), .03, .75)
def wolke(t, x, y, g, j):
    """Glückswolke: drei Spiralen auf einem Schweif"""
    sp = lambda cx, cy, r, d: [(cx+r*(1-w/9.5)*np.cos(w+2.2)*d, cy+r*(1-w/9.5)*np.sin(w+2.2)) for w in np.linspace(8.2, 0, 16)]
    for cx, cy, r, d in ((0, 0, .42, 1), (.62, -.16, .30, 1), (-.52, -.18, .27, -1)): t.strang([(x+a*g*j, y+b*g) for a, b in sp(cx, cy, r, d)], .062*g, .05*g, .42, 40, .02)
    t.strang([(x+a*g*j, y+b*g) for a, b in ((-.7, -.40), (0, -.36), (.8, -.46), (1.5, -.30), (2.2, -.42))], .06*g, .015, .42, 6, .02)
def leib(t):
    """Schuppen liegen von vorn nach hinten übereinander, am Bauch breite Schienen"""
    h, b = t.H.shape
    for x0 in range(0, b, 1024):
        s, y = np.meshgrid((np.arange(x0, min(x0+1024, b))+.5)/t.k, t.y0+(np.arange(h)+.5)/t.k); B = breite(s); d = (y-mitte(s))/B; an = (np.abs(d) < 1) & (s > 6.2) & (s < UM-1.0); rand = (1-np.abs(d))*B; p, q = s*3.1/np.interp(s/UM, [0, .7, 1], [1, .95, .6]), d*3.6; H = np.zeros_like(d); L = np.ones_like(d); offen = np.ones(d.shape, bool)
        for k in (-1, 0, 1):
            r = np.floor(p)+k; f = q-.5*(r % 2); c = np.round(f); dx, dy = p-r, (f-c)*1.25; e = 1.06-np.hypot(dx, dy); m = offen & (e > 0) & (dx > -.3); offen &= ~m; w = np.arctan2(dy, dx+.35); h_ = .06+.20*np.clip(dx, 0, 1)-.05*(np.abs(e-.24) < .035)-.05*(np.abs(np.sin(w*7)) < .13)*(e > .27)*(dx > .15); H = np.where(m, h_, H); L = np.where(m, st(.03, .085, e), L)
        bauch = d < -.42; z = (s*1.75+.35*(d+.7)**2*3) % 1; H = np.where(bauch, .10+.10*z-.05*(np.abs(z-.5) < .05), H); L = np.where(bauch, st(.03, .08, np.minimum(z, 1-z)), L); L = np.where(np.abs(d+.42) < .035, 0, L); L = np.where(rand < .035, 0, L)
        i = np.s_[:, x0:x0+1024]; H = .70*np.sqrt(np.clip(1-d*d, 0, 1))+H; H = H*(.45+.55*L); nah = (rand > -.05) & (s > 6.2) & (s < UM-1.0); alt, al = t.H[i], t.L[i]; t.H[i] = np.where(an, H, np.where(nah, 0, alt)); t.L[i] = np.where(an, L, np.where(nah, 0, al))
def rahmen(t):
    h, b = t.H.shape; s = (np.arange(b)+.5)/t.k; y = t.y0+(np.arange(h)+.5)/t.k
    for R, w in ((9.62, .20), (14.98, .20)):
        z = np.abs(y+RM-R) < w+.06; Y, S = np.meshgrid(y[z]+RM-R, s, indexing='ij'); n = np.round(UM*2.6); p = ((S/UM*n) % 1-.5)/n*UM*R/RM; H = .5*st(w, w-.03, np.abs(Y)); r = np.hypot(p, Y); H = np.where(np.abs(Y) < w-.055, .22, H); H = np.maximum(H, .75*np.sqrt(np.clip(1-(r/.115)**2, 0, 1))); L = np.where((np.abs(Y) > w) | (np.abs(np.abs(Y)-(w-.055)) < .012) | (np.abs(r-.125) < .012), 0, 1); t.H[z] = H; t.L[z] = L
def ringbild(k=UM and 16384/UM):
    t = Tafel(16384, int(round((R1-R0)*k)), k, 0, R0-RM, True); r_ = np.random.default_rng(5)
    # Wolken überall, wo der Leib Platz lässt
    for s in np.arange(1., UM-.5, .92):
        for j in (-1, 1):
            g = r_.uniform(.55, 1.0); y = j*r_.uniform(1.3, 2.15); s_ = s+r_.uniform(-.4, .4)
            if abs(y-mitte(s_)) > breite(s_)+.25+.35*g or s_ < 4 and abs(y) > 1.6: wolke(t, s_, np.clip(y, -2.62+.45*g, 2.6-.45*g), g, r_.choice((-1, 1)))
    for s in np.arange(8.6, UM-3.5, .62): m, b = float(mitte(s)), float(breite(s)); t.strang([(s-.25, m+b*.8), (s+.05, m+b*1.16), (s+.50, m+b*1.42+.05)], .23, .02, .6)
    for y in (-.45, -.2, .05, .3, .5): t.strang([(UM-2.6, float(mitte(UM-2.6))+y*.3), (UM-1.5, y*.8), (UM-.6, y*1.6), (UM+.15, y*1.9+.15)], .13, .015, .55)
    leib(t)
    for k_, j in ((5, 1), (6, -1), (11, 1), (12, -1)): bein(t, RM*(np.pi/2+np.pi*k_)/9, j)
    kopf(t); rahmen(t); return t
def siegelbild(n=2048):
    t = Tafel(n, n, n/(2*SR), -SR, -SR); pol = lambda P, w: [(r*np.cos(w+a), r*np.sin(w+a)) for r, a in P]; blatt = lambda f, g: [(1.12, -.02), (1.45, -.27*f), (1.95, -.30*f), (2.25, -.17*f), (2.48*g, 0), (2.25, .17*f), (1.95, .30*f), (1.45, .27*f), (1.12, .02)]
    for q, g, h in ((np.pi/8, 1., .45), (0, .985, .75)):
        for i in range(8):
            w = i*np.pi/4+q; t.flaeche(kurve(pol(blatt(1.05, g), w), False), h, .16, .03); t.ritz(pol([(1.25, -.02)]+[(1.12+(r-1.12)*.86, a*.72) for r, a in blatt(1.05, g)[1:-1]]+[(1.25, .02)], w), .022, .75)
            for a in (-.10, 0, .10): t.ritz(pol([(1.3, a*.5), (1.7, a), (2.08-abs(a), a*.9)], w), .02, .8)
    u = np.linspace(0, 2*np.pi, 90); t.flaeche(np.stack([1.10*np.cos(u), 1.10*np.sin(u)], 1), .5, .06, .03)
    for i in range(28): w = i*2*np.pi/28; v = u[::6]; t.flaeche(np.stack([1.0*np.cos(w)+.075*np.cos(v), 1.0*np.sin(w)+.075*np.sin(v)], 1), .8, .07, .02)
    t.flaeche(np.stack([.88*np.cos(u), .88*np.sin(u)], 1), .12, .03, .02); X, Y = np.meshgrid(*[(np.arange(n)+.5)/n*2*SR-SR]*2); r, a = np.hypot(X, Y), np.arctan2(Y, X)
    for i in range(3): w = i*2*np.pi/3; t.strang(pol([(.50, 0), (.62, .55), (.66, 1.2), (.60, 1.8), (.45, 2.4), (.2, 2.9), (.06, 3.0)], w), .21, .03, .8, 8, .025); t.ritz(pol([(.56, .5), (.6, 1.2), (.52, 1.8), (.36, 2.4)], w), .022, .75)
    ring = (r > 2.52) & (r < 3.03); t.H[ring] = .2; t.L[ring] = 1
    for q in (2.52, 2.60, 2.95, 3.03): m = np.abs(r-q) < .014; t.L[m] = 0; t.H[m] *= .4
    t.H[((r > 2.53) & (r < 2.59)) | ((r > 2.96) & (r < 3.02))] = .6; N = 28
    for i in range(N): P = [(0, 0), (0, 1), (.82, 1), (.82, .25), (.32, .25), (.32, .62), (.55, .62)]; t.ritz([(ro*np.cos(w), ro*np.sin(w)) for x, y in P for ro, w in [(2.66+.23*y, (i+x+.06)*2*np.pi/N)]], .030, 3.2, False);
    m = (r > 2.62) & (r < 2.93); t.L[m] = 1-t.L[m]*.999; t.H[m] = np.where(t.L[m] > .5, .6, .05); return t
def puetz(x, z): rn = lambda f, o, s: noise(np.stack([x, 0*x+s, z], -1).reshape(-1, 3).astype('f4'), f, o).reshape(np.shape(x)); return .55*rn(.16, 3, 2)+.45*rn(.7, 3, 3)
def backen():
    """Relief → Farbe, Normale, Rauheit und Metall. Poliert, wo Füße gehen, Grünspan und Ruß im Grund, Stein dazwischen"""
    lin = lambda c: np.where(c < .04045, c/12.92, ((c+.055)/1.055)**2.4); srgb = lambda c: np.where(c < .0031308, c*12.92, 1.055*np.clip(c, 1e-6, 1)**(1/2.4)-.055); lade = lambda n, m: np.asarray(Image.open(TEX+f'hoehle_rock_2_{n}.png').convert(m), 'f4')/255; sb, sh = lin(lade('base', 'RGB')), lade('height', 'L')
    for name, t, ziel in (('ring', ringbild(), (8192, 1024)), ('siegel', siegelbild(), (1024, 1024))):
        h, b = t.H.shape; rund = name == 'ring'; grob = lambda f: zoom(f, (h/f.shape[0], b/f.shape[1]), order=1, grid_mode=True, mode='nearest')[:h, :b].astype('f4'); np.save(TEX+f'../../../cache/{name}_relief.npy', gaussian_filter(t.H, .05*t.k, mode='nearest' if not rund else ('nearest', 'wrap'))[::4, ::4].astype('f4'))
        def netz(n): return np.meshgrid((np.arange(b//n)+.5)*n/t.k+t.x0, (np.arange(h//n)+.5)*n/t.k+t.y0)
        def welt(n): x, y = netz(n); return ((RM+y)*np.cos(x/RM-np.pi/2), (RM+y)*np.sin(x/RM-np.pi/2)) if rund else (x, y)
        def rau(n, f, o, s): x, z = welt(n); return grob(noise(np.stack([x, 0*x+s, z], -1).reshape(-1, 3).astype('f4'), f, o).reshape(x.shape))
        x, z = welt(1); n = sb.shape[0]; holen = lambda B, w, g: B[((x*np.sin(w)+z*np.cos(w))/g*n).astype(int) % n, ((x*np.cos(w)-z*np.sin(w))/g*n).astype(int) % n]; wahl = st(-.12, .12, rau(4, .9, 3, 21)); stein = holen(sb, .4, 2.2)*wahl[..., None]+holen(sb, 2.1, 1.7)*(1-wahl[..., None]); sth = holen(sh, .4, 2.2)*wahl+holen(sh, 2.1, 1.7)*(1-wahl); del x, z
        gr, fl, fein = rau(4, .55, 4, 12), rau(4, 1.7, 4, 31), rau(2, 9., 4, 32); H, L = t.H, gaussian_filter(t.L, .7); weg = st(.63, .69, .5+.42*fl+.40*gr+.10*fein-(.12*np.exp(-((netz(1)[0]-4.2)/3.2)**4) if rund else 0)); metall = st(.06, .13, H)*st(.35, .7, L)*(1-weg); weich = gaussian_filter(H, .045*t.k); tal = np.clip((weich-H)*3.2, 0, 1); grat = np.clip((H-weich)*4, 0, 1)
        # Kratzer von Sohlen und Klingen
        k = Image.new('L', (b, h)); D = ImageDraw.Draw(k); r_ = np.random.default_rng(8)
        for _ in range(5200 if rund else 700): q = r_.uniform(0, [b, h]); w = r_.uniform(0, 2*np.pi); l = r_.exponential(.22)*t.k; D.line([tuple(q), tuple(q+l*np.array([np.cos(w), np.sin(w)]))], fill=int(r_.uniform(60, 220)))
        kr = np.asarray(k, 'f4')/255; glanz = np.clip(.30+.55*grat+.5*gr+.35*fl+.18*fein+.5*kr-1.3*tal, 0, 1)*st(.15, .5, H); gruen = np.clip(st(-.02, .26, tal*.9+.36*fl-.20*gr+.12*fein)*(1-.75*glanz), 0, 1)
        dunkel, hell, span = np.array([.135, .074, .033], 'f4'), np.array([.70, .44, .185], 'f4'), np.array([.085, .19, .145], 'f4'); br = dunkel+(hell-dunkel)*glanz[..., None]; br = br*(1-gruen[..., None])+span*(.65+.5*fein[..., None])*gruen[..., None]; ruhe = np.clip(1-1.1*tal-.55*(1-L), .22, 1); st_ = stein*np.array([.21, .25, .31], 'f4')*(.75+.5*fl[..., None])*(1+.5*weg*st(.1, .3, H))[..., None]; mt = metall[..., None]; F = (st_*(1-mt)+br*mt)*ruhe[..., None]
        x, z = welt(4); nass = grob(st(.03, .22, puetz(x, z)))*(1-st(.45, .8, H)); F *= (1-.45*nass)[..., None]; R = (.56+.25*(sth-.5))*(1-metall)+metall*(.52-.27*glanz+.30*gruen+.10*fein); R = np.clip(R*(1-nass)+.05*nass, .05, 1); Me = metall*np.clip(1-.85*gruen, 0, 1)*(.65+.35*glanz)*(1-.6*nass)
        # Höhe in Metern: was das Netz nicht trägt
        z_ = .042*(H*(1-.6*weg)-gaussian_filter(H, .05*t.k))+.010*sth*(1-metall)-.0009*kr+.0010*fein*metall-.004*weg*st(.05, .15, H); z_ *= 1-.93*nass; gx = np.gradient(z_, axis=1)*t.k; gy = np.gradient(z_, axis=0)*t.k
        if rund: gx *= RM/(RM+t.y0+(np.arange(h)[:, None]+.5)/t.k)
        N = np.stack([-gx, -gy, np.ones_like(gx)], -1); N /= np.linalg.norm(N, axis=-1, keepdims=True); ao = np.clip(1-1.0*tal-.35*(1-L), .3, 1)
        def aus(a, art):
            q = np.stack([np.asarray(Image.fromarray(a[..., i].astype('f4')).resize(ziel, Image.BOX)) for i in range(a.shape[-1])], -1)
            if art == 'norm': q /= np.linalg.norm(q, axis=-1, keepdims=True); q = q*.5+.5
            if art == 'base': q = srgb(q)
            q = np.clip(q*255+.5, 0, 255).astype('u1'); f = TEX+f'hoehle_{name}_{art}.png'; Image.fromarray(q[..., 0] if art == 'height' else q).save(f+'.neu', 'PNG', compress_level=3); os.replace(f+'.neu', f)
        aus(F, 'base'); aus(N, 'norm'); aus(np.stack([ao, R, Me], -1), 'orm'); aus(np.clip(H, 0, 1)[..., None], 'height'); print('Bild', name, ziel, 'Metall', round(float(metall.mean()), 3), flush=True)
def relief(x, z, _b={}):
    """Weiches Relief für das Netz, Höhe 0…1"""
    if not _b:
        for n in ('ring', 'siegel'): _b[n] = np.load(TEX+f'../../../cache/{n}_relief.npy')
    r = np.hypot(x, z)
    if r.max() < 3.3: b = _b['siegel']; k = b.shape[0]/(2*SR); return map_coordinates(b, [(z.ravel()+SR)*k-.5, (x.ravel()+SR)*k-.5], order=1, mode='nearest').reshape(x.shape)
    b = _b['ring']; k = b.shape[1]/UM; s = ((np.arctan2(z, x)+np.pi/2) % (2*np.pi))*RM; return map_coordinates(b, [((r-R0)*k).ravel()-.5, s.ravel()*k-.5], order=1, mode='grid-wrap').reshape(x.shape)*((r > R0+.05) & (r < R1-.05))
if __name__ == '__main__': backen()
