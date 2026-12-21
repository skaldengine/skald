"""Stellt die Szene von Weltenflug zusammen -> games/weltenflug/scenes/weltenflug.toml.  python art/welt.py
Lage von Fluss, Wegen und Häusern kommt aus plan.py, der Tempel aus der Arena von Winterwacht."""
import os, tomllib, numpy as np
from plan import *
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); R = np.random.RandomState(12); O = []
def val(v):
    if isinstance(v, bool): return str(v).lower()
    if isinstance(v, str): return '"%s"' % v
    if isinstance(v, (int, float, np.floating, np.integer)): return ('%.3f' % v).rstrip('0').rstrip('.') if float(v) != int(v) else str(int(v))
    if isinstance(v, dict): return '{ '+', '.join('%s = %s' % (k, val(x)) for k, x in v.items())+' }'
    return '['+', '.join(val(x) for x in v)+']'
def block(kind, **k): O.append('[[%s]]\n' % kind+'\n'.join('%s = %s' % (a, val(b)) for a, b in k.items() if b is not None)+'\n')
def ent(model, x, z, yaw=0, y=0, **k):
    k.setdefault('ground', True); k.setdefault('snow', .7); block('entity', model=model, pos=[x, y, z], rot=yaw if isinstance(yaw, list) else [yaw, 0, 0], **k)
def titel(t): O.append('# ---------------- '+t+'\n')
def dreh(x, z, a): a = np.radians(a); return x*np.cos(a)+z*np.sin(a), -x*np.sin(a)+z*np.cos(a)     # um y wie in der Engine

O.append('''# Von art/welt.py erzeugt. Änderungen hier wirken sofort, gehen aber beim nächsten Lauf des Skripts verloren.
[env]
sun_angle = 352
sun_height = 25
sun_strength = 8.0
sun_color = [1.0, 0.72, 0.47]
sun_size = 1.6
moon = false
sky = 0.78
clouds = 0.42
aurora = 0.05
fog = 0.0014
fog_height = 16
exposure = 1.0
contrast = 1.2
snow_cover = 0.6
snowfall = 0.35
wind = 0.8
zenith = [0.040, 0.115, 0.330]
horizon = [0.34, 0.40, 0.54]

[camera]
pos = [34, 30, 200]
target = [10, 4, 60]
fov = 52
''')
titel('Tal')
for n, m in (('boden', 'tal'), ('eis', 'flusseis'), ('berge', 'talberge')): block('entity', name=n, model=m, snow=.02 if m == 'flusseis' else None)
bx, bz, bl = BRUECKE; block('entity', name='bruecke', model='bruecke', pos=[bx, 0, bz], snow=.55)
titel('Dorf')
GR = {'haus0': (8.4, 5.8, 2.75, -1.3), 'haus1': (5.6, 4.8, 2.45, 1.1), 'haus2': (10.6, 7.0, 3.35, 0)}; KA = {'haus0': (1.9, -.2, 6.75), 'haus1': (-1.3, .1, 6.25), 'haus2': (-2.8, .3, 8.2)}
LA = dict(color=[1, .47, .16], radius=.12, flicker=.12)
for i, (m, x, z, a) in enumerate(HAEUSER):
    L, W, H, t = GR[m]; lx = {'haus0': 1.5, 'haus1': -1.2, 'haus2': -3.0}[m]
    ent(m, x, z, a, y=.10, name='haus_%d' % i, glow=1, tags=['haus'], collider=dict(shape='box', size=[L/2, H/2+.8, W/2], offset=[0, H/2+.8, 0]), light=dict(pos=[lx, 1.6, W/2+(1.1 if m != 'haus2' else 2.0)], power=3.2, range=8, **{**LA, 'radius': .35}))
