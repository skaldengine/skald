"""Bewegungen backen: aus wenigen Schlüsselposen (art/posen/<figur>.toml) wird anims/<figur>.toml.
Die Engine hält an jedem Schlüssel an. Hier laufen alle Werte auf glatten Kurven durch die Posen, die Hüfte geht voraus, Klinge und
Hände kommen nach, Füße bleiben in der Welt stehen und setzen mit einem Schritt um, das Gewicht wandert auf das Standbein, Einschläge federn nach.
Die zweite Hand gleitet am Schaft dorthin, wo der Arm hinreicht. Danach dünnt ein Filter die Schlüssel wieder aus.
  python art/bewegung.py held|orun [clip …]            backen (immer die ganze Datei) und prüfen
  python art/bewegung.py held bild hieb1 hieb2 … [-n 12]  Bogen: jede Bewegung von schräg vorn und von der Seite, nach cache/bogen/
Posen-Schlüssel wie in docs/en/animation.md, dazu:
  p = "name"  Pose aus [_posen] übernehmen      yaw = Grad  ganzen Körper drehen (Hände, Klinge, Füße mit)      hoch = m  ganzen Körper heben
  zwei = 0..1 linke Hand am Schaft, Abstand `griff`      v = Tempo durch den Schlüssel (1 = glatt, 0 = Halt)      stoss = Nachfedern nach einem Einschlag
Clip-Schlüssel: base (Pose), loop, upper, event, lag (Nachlauf), leben (Zittern), frei = true (Füße nicht verankern), griff"""
import os, sys, tomllib, json, struct, math
import numpy as np
W = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); SPIEL = os.path.join(W, 'games', 'klamm')
FIG = {
    'held': dict(modell='wanderer', gr=1.0, waffe=(-.18, 1.03), lag=1.0, griff=.115, schritt=.25),
    'orun': dict(modell='waechter', gr=2.45, waffe=(-.43, 1.32), lag=1.7, griff=.45, schritt=.3225),
}
HZ = 60
# ------------------------------------------------------------------ Drehungen
def eu(r):
    y, x, z = np.radians(r); cy, sy, cx, sx, cz, sz = math.cos(y), math.sin(y), math.cos(x), math.sin(x), math.cos(z), math.sin(z)
    return np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])@np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])@np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
def ry(a): c, s = math.cos(math.radians(a)), math.sin(math.radians(a)); return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
def nz(v): n = np.linalg.norm(v); return v/n if n > 1e-9 else v
def slerp(a, b, t):
    a, b = nz(a), nz(b); d = np.clip(a@b, -1, 1); o = math.acos(d)
    if o < 1e-4: return b
    if math.pi-o < 1e-3: b = nz(b+np.array([.02, .03, .01])); d = np.clip(a@b, -1, 1); o = math.acos(d)
    return (a*math.sin((1-t)*o)+b*math.sin(t*o))/math.sin(o)
# ------------------------------------------------------------------ Skelett wie in anim.rs
class Rig:
    def __init__(s, modell):
        p = os.path.join(W, 'cache', 'art', 'models', modell+'.skraw')
        with open(p, 'rb') as f: f.read(4); n = struct.unpack('<I', f.read(4))[0]; h = json.loads(f.read(n))
        s.b = {}; L = []
        for b in h['bones']: q = np.array(b['pos'])+(L[b['parent']] if b['parent'] >= 0 else 0); L.append(q); s.b[b['name']] = q
        B = s.b; s.la, s.lb = np.linalg.norm(B['arm_r']-B['fore_r']), np.linalg.norm(B['fore_r']-B['hand_r']); s.ba, s.bb = np.linalg.norm(B['leg_r']-B['shin_r']), np.linalg.norm(B['shin_r']-B['foot_r']); s.ank = B['foot_l'][1]; s.mid = (B['arm_l']+B['arm_r'])/2
def two_bone(a, t, la, lb, pole):
    d = t-a; full = la+lb; raw = max(np.linalg.norm(d), 1e-4); soft = full*.96; l = soft+(full-soft)*(1-math.exp(-(raw-soft)/(full-soft))) if raw > soft else raw; l = max(l, abs(la-lb)+1e-3); d = d/raw; x = (la*la-lb*lb+l*l)/(2*l); h = math.sqrt(max(la*la-x*x, 0)); p = nz(pole-d*(pole@d)); return a+d*x+p*h, a+d*l
