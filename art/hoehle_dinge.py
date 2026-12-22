"""Einzelne Dinge der Höhle: Scans, Stoffe, Tropfsteine, Drachengerippe, Tempelbauten. Aufruf über art/hoehle.py"""
import json, os, struct, numpy as np
from skraw import Part, write
from sdf import *
from sdf import mesh as netz
from hoehle_form import *
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); SPIEL = ROOT+'/games/hoehle/'; M = SPIEL+'models/'; GROB = float(os.environ.get('GROB', 1))
def lade(name):
    f = open(M+name+'.skraw', 'rb'); f.read(4); k, = struct.unpack('<I', f.read(4)); h = json.loads(f.read(k)); v, t = h['verts'], h['tris']; g = lambda d, n, c: np.frombuffer(f.read(n*c*np.dtype(d).itemsize), d).reshape(n, c)
    P, N, U, C, T = g('<f4', v, 3), g('<f4', v, 3), g('<f4', v, 2), g('u1', v, 4)/255., g('<u4', t, 3); return P, N, U, C, T, np.frombuffer(f.read(t*4), '<u4'), h['materials']
def fest(name, f, lo, hi, h, mat='hoehle_stein', maske=None, R=(.04, .12, .4, 1.), grow=1.9, teile=()):
    """Abstandsfunktion → Modell mit Verdeckung in den Ecken. maske(p, n) = Anteil der zweiten Schicht"""
    P, N, T = netz(f, lo, hi, h*GROB, grow=grow); ao = np.ones(len(P), F)
    for r in R: ao *= .55+.45*np.clip(ev(f, P+N*r)/r, 0, 1)**.8
    m = np.zeros(len(P)) if maske is None else np.clip(maske(P, N), 0, 1); write(M+name+'.skraw', [Part(mat, P, N, T, None, np.stack([ao.clip(.2, 1), 0*ao, .5+.5*noise(P, 1.1, 2), m], -1)), *teile])
def alt(p, k=1., s=0):
    """Verwitterung: ausgewaschen, bestoßen, rissig"""
    n = noise(p, 1.3, 4, .55, s); r = np.abs(noise(p, .9, 3, .5, s+3)); return k*(.045*n+.012*noise(p, 6, 3, .5, s)+.05*st(.035, 0, r)*st(-.1, .3, noise(p, .4, 2, .5, s+5)))
def fleck(f=.7, a=0., b=.5): return lambda P, N: st(a, b, noise(P, f, 3))
# ---------------------------------------------------------------- Scans und Stoffe
def scans():
    """Aus eingefärbten Teilstoffen der Einfuhr wird je einer, große Texturen kleiner Dinge halbieren"""
    from PIL import Image; Image.MAX_IMAGE_PIXELS = None
    for n, mat, neu in (('wirbel', 'hoehle_wirbel', 'hoehle_wirbel'), ('raeucher', 'hoehle_raeucher', 'hoehle_raeucher'), ('fluegelwesen', 'hoehle_fluegelwesen', 'hoehle_fluegelwesen'), ('buddha', 'hoehle_buddha', 'hoehle_buddha'), ('versammlung', 'hoehle_versammlung', 'hoehle_versammlung'), ('paradies', 'hoehle_paradies', 'hoehle_paradies')):
        P, N, U, C, T, m, mats = lade('hoehle_'+n); lo, hi = P.min(0), P.max(0); q = (lo+hi)/2; q[1] = q[1] if n == 'wirbel' else lo[1]; write(M+neu+'.skraw', [Part(mat, P-q, N, T, U, C)]); print('   ', neu, (hi-lo).round(2))
    kleiner()