def lampe(x, z, a, p=6.0): ent('laterne', x, z, a, glow=1, tags=['laterne'], light=dict(pos=[.62, 2.06, 0], power=p, range=13, **LA))
W = spline(WEG, .5); T = np.gradient(W, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; hp = np.array([[h[1], h[2]] for h in HAEUSER])
for k, zz in enumerate((37, 19, 1, -10, -24, -38, -54, -70)):
    i = np.argmin(np.abs(W[:, 1]-zz)+(W[:, 0] > 14)*99); s = 1 if k % 2 else -1; p = W[i]+np.array([-T[i, 1], T[i, 0]])*2.7*s; to = W[i]-p; lampe(p[0], p[1], np.degrees(np.arctan2(-to[1], to[0])))
for sx, sz in ((-1, -1), (-1, 1), (1, -1), (1, 1)): lampe(bx+sx*(bl+2.6), bz+sz*2.9, 90*sz, 5)
lampe(-17, 12.9, 90); lampe(-33.2, 8.0, -90); lampe(14.6, -1.6, 90)
px, pz, pr = PLATZ
ent('campfire', px, pz, 20, name='feuer', glow=1, snow=0, fire=dict(pos=[0, .05, 0], scale=1.15, power=15))
for a, d in ((25, 2.5), (150, 2.4), (262, 2.6)): ent('sitzstamm', px+d*np.cos(np.radians(a)), pz+d*np.sin(np.radians(a)), 90-a, snow=.4)
ent('brunnen', 2.2, 14.6, 25, collider=dict(shape='cylinder', size=[1.1, .5], offset=[0, .5, 0]))
ent('stand0', -11.4, 3.6, 62, name='stand_0'); ent('stand1', 1.9, 1.2, -100, name='stand_1')
ent('karren', -8.0, 16.6, [38, 0, 0]); ent('karren', 6.6, -4.4, [200, 0, 0]); ent('karren', 45.5, 59.6, [15, 0, 0])
KRAM = [('fass', -9.0, 4.9), ('fass', -9.6, 4.4), ('kiste', -10.0, 1.6), ('kiste', 3.8, 3.0), ('fass', 4.0, -.5), ('kiste', 3.6, -.9)]
for i, (m, x, z, a) in enumerate(HAEUSER):
    L, WW, H, t = GR[m]
    for _ in range(3+i % 3):
        s = R.choice([-1, 1]); u = R.uniform(-.38, .45)*L; q = R.rand()
        if abs(u-t) < 1.3: u = t+1.9
        lx, lz = (u, WW/2+.62) if q < .5 and m != 'haus2' else (s*(L/2+.68), R.uniform(-.4, .4)*WW); dx, dz = dreh(lx, lz, a); KRAM.append((R.choice(['fass', 'kiste', 'fass']), x+dx, z+dz))
    dx, dz = dreh(-np.sign(t or 1)*0-L/2-1.0, -.4, a); ent('woodpile', x+dx, z+dz, a+90, snow=.3) if i % 2 == 0 else None
for m, x, z in KRAM: ent(m, x, z, R.uniform(0, 360), scale=R.uniform(.85, 1.1))
# Zäune: am Weg entlang, an den Höfen und am Ufer
def zaun(P, luecke=()):
    q = spline(P, 3.2)
    for i in range(len(q)-1):
        if i in luecke: continue
        c, d = (q[i]+q[i+1])/2, q[i+1]-q[i]; ent('zaun%d' % (i % 2), c[0], c[1], np.degrees(np.arctan2(-d[1], d[0]))+R.uniform(-2, 2), scale=np.linalg.norm(d)/3.2)
zaun([(17, 47.5), (9, 44.5), (6.8, 38), (3.6, 32)]); zaun([(15.5, 22), (18, 12), (18.4, 3)]); zaun([(-20.5, 24.5), (-28, 25.5), (-36, 24)]); zaun([(-5.5, -9), (-6.2, -20), (-3.8, -29)]); zaun([(4.2, -20), (6.0, -29), (7.6, -40), (7.5, -52)], (2,)); zaun([(-46, 12), (-45, -4), (-36, -7)]); zaun([(44, 63), (52, 72), (53, 90), (55.5, 108)])
titel('Turm und Burg')
tx, tz, th, _ = TURM; ent('turm', tx, tz, 100, name='turm', glow=1, light=dict(pos=[0, 13.4, 0], power=22, range=26, **{**LA, 'radius': .3})); ent('schale', tx, tz, 0, y=11.25, glow=1, fire=dict(pos=[0, 1.2, 0], scale=1.1, power=14)) if 0 else None
ax, az, ah, _ = BURG; block('entity', name='burg', model='burg', pos=[ax, ah+.2, az], rot=[-28, 0, 0], glow=1, snow=.75)
titel('Tempel: die Arena aus Winterwacht')
A = tomllib.load(open(ROOT+'/games/winterwacht/scenes/winterwacht.toml', 'rb')); x0, z0, h0 = TEMPEL
for e in A['entity']:
    p = e.get('pos', [0, 0, 0])
    if e.get('character') or e.get('model') in (None, 'terrain', 'mountains', 'sword') or p[2] > 18: continue
    e = dict(e); e['pos'] = [p[0]+x0, p[1]+(0 if e.get('ground') else h0), p[2]+z0]; e.pop('tags', None); e['name'] = 't_'+e['name'] if e.get('name') else None
    if e['model'] in ('bannkreis',) or 'menhir' in e['model']: e['glow'] = 1.0
    block('entity', **e)
block('entity', name='schwert', model='sword', pos=[x0, h0+1.43, z0], rot=[0, 0, -90], glow=1.6, snow=0, light=dict(pos=[0, 0, 0], color=[.3, .7, 1.0], power=6, radius=.2, range=9))
titel('Wald, Felsen, Bewuchs')
f = [[float(fluss_x(z)), z] for z in range(-198, 200, 12)]; pl = lambda P: [[float(a), float(b)] for a, b in P]
FREI = [[-4, 8, 22], [-25, 9, 21], [-38, 6, 14], [2, -14, 15], [2, 28, 15], [2, -34, 14], [-9, 38, 9], [x0, z0, 21], [ax, az, 27], [tx, tz, 9], [bx, bz, 15]]
P = [pl(WEG), pl(GASSE), pl(STEG)]
block('scatter', models=['kiefer0', 'kiefer1', 'kiefer2', 'kiefer3'], count=1500, seed=11, radius=[0, 192], scale=[.8, 1.6], sink=.1, tilt=4, align=0, clump=.35, wind=True, spacing=3.0, snow=.8, max_slope=46, avoid=FREI, paths=P+[f], path_width=9.5, collide=.3)
block('scatter', models=['rock0', 'rock1', 'rock2', 'rock3'], count=170, seed=4, radius=[0, 190], scale=[.4, 2.2], max_slope=34, sink=.3, tilt=25, height=[-1.35, -.1], spacing=1.8, avoid=[[bx, bz, 7]], paths=P, path_width=2.6, snow=.85)
block('scatter', models=['rock0', 'rock1', 'rock2', 'rock3'], count=260, seed=9, radius=[20, 195], scale=[.6, 4.5], max_slope=34, sink=.34, tilt=25, height=[.5, 80], clump=.4, spacing=2.4, avoid=FREI, paths=P, path_width=4.5, snow=.85)
block('scatter', models=['shrub0', 'shrub1', 'shrub2'], count=420, seed=7, radius=[0, 120], scale=[1.2, 2.8], clump=.45, wind=True, height=[-.6, 40], avoid=[[px, pz, 9], [x0, z0, 17], [bx, bz, 11]]+[[h[1], h[2], 6.4] for h in HAEUSER], paths=P, path_width=2.6)
block('scatter', models=['grass0', 'grass1', 'grass2'], count=2600, seed=6, center=[2, 10], radius=[0, 95], scale=[.9, 1.9], clump=.6, wind=True, rt=False, height=[-1.0, 14], avoid=[[px, pz, 6]]+[[h[1], h[2], 4.0] for h in HAEUSER], paths=P, path_width=1.7)
block('scatter', models=['peb0', 'peb1', 'peb2', 'peb3'], count=500, seed=5, center=[px, pz], radius=[1.2, 34], scale=[.02, .11], sink=.2, tilt=180, rt=False, avoid=[[h[1], h[2], 4.5] for h in HAEUSER])
block('scatter', models=['truemmer0', 'truemmer1', 'truemmer2', 'truemmer3'], count=44, seed=13, center=[x0, z0], radius=[12.5, 21], scale=[.25, .95], sink=.3, tilt=60, paths=P, path_width=2.4, snow=.8)
block('scatter', models=['eis0', 'eis1'], count=46, seed=24, center=[x0, z0-7.1], radius=[1.8, 5.2], scale=[.05, .20], tilt=22, clump=.35, snow=.3, rt=False)
open(ROOT+'/games/weltenflug/scenes/weltenflug.toml', 'w', encoding='utf8', newline='\n').write('\n'.join(O)); print(len(O), 'Blöcke')