class Lage:
    """Rumpf und Schultern zu einer Pose"""
    def __init__(s, R, P):
        B = R.b; s.rh = eu(P['hips_rot']); s.hip = B['hips']+P['hips']; rs = s.rh@eu(P['spine']); sp = s.hip+s.rh@(B['spine']-B['hips']); s.rc = rs@eu(P['chest']); s.sp = sp; s.ch = sp+rs@(B['chest']-B['spine']); s.neck = s.ch+s.rc@(B['neck']-B['chest'])
        lv = s.rc.T; s.head = s.neck+s.rc@(B['head']-B['neck']); s.rk = s.rc@eu(np.array(P['head'])); s.top = s.head+s.rk@np.array([0, .16, -.02]); s.mid = s.ch+s.rc@(R.mid-B['chest']); s.sh = [s.ch+s.rc@(B[k]-B['chest']) for k in ('arm_l', 'arm_r')]; s.hp = [s.hip+s.rh@(B[k]-B['hips']) for k in ('leg_l', 'leg_r')]
# ------------------------------------------------------------------ Kurven
V3 = ['hips', 'hips_rot', 'spine', 'chest', 'head', 'hand_l', 'hand_r', 'blade', 'blade_l']; V2 = ['knees', 'grip', 'move']; V4 = ['foot_l', 'foot_r']; V1 = ['roll', 'elbow_l', 'elbow_r', 'two', 'zwei', 'yaw', 'hoch']
NEUTRAL = dict(hips=[0, 0, 0], hips_rot=[0, 0, 0], spine=[0, 0, 0], chest=[0, 0, 0], head=[0, 0, 0], hand_l=[-.26, -.56, -.04], hand_r=[.26, -.56, -.04], blade=[0, 0, -1], blade_l=[0, 0, -1], knees=[0, 0], grip=[.35, .35], move=[0, 0], foot_l=[-.11, 0, 0, 8], foot_r=[.11, 0, 0, -8], roll=0, elbow_l=0, elbow_r=0, two=0, zwei=0, yaw=0, hoch=0)
# Wer führt, wer kommt nach (Sekunden bei lag = 1)
LAG = dict(hips=-.022, hips_rot=-.026, spine=-.010, chest=.004, head=-.012, hand_r=.012, hand_l=.014, blade=.026, blade_l=.026, elbow_l=.006, elbow_r=.006)
def pchip(T, Y, vv, t, ueber=.18):
    """monotone Kurve mit etwas Überschwingen. T (n), Y (n, k), vv (n) Tempo je Schlüssel, t (m)"""
    n = len(T)
    if n == 1: return np.repeat(Y, len(t), 0)
    h = np.diff(T)[:, None]; d = np.diff(Y, axis=0)/h; m = np.zeros_like(Y)
    for i in range(1, n-1):
        a, b = d[i-1], d[i]; w1, w2 = 2*h[i]+h[i-1], h[i]+2*h[i-1]
        with np.errstate(all='ignore'): hm = np.where(a*b > 0, (w1+w2)/(w1/np.where(a == 0, 1, a)+w2/np.where(b == 0, 1, b)), 0)
        cr = (a*h[i]+b*h[i-1])/(h[i]+h[i-1]); g = np.minimum(np.abs(a), np.abs(b))*3; cr = np.clip(cr, -np.maximum(g, np.abs(hm)), np.maximum(g, np.abs(hm))); m[i] = (hm+(cr-hm)*ueber*2)*vv[i]
    i = np.clip(np.searchsorted(T, t, 'right')-1, 0, n-2); hh = h[i]; u = np.clip((t-T[i])[:, None]/hh, 0, 1); u2, u3 = u*u, u*u*u
    return Y[i]*(2*u3-3*u2+1)+m[i]*hh*(u3-2*u2+u)+Y[i+1]*(-2*u3+3*u2)+m[i+1]*hh*(u3-u2)