def kleiner():
    """4k auf 2k, wo man den Unterschied nie sieht. Erst daneben schreiben, dann tauschen: die Dateien können mit dem Hauptprojekt verknüpft sein"""
    from PIL import Image; Image.MAX_IMAGE_PIXELS = None
    for n in ('wirbel', 'raeucher', 'buddha', 'versammlung', 'paradies', 'marble_cliff_05'):
        for k in ('base', 'norm', 'orm', 'height'):
            f = SPIEL+f'textures/hoehle_{n}_{k}.png'; b = Image.open(f)
            if b.size[0] > 2048: b = b.resize((2048, 2048*b.size[1]//b.size[0]), Image.LANCZOS); b.save(f+'.neu', 'PNG', compress_level=1); os.replace(f+'.neu', f); print('   ', n, k, b.size, flush=True)
def stoffe():
    """materials.toml = Stoffe der Klamm + Höhle. In der eigenen Werkstatt nur, was die Szene braucht, sonst lädt die Engine alle Texturen"""
    import re; K = open(os.path.join(ROOT, '..', '..', 'games/klamm/materials.toml'), encoding='utf8').read(); H = open(ROOT+'/art/hoehle_stoffe.toml', encoding='utf8').read(); teile = {}
    for t in re.split(r'(?m)^(?=\[)', K+'\n'+H):
        if t.startswith('['): teile[t[1:t.index(']')]] = t.rstrip()+'\n'
    S = open(SPIEL+'scenes/hoehle.toml', encoding='utf8').read(); G = open(SPIEL+'game.toml', encoding='utf8').read(); namen = set(re.findall(r'model = "(\w+)"', S))|set(re.findall(r'"(\w+)"', G[G.index('preload'):]))|{'wanderer'}; auf = set()
    for n in namen:
        for p in (M, ROOT+'/cache/art/models/'):
            if os.path.exists(p+n+'.skraw'):
                with open(p+n+'.skraw', 'rb') as f: f.read(4); k, = struct.unpack('<I', f.read(4)); auf |= set(json.loads(f.read(k))['materials'])
                break
    fehlt = auf-set(teile); print('Stoffe', len(auf), 'fehlt', fehlt); open(SPIEL+'materials.toml', 'w', encoding='utf8', newline='\n').write('\n'.join(t for n, t in teile.items() if n in auf))
# ---------------------------------------------------------------- Tropfsteine
def stein():
    sint = lambda P, N: .55+.6*noise(P, (.6, .1, .6), 3, .5, 7)
    def zapfen(name, L, r, s, h, viele):
        q = np.random.default_rng(s); K = [(0, 0, L, r)]+[(q.normal(0, r*1.1), q.normal(0, r*1.1), L*q.uniform(.25, .75), r*q.uniform(.3, .65)) for _ in range(viele-1)]
        def f(p):
            d = None; y = -p[:, 1]
            for i, (x, z, l, R) in enumerate(K):
                t = np.clip(y/l, 0, 1); rr = R*((1-t)**.8*(.62+.5*np.exp(-t*7))+.02)*(1+.07*np.sin(y*5.1/(.35+R)+2.5*noise(p, .5, 2, .5, i))); e = np.sqrt((p[:, 0]-x-.12*R*np.sin(y*.9/R))**2+(p[:, 2]-z)**2)-rr
                a = np.arctan2(p[:, 2]-z, p[:, 0]-x); e = np.maximum((e+.07*R*np.sin(a*7+6*noise(p, .8, 2))*(1-t))*.8, y-l); d = e if d is None else smin(d, e, .5*r)
            return np.maximum(d+.10*r*noise(p, (.9/r, .35/r, .9/r), 4, .5, s), p[:, 1]-.6*r)
        fest(name, f, (-r*3.4, -L-.3, -r*3.4), (r*3.4, r*.7, r*3.4), h, 'hoehle_sinter', sint, R=(.1, .3, .9), grow=2.4)
    for a in (('hoehle_zapfen0', 5.0, .75, 1, .055, 4), ('hoehle_zapfen1', 7.5, .8, 2, .06, 6), ('hoehle_zapfen2', 3.0, .55, 3, .045, 8), ('hoehle_zapfen3', 6.0, 1.3, 4, .07, 9), ('hoehle_zapfen4', 9., 1.15, 5, .075, 3)): zapfen(*a)
    def vorhang(p):
        """Sinterfahne: dünne gewellte Platte"""
        x, y, z = p.T; z = z-.55*np.sin(x*1.25)-.22*np.sin(x*3.3+1); u = -y; l = 3.4+1.3*noise(np.stack([x, 0*u, 0*u], 1), .8, 3)-.35*np.abs(x); d = (np.abs(z)-.10-.18*np.exp(-np.maximum(u, 0)*1.2)-.06*np.abs(np.sin(x*6+2*noise(p, .6, 2))))*.6; return np.maximum(np.maximum(np.maximum(d, (u-l)*.7), y-.4), np.abs(x)-3.4)+.03*noise(p, (2.5, .7, 2.5), 3)
    fest('hoehle_vorhang', vorhang, (-3.6, -5.4, -1.4), (3.6, .6, 1.4), .05, 'hoehle_sinter', sint, R=(.1, .3, .9), grow=2.6)
    def stumpf(name, H, r, s, h):
        q = np.random.default_rng(s); K = [(0, 0, H, r)]+[(q.normal(0, r*1.3), q.normal(0, r*1.3), H*q.uniform(.2, .6), r*q.uniform(.35, .7)) for _ in range(4)]
        def f(p):
            d = None; y = p[:, 1]
            for i, (x, z, l, R) in enumerate(K): t = np.clip(y/l, 0, 1); rr = R*(.55*(1-t)**.35+.55*np.exp(-t*5)+.05)*(1+.10*np.sin(y*7/(.4+R)+i)); e = np.maximum((np.hypot(p[:, 0]-x, p[:, 2]-z)-rr)*.75, y-l); d = e if d is None else smin(d, e, .4*r)
            return np.maximum(d+.08*r*noise(p, 1.3/r, 4, .5, s), -y-.5*r)
        fest(name, f, (-r*4, -.5*r, -r*4), (r*4, H+.2, r*4), h, 'hoehle_sinter', sint, R=(.1, .3, .9), grow=2.4)
    stumpf('hoehle_stumpf0', 2.6, .8, 11, .05); stumpf('hoehle_stumpf1', 4.6, 1.0, 12, .06)
# ---------------------------------------------------------------- Drache
def gerippe():
    from hoehle_zier import rohr
    kn = lambda p, k=1.: k*(.05*noise(p, .9, 4, .5, 2)+.018*noise(p, 4, 3, .5, 4)+.05*st(.04, 0, np.abs(noise(p, (1.1, .5, 1.1), 3, .5, 9)))*st(0, .3, noise(p, .5, 2, .5, 6)))
    sm = lambda P, N: .75*st(-.1, .5, noise(P, .6, 4, .5, 12))+.3*st(-.2, -.9, N[:, 1])
    def sym(p): q = p.copy(); q[:, 0] = np.abs(q[:, 0]); return q
    # Schädel: blickt nach −z, 9 m lang, Ursprung am Halsansatz
    def oben(p):
        q = sym(p); d = ell(q, (0, .45, -1.2), (1.55, 1.25, 1.9)); d = smin(d, limb(q, (0, .55, -2.0), (0, -.15, -8.2), [(0, 1.25), (.35, .86), (.7, .66), (.9, .72), (1, .48)], ((0, 1, 0), .80)), .6)
        d = smin(d, limb(q, (.55, .95, -1.0), (.42, .55, -7.6), [(0, .42), (.4, .28), (.85, .30), (1, .14)]), .35)                            # Nasenrücken
        d = smin(d, poly(q, [(1.25, .75, -.6), (1.65, 1.25, -1.9), (1.45, 1.15, -3.2), (.9, .62, -4.4)], [.40, .46, .34, .16]), .25)        # Brauenwulst
        d = smin(d, poly(q, [(1.0, -.35, -4.6), (1.62, -.45, -3.1), (1.95, -.35, -1.5), (1.7, .1, -.2)], [.26, .26, .32, .30]), .18)        # Jochbogen
        d = smin(d, limb(q, (.62, -.55, -3.2), (.40, -.58, -7.9), [(0, .30), (.5, .27), (1, .24)]), .2)                                      # Zahnleiste
        for a, b, L in (((1.5, .9, -.1), (2.7, 1.2, 1.6), .30), ((1.75, .2, .1), (3.1, -.1, 1.5), .26), ((1.5, -.45, .1), (2.5, -1.1, 1.3), .22), ((.0, 1.6, -.4), (0, 2.5, 1.0), .24)): d = smin(d, cone(q, a, b, L*1.3, .03), .22)
        # Geweih: Hauptstange schwingt nach hinten oben, zwei Sprossen
        d = smin(d, poly(q, [(.85, 1.35, -.7), (1.35, 2.3, .3), (2.0, 3.1, 1.7), (2.5, 4.3, 2.9), (2.6, 5.8, 3.5)], [.42, .34, .27, .19, .04]), .25); d = smin(d, poly(q, [(1.7, 2.75, 1.0), (1.4, 3.7, .7), (1.5, 4.6, .9)], [.23, .15, .03]), .15); d = smin(d, poly(q, [(2.3, 3.7, 2.35), (3.1, 4.3, 2.5), (3.7, 5.1, 2.9)], [.19, .12, .03]), .12)
        # Augen, Schläfenfenster, Nase, Gaumen
        d = smax(d, -ell(q, (1.42, .42, -2.55), (.62, .50, .78)), .16); d = smax(d, -ell(q, (1.55, .45, -.75), (.55, .55, .62)), .16); d = smax(d, -ell(q, (.80, .15, -4.9), (.40, .30, .95)), .14); d = smax(d, -ell(q, (.46, .22, -7.55), (.24, .24, .55)), .1); d = smax(d, -limb(q, (0, -.95, -1.8), (0, -.85, -7.6), [(0, .85), (.6, .46), (1, .28)]), .15); d = smax(d, -ball(q, (0, -.1, .9), .55), .12); return d+kn(p)
    def unten(p):
        q = sym(p); d = limb(q, (1.62, .05, -.6), (.36, -.12, -7.7), [(0, .36), (.25, .42), (.6, .33), (.9, .30), (1, .22)], ((1, 0, 0), .62)); d = smin(d, poly(q, [(1.62, .1, -.5), (1.6, .75, -1.6), (1.35, .1, -2.7)], [.26, .16, .2]), .2); d = smin(d, limb(q, (.36, -.15, -7.3), (0, -.2, -7.75), [(0, .28), (1, .26)]), .2); d = smin(d, poly(q, [(.25, -.4, -7.6), (.12, -1.0, -7.8)], [.2, .04]), .15); return d+kn(p)
    R = rot('x', -27); kiefer = lambda p: unten((p-V(0, -.65, -.6))@R+V(0, 0, -.6))
    def zaehne(hoch):
        raus = []; q = np.random.default_rng(5)
        for i in range(15):
            t = i/14; z = -3.1-4.9*t; x = .66-.24*t; L = (.42+.5*np.exp(-((t-.82)/.09)**2)+.28*np.exp(-((t-.45)/.15)**2))*q.uniform(.75, 1.12)
            if q.random() < .12: continue
            for sx in (-1, 1): raus.append(((sx*x, -.62 if hoch else .12, z), (sx*(x+.10), (-.62-L) if hoch else .12+L*.85, z+.12), .13+.05*L))
        for sx in (-1, 1): raus.append(((sx*.18, -.55 if hoch else .05, -8.15 if hoch else -7.7), (sx*.2, -1.05 if hoch else .5, -8.25 if hoch else -7.8), .12))
        t = np.linspace(-.25, 1, 7)[:, None]; B = []
        for a, b, r in raus: a, b = np.array(a), np.array(b); B.append(rohr(a+(b-a)*t+np.array([0, 0, .25])*t**2*np.linalg.norm(b-a)*.6, r*np.array([1, 1, .98, .88, .70, .42, .02]), 9, 'hoehle_zahn', (.95, 0, .5, 0)))
        o = np.cumsum([0]+[len(b.pos) for b in B]); return Part('hoehle_zahn', np.vstack([b.pos for b in B]), np.vstack([b.nrm for b in B]), np.vstack([b.tris+a for b, a in zip(B, o)]), None, np.vstack([b.col for b in B]))
    zo, zu = zaehne(True), zaehne(False); zu.pos = ((zu.pos-V(0, 0, -.6))@R.T+V(0, -.65, -.6)).astype('f4'); zu.nrm = zu.nrm@R.T
    fest('hoehle_schaedel', lambda p: np.minimum(oben(p), kiefer(p)), (-4.2, -5.6, -8.8), (4.2, 6.2, 4.2), .034, 'hoehle_knochen', sm, R=(.05, .15, .5, 1.2), teile=[zo, zu])
    # Rippen: x nach außen, Bogen nach unten
    for i, (L, b) in enumerate(((5.6, .9), (4.2, .8))):
        w = np.linspace(.15, 2.75, 12); pts = np.stack([np.sin(w)*L*.42, -(1-np.cos(w))*L*.42*b, .25*np.sin(w*1.3)*L*.2], 1); r = np.interp(np.linspace(0, 1, 12), [0, .08, .3, .8, 1], [.24, .19, .17, .13, .05])*L/5
        fest(f'hoehle_rippe{i}', lambda p: poly(p*V(1, 1, .72), pts*V(1, 1, .72), list(r))+kn(p, .5), (-.5, pts[:, 1].min()-.4, -.6), (pts[:, 0].max()+.4, .5, 1.2), .03, 'hoehle_knochen', sm, R=(.05, .15))
# ---------------------------------------------------------------- Tempelbauten
def lotus(p, c, r, h, n=12):
    q = p-np.array(c, F); a = np.arctan2(q[:, 2], q[:, 0]); R = r*(1+.13*np.abs(np.cos(a*n/2)))*np.interp(q[:, 1]/h, [0, .35, .75, 1], [1.0, 1.12, .92, .72]).astype(F); return np.maximum(np.maximum(np.hypot(q[:, 0], q[:, 2])-R, -q[:, 1]), q[:, 1]-h)*.8
def acht(p, r): return np.maximum(np.maximum(np.abs(p[:, 0]), np.abs(p[:, 2])), (np.abs(p[:, 0])+np.abs(p[:, 2]))*.7071)-r
def saeule(p, H=7., r=.42):
    y = p[:, 1]; d = np.maximum(acht(p, r*(1-.10*y/H)), np.abs(y-H/2)-H/2); d = smin(d, lotus(p, (0, .32, 0), r*1.55, .55), .04); d = np.minimum(d, box(p, (0, .16, 0), (r*1.95, .17, r*1.95), .03))
    for h in (1.35, H*.55, H-1.35): d = smin(d, torus(p, (0, h, 0), r*.98, .09), .05)
    a = np.arctan2(p[:, 2], p[:, 0]); d = d-.05*st(.75, 1, np.sin(a*2+y*2.6))*st(1.5, 1.8, y)*st(H-1.5, H-1.8, y)          # Wolkenband windet sich empor
    d = smin(d, lotus(p*V(1, -1, 1), (0, -(H-.62), 0), r*1.75, .5), .04)
    for w, h in ((r*2.4, H-.42), (r*3.7, H-.12)): d = np.minimum(d, np.minimum(box(p, (0, h, 0), (w, .13, .24), .03), box(p, (0, h, 0), (.24, .13, w), .03)))
    return d+alt(p)
def bau():
    fest('hoehle_saeule', saeule, (-1.8, -.05, -1.8), (1.8, 7.15, 1.8), .034, maske=fleck())
    def gebaelk(p):
        """Gebälk mit Kragarmen und Ziegeldach, ein Joch von 6 m entlang x. Die Wand liegt bei +z"""
        x, y, z = p.T; d = box(p, (0, .28, 0), (3.0, .28, .38), .03); d = np.minimum(d, box(p, (0, .72, -.1), (3.0, .12, .55), .02)); q = np.stack([np.abs((x+3) % 1-.5), y, z], 1)
        for c, h in (((0, 1.0, -.45), (.13, .16, .55)), ((0, 1.28, -.75), (.32, .11, .16))): d = np.minimum(d, box(q, c, h, .02))
        d = np.minimum(d, box(p, (0, 1.5, -.75), (3.0, .10, .14), .02)); s = y-1.75-(z+1.75)*.52-.038*(z+1.75)**2; zi = np.abs(((x+3)/.30) % 1-.5)*.30; dach = np.maximum(np.maximum(np.abs(s)-.10-.085*np.sqrt(np.clip(1-(zi/.095)**2, 0, 1))-.025*np.abs(np.sin(z*7)), np.abs(z)-1.75), np.abs(x)-3.0)*.75
        return np.minimum(np.minimum(d, dach), box(p, (0, 3.92, 1.62), (3.0, .26, .2), .06))+alt(p, .8, 2)
    fest('hoehle_gebaelk', gebaelk, (-3.05, -.05, -1.95), (3.05, 4.3, 1.95), .036, maske=fleck())
    def nische(p):
        """Flammenbogen mit Pfosten, darin Platz für eine Figur. 4 m breit, 6 m hoch, Öffnung nach −z"""
        x, y, z = p.T; b = 1.45*np.sqrt(np.clip(1-np.clip((y-3.0)/2.0, 0, 1)**1.7, 0, 1)); innen = np.maximum(np.abs(x)-b, y-5.0); d = np.maximum(box(p, (0, 3.05, 0), (2.15, 3.05, .75), .06), -np.maximum(np.maximum(innen*.8, .62-y), z-.45)); d = np.minimum(d, np.maximum(np.maximum(np.abs(innen)-.10, np.abs(z+.80)-.12), .62-y)*.8)
        d = np.minimum(d, np.maximum(np.maximum(np.abs(innen-.34-.10*np.sin(y*7+np.abs(x)*3))-.05, np.abs(z+.78)-.07), .9-y)*.7); d = np.minimum(d, saeule(np.stack([np.abs(x)-1.85, y, z+.72], 1), 5.2, .20)); d = np.minimum(d, box(p, (0, 5.75, -.35), (2.3, .22, .75), .04)); return np.minimum(d, box(p, (0, .31, -.25), (2.3, .31, .95), .05))+alt(p, .7, 4)
    fest('hoehle_nische', nische, (-2.8, -.05, -1.6), (2.8, 6.3, .85), .034, maske=fleck())
    def bruestung(p):
        x, y, z = p.T; d = np.minimum(box(p, (0, .12, 0), (2.0, .13, .24), .03), box(p, (0, 1.02, 0), (2.0, .09, .13), .04)); q = np.stack([np.abs(np.abs(x)-1.0), y, z], 1); d = np.minimum(d, box(q, (1.0, .62, 0), (.15, .62, .15), .03)); d = smin(d, ell(q, (1.0, 1.42, 0), (.15, .24, .15)), .05); loch = np.hypot(np.abs((x/.5) % 1-.5)*.5, y-.58)-.15; return np.minimum(d, np.maximum(box(p, (0, .56, 0), (2., .34, .06), .01), -loch))+alt(p, .5, 6)
    fest('hoehle_bruestung', bruestung, (-2.2, -.05, -.35), (2.2, 1.75, .35), .022, maske=fleck(.9))
    a, b = TREPPE
    def treppe(p):
        """15 Stufen zur Arena, in der Mitte ausgetreten, seitlich Wangen"""
        x, y, z = p.T; t = np.floor((z-b)/(a-b)*STUFEN); hs = 3/STUFEN; ls = (a-b)/STUFEN; tief = .035*np.exp(-(x/1.7)**2)*(1+.5*noise(p, .8, 2)); o = lambda k: np.maximum(y-np.clip(k+1, 0, STUFEN)*hs+tief, (b+k*ls)-z); d = np.minimum(np.minimum(o(t), o(t-1)), o(t+1)); d = np.maximum(np.maximum(d, z-27.2), np.maximum(np.abs(x)-3.9, -y-1.))
        w = np.maximum(np.maximum(np.abs(np.abs(x)-4.25)-.42, (y-3*np.clip((z-b)/(a-b), 0, 1)-.42)*.85), np.maximum(np.maximum(b-.35-z, z-27.2), -y-1.)); return np.minimum(d, w-.03)+alt(p, .6, 8)
    fest('hoehle_treppe', treppe, (-4.9, -.9, 20.3), (4.9, 3.6, 27.3), .042, maske=lambda P, N: st(.1, .6, noise(P, .5, 3))*(N[:, 1] > .6))
    def tor(p):
        """Zwei Pfeiler mit Halbsäulen, geschwungener Sturz; lichte Weite 6,2 m, Höhe 7.9 m"""
        x, y, z = p.T; q = np.stack([np.abs(x), y, z], 1); d = box(q, (4.35, 4.2, 0), (.85, 4.3, 1.0), .06)
        for c, h in (((4.35, .55, 0), (1.10, .65, 1.25)), ((4.35, 7.4, 0), (1.10, .35, 1.25))): d = np.minimum(d, box(q, c, h, .07))
        d = np.minimum(d, saeule(q-V(3.75, 0, -1.25), 7.6, .34)); s = 8.6+.022*x*x
        for dy, hy, bx, bz in ((0, .62, 6.6, 1.05), (.95, .26, 7.3, 1.45), (1.45, .16, 6.9, 1.2)): d = np.minimum(d, np.maximum(np.maximum(np.abs(y-s-dy)-hy, np.abs(x)-bx), np.abs(z)-bz)*.9-.04)
        return np.minimum(d, np.maximum(np.maximum(np.abs(np.abs(q[:, 0]-4.35)-.55)-.05, np.abs(y-4.2)-2.4), np.abs(np.abs(z)-1.0)-.07))+alt(p, .9, 9)
    fest('hoehle_tor', tor, (-7.6, -.05, -1.9), (7.6, 11.6, 1.8), .048, maske=fleck(.6))
    def sockel(p): y = p[:, 1]; d = np.minimum(box(p, (0, .13, 0), (.72, .16, .72), .04), box(p, (0, .92, 0), (.66, .12, .66), .04)); d = np.minimum(d, np.maximum(acht(p, .44+.22*np.abs(y/.95-.5)), np.abs(y-.5)-.5)); return smin(d, lotus(p, (0, .26, 0), .58, .22), .03)+alt(p, .5, 12)
    fest('hoehle_sockel', sockel, (-.85, -.05, -.85), (.85, 1.1, .85), .018, maske=fleck(1.2))
    def thron(p):
        """Sechs Stufen, Sitz, hohe Rückwand mit Flammenrand und Sonnenrad. Blick nach −z"""
        d = None
        for i in range(6): e = box(p, (0, .16+.32*i, .3*i), (7.4-.75*i, .165, 5.4-.62*i), .03); d = e if d is None else np.minimum(d, e)
        q = p-V(0, 1.92, 1.2); x, y, z = q.T; k = np.stack([np.abs(x), y, z], 1)
        for c, h in (((0, .5, .5), (1.9, .5, 1.1)), ((0, 1.05, .45), (1.7, .10, 1.0)), ((1.95, .95, .4), (.28, .95, 1.05))): d = np.minimum(d, box(k, c, h, .05))
        d = smin(d, ell(k, (1.95, 2.0, -.45), (.36, .36, .5)), .08); b = 2.35*np.sqrt(np.clip(1-np.clip((y-2.6)/4.6, 0, 1)**1.6, 0, 1)); s = np.maximum(np.abs(x)-b-.16*np.sin(y*5+np.abs(x)*2), y-7.2); d = np.minimum(d, np.maximum(np.maximum(s*.75, -y), np.abs(z-1.75)-.38)); d = np.maximum(d, -np.maximum(np.maximum(np.abs(x)-b+.42, y-6.7)*.8, np.abs(z-1.30)-.16))
        rr = np.hypot(x, y-3.9); w = np.arctan2(y-3.9, x); d = np.minimum(d, np.maximum(np.abs(rr-1.15)-.10, np.abs(z-1.42)-.13)); return np.minimum(d, np.maximum(np.maximum(np.abs(np.sin(w*8))*rr*.12-.035, np.abs(rr-1.75)-.42), np.abs(z-1.42)-.10))+alt(p, .8, 14)
    fest('hoehle_thron', thron, (-7.6, -.05, -5.6), (7.6, 9.4, 5.8), .05, maske=fleck(.6))
    def bruecke(p):
        """Steinsteg über den Wasserring, 8,4 m entlang z, Oberkante auf 0, flacher Bogen darunter, Randsteine"""
        x, y, z = p.T; tief = .03*np.exp(-(x/1.4)**2)*(1+noise(p, .7, 2)); d = np.maximum(np.maximum(np.abs(x)-3.3, np.abs(z)-4.2), np.maximum(y+tief, -y-.55-1.5*(z/4.2)**2)); q = np.abs((z+4.2) % 1.4-.7); d = d+.03*st(.05, .0, .7-q)*(np.abs(y) < .3)
        e = p.copy(); e[:, 0] = np.abs(x)-3.12; return np.minimum(d, box(e, (0, .02, 0), (.24, .22, 4.2), .05))+alt(p, .7, 21)
    fest('hoehle_bruecke', bruecke, (-3.6, -2.6, -4.4), (3.6, .5, 4.4), .042, maske=lambda P, N: st(.0, .5, noise(P, .5, 3))*(N[:, 1] > .6))
    def rahmen(p):
        """Rahmen für die Reliefs, lichte Öffnung 3,36 × 1,62 m, Mitte unten im Ursprung, Blick nach −z"""
        x, y, z = p.T; q = np.stack([np.abs(x), y, z], 1); d = np.minimum(box(p, (0, .86, .20), (1.95, 1.1, .14), .03), box(q, (1.80, .84, .02), (.14, .98, .20), .03)); d = np.minimum(d, box(p, (0, -.10, -.02), (2.1, .14, .26), .04)); d = np.minimum(d, box(p, (0, 1.80, -.04), (2.12, .12, .30), .03)); d = np.minimum(d, box(p, (0, 1.99, -.10), (2.3, .08, .38), .03)); u = np.stack([(x % .42)-.21, y, z], 1); return np.minimum(d, np.maximum(box(u, (0, 1.68, -.12), (.07, .07, .16), .02), np.abs(x)-1.9))+alt(p, .45, 31)
    fest('hoehle_rahmen', rahmen, (-2.4, -.3, -.6), (2.4, 2.15, .45), .024, maske=fleck(1.1))
    # Trümmer: Säulenstück, Quader
    D90 = rot('z', 90); fest('hoehle_truemmer0', lambda p: np.maximum(saeule(p@D90.T+V(0, 3.2, 0)), np.abs(p[:, 0]+.5*noise(p, .8, 3))-1.5), (-2., -.8, -.8), (2., .8, .8), .03, maske=fleck()); fest('hoehle_truemmer1', lambda p: np.maximum(box(p, (0, .4, 0), (.95, .42, .62), .05), (p@V(.6, .5, .62))-.75+.25*noise(p, 1.2, 4))+alt(p, 1.3, 3), (-1.1, -.1, -.8), (1.1, .95, .8), .026, maske=fleck())
def koepfe():
    """Köpfe der Erleuchteten; die Leiber sind Scans ohne Kopf. Einer liegt gestürzt im Wasser"""
    from hoehle_kopf import kopf
    riss = lambda p, k: k*(.010*noise(p, 3.1, 4, .55, 4)+.034*st(.030, 0, np.abs(noise(p, 1.1, 3, .5, 6)))*st(0, .25, noise(p, .9, 2, .5, 7)))
    flechte = lambda P, N: .8*st(.05, .5, noise(P, 1.6, 4, .55, 9))+.4*st(.4, .9, N[:, 1])*st(-.1, .3, noise(P, 2.5, 3))
    fest('hoehle_kopf', lambda p: kopf(p)+riss(p, 1.), (-1., -1.7, -1.15), (1., 1.6, 1.25), .0125, 'hoehle_kopfstein', flechte, R=(.015, .05, .15, .4))
    n = V(-.62, .70, .35); n /= np.linalg.norm(n); fest('hoehle_kopf_gefallen', lambda p: np.maximum(np.maximum(kopf(p)+riss(p, 1.5), p@n-.92+.16*noise(p, 1.5, 4)), -1.12-p[:, 1]+.12*noise(p, 1.7, 4, .5, 3)), (-1., -1.4, -1.15), (1., 1.6, 1.25), .0115, 'hoehle_kopfstein', flechte, R=(.015, .05, .15, .4))
    P, N, U, C, T, m, mats = lade('hoehle_buddha'); Pk, Nk, _, Ck, Tk, _, _ = lade('hoehle_kopf'); k = .180; w = np.radians(-9); D = np.array([[1, 0, 0], [0, np.cos(w), -np.sin(w)], [0, np.sin(w), np.cos(w)]]); write(M+'hoehle_buddha_ganz.skraw', [Part('hoehle_buddha', P, N, T, U, C), Part('hoehle_kopfstein', Pk@D.T*k+V(0, 1.685, .045), Nk@D.T, Tk, None, Ck)])      # Haupt größer als am Menschen und leicht geneigt: von unten gesehen stimmt es
def zier():
    import hoehle_zier; hoehle_zier.zier()
