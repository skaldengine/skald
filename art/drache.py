"""Holt den weißen Drachen aus dem Modellier-Projekt nach cache/art (Modell und Texturen, Normalen in Engine-Richtung).
python art/drache.py <ordner mit models/, textures/, textures_norm_v_unten/>"""
import os, sys, shutil
import leise
W = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'cache', 'art'); Q = sys.argv[1]
shutil.copy2(os.path.join(Q, 'models', 'drache.skraw'), os.path.join(W, 'models', 'drache.skraw')); n = 0
for f in os.listdir(os.path.join(Q, 'textures')):
    if not f.endswith('.png'): continue
    a = os.path.join(Q, 'textures_norm_v_unten', f); shutil.copy2(a if f.endswith('_norm.png') and os.path.exists(a) else os.path.join(Q, 'textures', f), os.path.join(W, 'textures', f)); n += 1
print('Drache geholt,', n, 'Texturen')
# Der Innenkörper unter den Schuppen wird etwas dünner, sonst sticht er auf groben Detailstufen durch
import json, struct, numpy as np
f = os.path.join(W, 'models', 'drache.skraw'); b = bytearray(open(f, 'rb').read()); n = struct.unpack('<I', b[4:8])[0]; h = json.loads(b[8:8+n]); V, T, o = h['verts'], h['tris'], 8+n
P = np.frombuffer(b, '<f4', V*3, o).reshape(V, 3).copy(); N = np.frombuffer(b, '<f4', V*3, o+12*V).reshape(V, 3); e = o+36*V+(8*V if h['skinned'] else 0); t = np.frombuffer(b, '<u4', T*3, e).reshape(T, 3); m = np.frombuffer(b, '<u4', T, e+12*T)
i = np.unique(t[m == h['materials'].index('d_kern')]); r = np.hypot(P[i, 0], P[i, 1]); P[i] -= N[i]*np.where(r < 1.35, .14*r, .07)[:, None]; b[o:o+12*V] = P.astype('<f4').tobytes(); open(f, 'wb').write(b); print('Innenkörper:', len(i), 'Ecken, Radius bis', r.max())

# Haut unter den Schuppen: gleiche Farbe wie die Schuppen, damit in der Ferne nichts auffällt
import textures as X
def haut():
    T = X.Tile(2048, 71); a, b, z = T.worley(14, 16, 3, .28); rand = X.st(.02, .30, b-a); buckel = np.sqrt(np.clip(1-(a/.72)**2, 0, 1)); fein = T.fbm(40, 4, seed=5); rillen = T.fbm((14, 190), 3, seed=8)
    h = X.rng01(rand*.55+buckel*.45+fein*.03+rillen*.025*rand); s = np.asarray(Image.open(os.path.join(W, 'textures', 'd_schuppe_base.png')).convert('RGB').resize((256, 256))).astype('f4')/255
    m = np.median(np.where(s <= .04045, s/12.92, ((s+.055)/1.055)**2.4).reshape(-1, 3), 0); print('Schuppenfarbe', m)
    c = m*(.34+.66*rand[..., None])*(.86+.24*z[..., None]+.10*fein[..., None]); c = c*(1+.10*(1-buckel[..., None])*np.array([-.6, .1, .6], 'f4')); X.save('d_haut', T, c, h, np.clip(.42+.25*(1-rand)+.08*fein, .2, 1), size=.9, depth=.03)
from PIL import Image
haut()