def kugel(T, D, vv, t):
    """Richtungen: weite Bögen erst teilen, dann weich verbinden"""
    TT, DD, VV = [T[0]], [nz(D[0])], [vv[0]]
    for i in range(1, len(T)):
        a, b = DD[-1], nz(D[i]); w = math.degrees(math.acos(np.clip(a@b, -1, 1))); k = int(w//50)
        for j in range(1, k+1): TT.append(T[i-1]+(T[i]-T[i-1])*j/(k+1)); DD.append(slerp(a, b, j/(k+1))); VV.append(1)
        TT.append(T[i]); DD.append(b); VV.append(vv[i])
    # Zwischenpunkte sollen dem Tempo der Enden folgen, nicht gleichmäßig laufen
    Y = pchip(np.array(TT), np.array(DD), np.array(VV), t); return Y/np.linalg.norm(Y, axis=1)[:, None].clip(1e-6)

def lies(fig):
    d = tomllib.load(open(os.path.join(W, 'art', 'posen', fig+'.toml'), 'rb')); return d.pop('_posen', {}), d
def posen_von(P, name):
    if isinstance(name, str): q = dict(P[name]); b = posen_von(P, q.pop('p')) if 'p' in q else dict(NEUTRAL); b.update(q); return b
def backen(fig, name, c, posen, clips, lint=None):
    """liefert dt-Raster: Liste von Posen (Engine-Schlüssel) und Zeiten"""
    o = FIG[fig]; R = o.setdefault('rig', Rig(o['modell'])); K = []
    b = c.get('base'); cur = dict(NEUTRAL) if b is None else posen_von(posen, b) if b in posen else None
    if cur is None: cur = dict(letzte(fig, b, posen, clips, erste=True))
    vv, stoss, gegeben = [], [], []
    for k in c['key']:
        k = dict(k); voll = 'p' in k; bad = set(k)-set(NEUTRAL)-{'t', 'p', 'v', 'stoss'}
        if bad: raise SystemExit(f'{fig}/{name}: unbekannt {bad}')
        if 'p' in k: mv, yw, ho = cur['move'], cur['yaw'], cur['hoch']; cur = posen_von(posen, k.pop('p')); cur['move'], cur['yaw'], cur['hoch'] = mv, yw, ho
        vv.append(k.pop('v', 1.)); s = k.pop('stoss', 0); t = k.pop('t'); stoss.append((t, s)) if s else None; gegeben.append(set(NEUTRAL) if voll else set(k)); cur = {**cur, **k}; K.append((t, cur))
    T = np.array([t for t, _ in K], float); vv = np.array(vv, float); L = T[-1]
    if (np.diff(T) <= 0).any(): raise SystemExit(f'{fig}/{name}: Zeiten steigen nicht')
    n = max(int(round(L*HZ)), 1); t = np.linspace(0, L, n+1) if L > 0 else np.zeros(1); lag = c.get('lag', o['lag']); loop = c.get('loop', False); out = {}
    if len(K) == 1: t = np.zeros(1)
    ex = lambda f: np.array([np.atleast_1d(np.asarray(q[f], float)) for _, q in K])
    def zeit(f): d = LAG.get(f, 0)*lag; s = t-d; e = np.clip((L-t)/.12, 0, 1)*np.clip(t/.08, 0, 1); return np.clip(t-d*e, 0, L) if not loop else np.clip(s, 0, L)
    if loop:  # Schleife: Schlüssel davor und danach anhängen
        TT = np.concatenate([T[:-1]-L, T, T[1:]+L]); VV = np.concatenate([vv[:-1], vv, vv[1:]])
    for f in NEUTRAL:
        Y = ex(f)
        if f in V4: continue
        TA, YA, VA = (TT, np.concatenate([Y[:-1], Y, Y[1:]]) if f not in ('move', 'yaw') else np.concatenate([Y[:-1]-Y[-1]+Y[0], Y, Y[1:]+Y[-1]-Y[0]]), VV) if loop else (T, Y, vv)
        s = t-LAG.get(f, 0)*lag if loop else zeit(f)
        if f in ('hand_l', 'hand_r'): r = np.linalg.norm(YA, axis=1); out[f] = kugel(TA, YA, VA, s)*pchip(TA, r[:, None], VA, s)
        elif f in ('blade', 'blade_l'): out[f] = kugel(TA, YA, VA, s)
        else: out[f] = pchip(TA, YA, VA, s, 0 if f in ('move', 'hoch', 'two', 'zwei') else .18)
    N = len(t)
    # Nachfedern
    for ts, k in stoss:
        q = np.maximum(t-ts, 0); w = k*np.exp(-q*8.5)*np.sin(q*2*np.pi*3.4)*(t > ts); out['hips'][:, 1] -= .035*w; out['spine'][:, 1] -= 4.5*w; out['head'][:, 1] += 5*w; out['hand_r'][:, 1] += .030*w; out['hand_l'][:, 1] += .030*w
    # Leben: langsames Zittern, am Anfang und Ende null
    le = c.get('leben', 1.)*(np.clip(t/.15, 0, 1)*np.clip((L-t)/.15, 0, 1) if L > 0 and not loop else np.zeros(N)); sd = sum(map(ord, name))
    for i, (f, a) in enumerate((('hips', .0035), ('hips_rot', .55), ('spine', .5), ('chest', .6), ('head', .9), ('hand_r', .004), ('hand_l', .005))):
        for j in range(3): out[f][:, j] += a*le*(np.sin(t*(3.1+.9*j+.37*i)+sd+i*1.7+j*2.3)*.6+np.sin(t*(7.3+1.1*j+.6*i)+sd*2+i+j)*.4)
    # Füße: in der Welt verankern, Schritte kurz vor dem Schlüssel
    FQ = {}; geht = {}   # welcher Fuß setzt in welchem Abschnitt um: erst links, dann rechts, nie beide zugleich, wenn Zeit ist
    for f in V4:
        Y = ex(f); mv, yw = ex('move'), ex('yaw')[:, 0]; w = np.array([np.append(ry(yw[i])@Y[i, :3]+[mv[i, 0], 0, -mv[i, 1]], Y[i, 3]+yw[i]) for i in range(len(K))])
        if c.get('frei') or loop or len(K) == 1:
            s = t; q = pchip(TT, np.concatenate([Y[:-1], Y, Y[1:]]), VV, s) if loop else pchip(T, Y, vv, s)
            FQ[f] = np.array([np.append(ry(out['yaw'][i, 0])@q[i, :3], q[i, 3]+out['yaw'][i, 0]) for i in range(N)]); continue
        for i in range(1, len(K)):
            if f not in gegeben[i]: w[i] = w[i-1]
        G = np.zeros((N, 4)); last = w[0].copy(); G[:] = last; ende_ = 0.; D = o['schritt']/c.get('tempo', 1)
        for i in range(1, len(K)):
            d = np.linalg.norm((w[i]-last)[[0, 2]]); dy = abs(w[i, 3]-last[3]); m = t >= T[i-1]
            if d < .045 and dy < 12 and abs(w[i, 1]-last[1]) < .02: continue
            if d < .16 and dy < 36 and abs(w[i, 1]-last[1]) < .02:     # kleines Nachrutschen
                u = np.clip((t-T[i-1])/(T[i]-T[i-1]), 0, 1)[:, None]; G[m] = (last+(w[i]-last)*(u*u*(3-2*u)))[m]
            else:
                if f == 'foot_l': geht[i] = (last.copy(), w[i].copy())
                sp = 0.
                if f == 'foot_l' and T[i]-T[i-1] > 1.45*D:
                    Yr = K[i][1]['foot_r']; Yv = K[i-1][1]['foot_r']; mx = K[i][1]['move'][1]-K[i-1][1]['move'][1]
                    if math.hypot(Yr[0]-Yv[0], Yr[2]-Yv[2]-mx) > .16 or abs(Yr[3]-Yv[3]) > 36: sp = min(D, T[i]-T[i-1]-D)
                a = max(T[i-1] if f in gegeben[i-1] else ende_, min(T[i-1], T[i]-D*.8), T[i]-D-.03)-sp; a = max(a, T[i-1]) if sp else a; e = max(min(T[i], a+D), a+.05); u = np.clip((t-a)/(e-a), 0, 1); q = u*u*(3-2*u); k = t >= a; xz = np.clip((t-a)/.034, 0, 1)
                g = last+(w[i]-last)*xz[:, None]; g[:, 1] = last[1]+(w[i, 1]-last[1])*q; G[k] = g[k]
                # Gewicht aufs andere Bein, solange dieser Fuß in der Luft ist
                an = FQ.get('foot_l') if f == 'foot_r' else None; sx = -1 if f == 'foot_r' else 1; z = np.sin(np.pi*u)*(u < 1)*(t >= a); out['hips'][:, 0] += .028*sx*z; out['hips_rot'][:, 2] += 1.6*sx*z
            last = w[i].copy(); ende_ = T[i]
        mv = out['move']; FQ[f] = np.array([np.append(G[i, :3]-[mv[i, 0], 0, -mv[i, 1]], G[i, 3]) for i in range(N)])
    # Körperdrehung und -höhe
    for i in range(N):
        a = out['yaw'][i, 0]
        if a: r = ry(a); [out[f].__setitem__(i, r@out[f][i]) for f in ('hips', 'hand_l', 'hand_r', 'blade', 'blade_l')]; out['hips_rot'][i, 0] += a
        out['hips'][i, 1] += out['hoch'][i, 0]
    gr = c.get('griff', o['griff']); w0, w1 = o['waffe']; rutsch = None; pr = []
    FE = {}
    for f in V4:
        W_ = np.array([np.append(FQ[f][i][:3]+[out['move'][i, 0], 0, -out['move'][i, 1]], FQ[f][i][3]) for i in range(N)]); E = W_.copy()
        if not c.get('frei'):
            st = W_[0].copy(); fr = st.copy(); u = 1.
            for i in range(N):
                w_ = W_[i]; li = 0
                if u < 1: u = min(u+1/HZ/o['schritt'], 1); q = u*u*(3-2*u); st = fr+(w_-fr)*q; li = min(math.sin(u*math.pi)*(.05+.18*np.linalg.norm((w_-fr)[[0, 2]])), .16)
                elif math.hypot(st[0]-w_[0], st[2]-w_[2]) > .17 or abs((st[3]-w_[3]+180) % 360-180) > 38: fr = st.copy(); u = 0.
                E[i] = st; E[i, 1] = w_[1]+li
        FE[f] = np.array([np.append(E[i, :3]-[out['move'][i, 0], 0, -out['move'][i, 1]], E[i, 3]) for i in range(N)])
    A = []
    for i in range(N):
        P = {f: (out[f][i].copy() if f in out else FQ[f][i].copy()) for f in NEUTRAL}; P['zeig'] = {f: FE[f][i] for f in V4}; g = Lage(R, P)
        # Hüfte senken, bis beide Beine reichen
        if not c.get('frei'):
            tief = 0
            for k, f in enumerate(V4):
                F = P['zeig'][f]; an = np.array([F[0], F[1]+R.ank, F[2]]); d = g.hp[k]-an; hz = math.hypot(d[0], d[2]); mx = (R.ba+R.bb)*.985; hm = math.sqrt(max(mx*mx-min(hz, mx*.9)**2, 0)); tief = max(tief, d[1]-hm)
            if tief > 0: P['hips'][1] -= min(tief, .16); g = Lage(R, P)
        for k, f in enumerate(('hand_l', 'hand_r')):   # Hände höchstens so weit, wie der Arm reicht
            v = g.mid+P[f]-g.sh[k]; l = np.linalg.norm(v); mx = (R.la+R.lb)*.985; so = mx*.93
            if l > so: P[f] = g.sh[k]+v/l*(so+(mx-so)*(1-math.exp(-(l-so)/(mx-so))))-g.mid
        bl = nz(P['blade']); hand = g.mid+P['hand_r']
        # Klinge nicht in den Boden, Spitze wie Fuß des Schafts
        for ende in (w1, w0):
            y = hand[1]+bl[1]*ende
            if y < .012 and abs(ende) > .2:
                s = np.clip((.012-hand[1])/ende, -1, 1); q = np.array([bl[0], 0, bl[2]]); q = nz(q) if np.linalg.norm(q) > 1e-3 else np.array([0, 0, -1.]); bl = q*math.sqrt(1-s*s)+np.array([0, s, 0])
        P['blade'] = bl; z = P['zwei'][0]; los_ = los_ if i else 1.
        if z > .001:
            best = None
            for a in np.linspace(.16, .62, 24):
                h = hand-bl*a; q = np.linalg.norm(h-g.sh[0])/(R.la+R.lb); ko = (max(q-.93, 0)*30)**2+(max(.35-q, 0)*12)**2+((a-gr)*3)**2+(0 if rutsch is None else ((a-rutsch)*14)**2)
                if best is None or ko < best[0]: best = (ko, a, h, q)
            los = float(np.clip((1.12-best[3])/.14, 0, 1)); los = los if A == [] else los_+np.clip(los-los_, -.12, .12); los_ = los; z = z*los   # Hand löst sich, wenn sie nicht mehr hinkommt
            rutsch = best[1] if rutsch is None else rutsch+(best[1]-rutsch)*.35; h = hand-bl*rutsch; P['hand_l'] = P['hand_l']+(h-g.mid-P['hand_l'])*z; P['blade_l'] = slerp(P['blade_l'], bl, z); P['grip'][0] += (1-P['grip'][0])*z
        A.append(P)
        if lint is not None:
            r = np.linalg.norm(hand-g.sh[1])/(R.la+R.lb); l = np.linalg.norm(g.mid+P['hand_l']-g.sh[0])/(R.la+R.lb)
            if r > 1.03: pr.append((t[i], 'Arm rechts zu kurz %.2f' % r))
            if l > 1.04 and P['two'][0] < .5: pr.append((t[i], 'Arm links zu kurz %.2f' % l))
            for k, f in enumerate(V4):
                q = np.linalg.norm(g.hp[k]-P['zeig'][f][:3]-[0, R.ank, 0])/(R.ba+R.bb)
                if q > 1.10 and not c.get('frei'): pr.append((t[i], 'Bein %s zu kurz %.2f' % ('lr'[k], q)))
            a0, a1 = hand+bl*.12, hand+bl*w1
            for nam, p0, p1, rr in (('Rumpf', g.hip, g.ch, .13), ('Kopf', g.head, g.top, .09)):
                s = np.linspace(0, 1, 9)[:, None]; X = a0+(a1-a0)*s; Y = p0+(p1-p0)*s; dd = np.linalg.norm(X[:, None]-Y[None], axis=2).min()
                if dd < rr: pr.append((t[i], 'Klinge im %s %.2f' % (nam, dd)))
    if pr:
        grp = {}
        for a, m in pr: k = m.rsplit(' ', 1)[0]; grp.setdefault(k, []).append((a, m))
        for k, v in grp.items(): lint.append(f'{name}: {v[0][0]:.2f}–{v[-1][0]:.2f} s {k} (bis {v[len(v)//2][1].rsplit(" ", 1)[1]})')
    return t, A
def letzte(fig, name, posen, clips, erste=False): c = clips[name]; k = c['key'][0]; b = c.get('base'); p = posen_von(posen, b) if b in posen else dict(NEUTRAL); p.update({a: v for a, v in k.items() if a in NEUTRAL}); return p
# ------------------------------------------------------------------ Schreiben
AUS = ['hips', 'hips_rot', 'spine', 'chest', 'head', 'hand_l', 'hand_r', 'elbow_l', 'elbow_r', 'blade', 'blade_l', 'roll', 'two', 'grip', 'foot_l', 'foot_r', 'knees', 'move']
TOL = dict(hips=.0022, hips_rot=.45, spine=.45, chest=.45, head=.7, hand_l=.0045, hand_r=.0035, elbow_l=2, elbow_r=2, blade=.012, blade_l=.03, roll=2, two=.03, grip=.06, foot_l=.006, foot_r=.006, knees=2, move=.006)
ST = dict(hips=4, hand_l=3, hand_r=3, blade=3, blade_l=2, move=3, foot_l=3, foot_r=3, two=2, grip=2)
def ausduennen(t, A):
    M = np.array([np.concatenate([np.atleast_1d(P[f]) for f in AUS]) for P in A]); tol = np.concatenate([np.full(len(np.atleast_1d(A[0][f])), TOL[f]) for f in AUS]); keep = [0]; i = 0; n = len(t)
    while i < n-1:
        j = min(i+1, n-1); best = j
        while j < n and j-i <= 14:
            u = ((t[i:j+1]-t[i])/(t[j]-t[i]))[:, None]; e = np.abs(M[i:j+1]-(M[i]+(M[j]-M[i])*u))/tol
            if e.max() <= 1: best = j; j += 1
            else: break
        i = best; keep.append(i)
    return keep
def zahl(v, s): x = round(float(v), s); return ('%g' % x) if x != 0 else '0'
def text(name, c, t, A):
    s = [f'[{name}]'];
    for k in ('loop', 'upper'):
        if c.get(k): s.append(f'{k} = true')
    def um(P): return tuple(int(math.floor((x+180)/360)) for x in (P['hips_rot'][0], P['hips_rot'][1], P['foot_l'][3], P['foot_r'][3]))
    def klapp(P, n): P = {k: v.copy() for k, v in P.items() if k != 'zeig'}; P['hips_rot'][0] -= 360*n[0]; P['hips_rot'][1] -= 360*n[1]; P['foot_l'][3] -= 360*n[2]; P['foot_r'][3] -= 360*n[3]; return P
    U = [um(P) for P in A]; keep = sorted(set(ausduennen(t, A)) | {j for i in range(1, len(A)) if U[i] != U[i-1] for j in (i-1, i)}); s.append('key = ['); last = {}; folge = []
    for i in keep:
        if i and U[i] != U[i-1]: folge.append((i, t[i]-.0004, klapp(A[i], U[i-1])))
        folge.append((i, t[i], klapp(A[i], U[i])))
    for i, ti, P in folge:
        q = [f't = {zahl(ti, 4)}']
        if i: q.append('ease = "linear"')
        elif c.get('frei'): q.append('exact = 1')
        for f in AUS:
            v = np.atleast_1d(P[f]); d = ST.get(f, 1); x = zahl(v[0], d) if len(v) == 1 else '['+', '.join(zahl(a, d) for a in v)+']'
            if f in V4: x = '['+', '.join(zahl(a, 3) for a in v[:3])+', '+zahl(v[3], 0)+']'
            if last.get(f) != x and not (i == 0 and np.allclose(v, NEUTRAL[f])): q.append(f'{f} = {x}')
            last[f] = x
        s.append('  { '+', '.join(q)+' },')
    s.append(']')
    if c.get('event'): s.append('event = ['+', '.join('{ t = %s, name = "%s"%s }' % (zahl(e[0], 3), e[1], ', value = %s' % e[2] if len(e) > 2 else '') for e in c['event'])+']')
    return '\n'.join(s), len(keep)
def alles(fig):
    posen, clips = lies(fig); L = []; s = [f'# Gebacken mit art/bewegung.py aus art/posen/{fig}.toml. Nicht von Hand ändern: Quelle ändern, dann python art/bewegung.py {fig}']; nk = 0
    for n, c in clips.items(): t, A = backen(fig, n, c, posen, clips, L); x, k = text(n, c, t, A); s.append(x); nk += k
    p = os.path.join(SPIEL, 'anims', fig+'.toml')
    # Was von Hand am Ende steht, bleibt
    alt = open(p, encoding='utf8').read() if os.path.exists(p) else ''; rest = alt[alt.index('\n# Von Hand:'):] if '\n# Von Hand:' in alt else ''
    open(p, 'w', encoding='utf8', newline='\n').write('\n'.join(s)+'\n'+rest); print(f'{fig}: {len(clips)} Bewegungen, {nk} Schlüssel, {os.path.getsize(p)/1e3:.0f} kB'); return L
# ------------------------------------------------------------------ Bogen: einfache Figur, schattiert nach Tiefe
def koerper(R, P):
    """Kapseln (a, b, r0, r1, Farbe)"""
    g = Lage(R, P); u = 1; C = []; f = lambda *a: C.append(a); haut = (196, 168, 140); st = (120, 126, 138); le = (92, 74, 60); rot = (150, 60, 52)
    f(g.hip, g.sp, .135, .125, st); f(g.sp, g.ch, .125, .15, st); f(g.ch, g.neck, .15, .06, st); f(g.neck, g.head, .055, .06, haut); f(g.head+g.rk@np.array([0, .03, -.01]), g.top, .085, .085, haut); f(g.head+g.rk@np.array([0, .07, -.06]), g.head+g.rk@np.array([0, .05, -.125]), .03, .015, rot)
    f(g.sh[0], g.sh[1], .07, .07, st); hand = [None, None]
    for k in (1, 0):
        s = -1 if k == 0 else 1; t = g.mid+P['hand_l' if k == 0 else 'hand_r']; bl = nz(P['blade_l' if k == 0 else 'blade'])
        if k == 0 and P['two'][0] > 0: t = t+(hand[1]-nz(P['blade'])*.115-t)*P['two'][0]
        e = math.radians(P['elbow_l' if k == 0 else 'elbow_r'][0]*s); c, q = math.cos(e), math.sin(e); po = np.array([s*.45, -.75, .55]); po = np.array([c*po[0]-q*po[1], q*po[0]+c*po[1], po[2]]); el, wr = two_bone(g.sh[k], t, R.la, R.lb, po); hand[k] = wr; col = (150, 110, 84) if k else (84, 110, 150); f(g.sh[k], el, .055, .045, col); f(el, wr, .045, .034, col); f(wr, wr+nz(wr-el)*.08, .04, .035, le)
    fus = []
    for k, n in enumerate(V4):
        s = -1 if k == 0 else 1; F = P['zeig'][n]; Y = ry(F[3]); an = np.array([F[0], F[1]+R.ank, F[2]]); po = Y@ry(-P['knees'][k]*s)@np.array([0, .25, -1.])*.65+g.rh@np.array([0, 0, -1.])*.35; kn, a = two_bone(g.hp[k], an, R.ba, R.bb, po); col = (150, 110, 84) if k else (84, 110, 150); f(g.hp[k], kn, .085, .06, col); f(kn, a, .058, .042, col); f(a+Y@np.array([0, -.03, .06]), a+Y@np.array([0, -.05, -.15]), .04, .032, le); fus.append(a)
    return g, C, hand
def bogen(fig, namen, n=12, sicht=(35, 90), px=170):
    from PIL import Image, ImageDraw
    posen, clips = lies(fig); o = FIG[fig]; Z = []
    for name in namen:
        t, A = backen(fig, name, clips[name], posen, clips, []); R = o['rig']; w0, w1 = o['waffe']; idx = np.unique(np.linspace(0, len(t)-1, n).round().astype(int)) if len(t) > 1 else [0]; ev = clips[name].get('event', [])
        W0 = [(koerper(R, P), P) for P in A]; bahn = [(k[2][1]+np.array([P['move'][0], 0, -P['move'][1]])+nz(P['blade'])*w1) for k, P in W0]
        for s in sicht:
            c, q = math.cos(math.radians(s)), math.sin(math.radians(s)); H = int(px*1.45); B = Image.new('RGB', (px*n, H), (38, 40, 44)); D = ImageDraw.Draw(B); sc = px/2.5
            pj = lambda p, m, i: (i*px+px/2+((p[0]-m[0])*c+(p[2]-m[2])*q)*sc, H-26-p[1]*sc)
            tf = lambda p: (p[2]*c-p[0]*q)
            for i, k in enumerate(idx):
                (g, C, hand), P = W0[k]; m = np.array([P['move'][0], 0, -P['move'][1]]); D.line([(i*px, H-26), (i*px+px, H-26)], fill=(70, 72, 78)); z0 = np.zeros(3)
                an = any(e[1] == 'an' and e[0] <= t[k] for e in ev) and not any(e[1] == 'aus' and e[0] < t[k] for e in ev)
                L = []
                for a, b, r0, r1, col in C: L.append((tf((a+b)/2), 'k', a, b, r0, r1, col))
                bl = nz(P['blade']); h = hand[1]; L.append((tf(h+bl*.5), 's', h+bl*w0, h+bl*w1*.5, .014, .014, (170, 150, 90))); L.append((tf(h+bl*.7), 's', h+bl*w1*.5, h+bl*w1, .03, .008, (255, 120, 90) if an else (225, 230, 235)))
                tr = [pj(bahn[j]-m, z0, i) for j in range(max(0, k-14), k+1)]
                if len(tr) > 1: D.line(tr, fill=(90, 150, 120), width=2)
                for d, art, a, b, r0, r1, col in sorted(L, key=lambda x: x[0]):
                    f_ = .72+.28*np.clip(d/.5+.5, 0, 1); col = tuple(int(x*f_) for x in col); pa, pb = np.array(pj(a, z0, i)), np.array(pj(b, z0, i)); ra, rb = r0*sc, r1*sc; e = pb-pa; ll = np.linalg.norm(e); nn = np.array([-e[1], e[0]])/max(ll, 1e-6); po = [tuple(pa+nn*ra), tuple(pb+nn*rb), tuple(pb-nn*rb), tuple(pa-nn*ra)]
                    D.polygon(po, fill=col); [D.ellipse([x[0]-r, x[1]-r, x[0]+r, x[1]+r], fill=col) for x, r in ((pa, ra), (pb, rb))]; D.line([po[0], po[1]], fill=tuple(int(x*.6) for x in col)); D.line([po[2], po[3]], fill=tuple(int(x*.6) for x in col))
                D.text((i*px+4, 3), '%.2f' % t[k], fill=(230, 230, 230)); [D.text((i*px+40, 3), e[1], fill=(255, 190, 90)) for e in ev if abs(e[0]-t[k]) < t[-1]/n/2]; D.text((i*px+4, H-14), 'm %.2f' % P['move'][1], fill=(120, 120, 120))
            D.text((px*n-150, H-14), f'{name} {s} Grad', fill=(255, 255, 255)); Z.append(B)
    out = Image.new('RGB', (Z[0].width, sum(z.height+3 for z in Z))); y = 0
    for z in Z: out.paste(z, (0, y)); y += z.height+3
    p = os.path.join(W, 'cache', 'bogen'); os.makedirs(p, exist_ok=True); p = os.path.join(p, f'{fig}_{namen[0]}.png'); out.save(p); print(p)
if __name__ == '__main__':
    a = sys.argv[1:]; fig = a[0]
    if len(a) > 1 and a[1] == 'bild':
        n = 12; r = a[2:]
        if '-n' in r: k = r.index('-n'); n = int(r[k+1]); r = r[:k]+r[k+2:]
        bogen(fig, r, n)
    else: print('\n'.join(alles(fig)) or 'keine Auffälligkeiten')
