"""Oruns Stoffe aus der Stoffsimulation von Blender: Untergewand, Obergewand mit Schleppe, Umhang, Stola, Ärmel.
python art/orun_tuch.py [name …] baut Schnitt und Körper, ruft Blender ohne Fenster auf und legt cache/art/orun/tuch_<name>.npz ab."""
import os, sys
try: import bpy; IN = True
except ImportError: IN = False
if IN:
    import numpy as np
    def lauf(ein, aus):
        D = np.load(ein); bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene; sc.render.threads_mode = 'FIXED'; sc.render.threads = 6; hoch = lambda p: np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1); zur = lambda p: np.stack([p[:, 0], p[:, 2], -p[:, 1]], 1)
        def ding(n, P, T):
            m = bpy.data.meshes.new(n); m.from_pydata(hoch(P).tolist(), [], T.tolist()); m.update(); o = bpy.data.objects.new(n, m); sc.collection.objects.link(o); return o
        if len(D['KT']): k = ding('koerper', D['KP'], D['KT']); k.modifiers.new('c', 'COLLISION'); k.collision.thickness_outer = .004; k.collision.cloth_friction = float(D['reibung']); k.collision.use_culling = False
        def fall(P, n, selbst):
            """n Bilder ohne Eingriff rechnen: jede Änderung unterwegs setzt Blenders Stoff auf Anfang zurück"""
            o = ding('stoff', P, D['Q']); o.shape_key_add(name='Basis'); r = o.shape_key_add(name='schnitt'); r.data.foreach_set('co', hoch(D['S']).astype(np.float32).ravel()); r.value = 0; g = o.vertex_groups.new(name='fest')
            for i, w in zip(np.nonzero(D['fest'])[0], D['fest'][D['fest'] > 0]): g.add([int(i)], float(w), 'REPLACE')
            c = o.modifiers.new('t', 'CLOTH'); s = c.settings; e = c.collision_settings; s.quality = int(D['guete']); s.mass = float(D['masse']); s.tension_stiffness = s.compression_stiffness = float(D['steif']); s.shear_stiffness = float(D['steif'])*.35; s.bending_stiffness = float(D['biegung']); s.bending_model = 'ANGULAR'
            s.tension_damping = s.compression_damping = s.shear_damping = 8; s.bending_damping = .8; s.air_damping = 2.; s.vertex_group_mass = 'fest'; s.pin_stiffness = 1.; s.rest_shape_key = o.data.shape_keys.key_blocks['schnitt']; e.distance_min = .004; e.collision_quality = 2; e.use_self_collision = selbst; e.self_distance_min = .0022; c.point_cache.frame_start = 1; c.point_cache.frame_end = n; sc.frame_end = n; sc.frame_set(1)
            for f in range(1, n+1): sc.frame_set(f); (f % 10 == 0) and print('  Bild', f, flush=True)
            q = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); a = np.empty(len(q.vertices)*3, np.float32); q.vertices.foreach_get('co', a); bpy.data.objects.remove(o); return zur(a.reshape(-1, 3))
        P = fall(D['P'], int(D['bilder']), False)
        if D['selbst']: P = fall(P, int(D['nach']), True)
        np.savez(aus, P=P)
    a = sys.argv[sys.argv.index('--')+1:]; lauf(a[0], a[1]); sys.exit()

from orun_werk import *
DIR = os.path.join(ROOT, 'cache', 'art', 'orun'); BL = r'C:\Program Files\Blender Foundation\Blender 5.3\blender.exe'

def sim(name, P, S, fest, form, koerper=None, bilder=110, guete=7, masse=.35, steif=18, biegung=.35, selbst=True, reibung=8, zu=False, nach=24):
    """P Anfangslage, S flacher Schnitt (beide (u·v, 3)), form = (u, v) Punkte, zu = Ring über u"""
    import subprocess; n, m = form; i = np.arange(n if zu else n-1)[:, None]; j = np.arange(m-1)[None]; a = (i*m+j).ravel(); b = (((i+1) % n)*m+j).ravel(); Q = np.stack([a, b, b+1, a+1], 1)
    if koerper is None: KP, KT = np.zeros((0, 3)), np.zeros((0, 3), int)
    else:
        KP, _, KT = netz(koerper[0], koerper[1], koerper[2], koerper[3]); K = koerper[0]; P = P.astype(F)      # nichts darf im Körper anfangen, sonst zerreißt es den Stoff
        for _ in range(12): d = K(P); g = np.stack([K(P+e_)-K(P-e_) for e_ in np.eye(3, dtype=F)*.002], 1); g /= np.linalg.norm(g, axis=1)[:, None].clip(1e-6); P = P+g*np.clip(.0075-d, 0, .02)[:, None]*(fest < .5)[:, None]
    e, o = os.path.join(DIR, name+'_ein.npz'), os.path.join(DIR, 'tuch_'+name+'.npz'); np.savez(e, P=P, S=S, Q=Q, fest=fest.astype(F), KP=KP, KT=KT.astype(int), bilder=bilder, guete=guete, masse=masse, steif=steif, biegung=biegung, selbst=selbst, reibung=reibung, nach=nach)
    t = subprocess.run([BL, '--background', '--threads', '6', '--factory-startup', '--python', os.path.abspath(__file__), '--', e, o], capture_output=True, text=True, timeout=1500); print(t.stdout[-400:], t.stderr[-1500:]); r = np.load(o)['P']; np.savez(o, P=r.reshape(n, m, 3), S=S.reshape(n, m, 3), zu=zu); os.remove(e); return r


def koerper(schulter=True, beine=True, weit=.022):
    """Vereinfachter Körper mit Rüstung und Boden, an dem der Stoff anliegt"""
    S = Form(); S.rumpf([q for q in PROF if q[0] < 1.48], weit); S.ell((0, 1.36, .115), (.105, .11, .075), .05, sp=False)
    if schulter: S.ell(SB, (.080, .078, .088), .05); S.kurve([R.A, R.E], [.070, .052], .04)
    if beine: S.kurve([R.H+V(.005, -.02, 0), R.N], [.090, .066], .05); S.kurve([R.N, R.F], [.066, .050], .03); S.ell(R.F+V(0, -.03, -.05), (.05, .05, .12), .03)
    S.ebene((0, .003, 0), (0, 1, 0), .0, 0); return S
def netzkasten(w=.36, y=1.56): return (-w, -.012, -.40), (w, y, .62)
def raster(n, m, zu): u, v = np.meshgrid(np.arange(n)/n if zu else np.linspace(-1, 1, n), np.linspace(0, 1, m), indexing='ij'); return u.ravel(), v.ravel()

def unter():
    """Untergewand aus Leinen: rundum gefältelt, steht auf dem Boden auf"""
    n, m = 300, 140; u, v = raster(n, m, True); th = u*2*np.pi; L = 1.05; f = np.cos(th*17+1.4*np.sin(th*2+.4)); r = .135+.125*v; am = .010+.026*v; y = 1.030-L*.965*v; P = np.stack([np.sin(th)*(r+am*f), y, -np.cos(th)*(r+am*f)*.88+.012+.03*v], 1); weit = (1.05+1.75*v)/(2*np.pi); S = np.stack([np.sin(th)*weit, -L*v, np.cos(th)*weit], 1)
    return sim('unter', P, S, (v < 1e-6)*1., (n, m), (koerper(False), *netzkasten(.4, 1.2), .012), 120, 9, .22, 80, .9, zu=True)
def ober():
    """Schweres Obergewand: vorn später geschlitzt, hinten mit Schleppe"""
    n, m = 330, 170; u, v = raster(n, m, True); th = u*2*np.pi; h = ((1-np.cos(th))/2)**2.2; L = 1.00+.36*h; f = np.cos(th*14+1.1*np.sin(th*3+1)); s = v*L; r = .150+.150*v+.02*h*v; am = .012+.034*v; fr = 1.040-.965*s*1.0; y = np.maximum(fr, .030+.012*np.cos(th*23)); aus = np.maximum(.030-fr, 0)*.97
    q = r+am*f; P = np.stack([np.sin(th)*(q+aus*.55), y, -np.cos(th)*(q*.92+aus)+.014+.04*v], 1); weit = (1.15+2.15*v)/(2*np.pi); S = np.stack([np.sin(th)*weit, -s, np.cos(th)*weit], 1)
    return sim('ober', P, S, (v < 1e-6)*1., (n, m), (koerper(False), *netzkasten(.5, 1.2), .012), 130, 10, .30, 90, 1.6, zu=True)
def umhang():
    """Seidener Umhang, lang, oben gerafft"""
    n, m = 190, 180; u, v = raster(n, m, False); L = 1.44; b = .34+.42*v; S = np.stack([u*b, 0*u, v*L+.08*u*u*v], 1); th = u*1.42+.06; w = np.pi*(8*u+1.1*np.sin(u*2.3+1.7)+.45*np.sin(u*7.1+1)); hub = .55+.45*np.sin(u*5.3+2)*np.sin(u*10.7)
    oben = np.sin(w)*.018*hub; r = np.stack([np.sin(th)*.176, 1.478-.020*u*u-.010*np.sin(w*.5)**2, .046+np.cos(th)*.122], 1); d = np.stack([np.sin(th), 0*u, np.cos(th)], 1); P = r+d*(oben+.03*st(0, .15, v)+v*(.20+.05*np.abs(u)+.05*np.sin(u*3+1)))[:, None]; P[:, 1] -= v*L*.95; P += d*(np.sin(w*.72+1.3*np.sin(u*9)+v*1.5)*.034*st(.0, .4, v)*hub+.016*nz(np.stack([u*3, v*3, 0*u], 1), 1, 2, s=3))[:, None]
    K = koerper(beine=False); K.kurve([(0, 1.0, .02), (0, .6, .05), (0, .1, .12)], [.17, .24, .32], .05, flach=.86, sp=False, up=(0, 0, 1)); return sim('umhang', P, S, (v < 1e-6)*1., (n, m), (K, *netzkasten(.42, 1.58), .012), 150, 10, .18, 90, 1.4, nach=14)
def stola():
    """Bemalte Bahn vor dem Leib"""
    n, m = 64, 180; u, v = raster(n, m, False); L = .90; b = .078+.020*v; S = np.stack([u*b, -v*L, 0*u], 1); P = np.stack([u*b*.97, 1.030-v*L*.985, -.150-.150*v+.03*u*u+(.007*np.sin(u*6+v*3)+.004*np.sin(u*11-v*4+1))*(.25+v)], 1); K = Form(); K.rumpf(PROF, .020); K.kurve([(0, 1.03, 0), (0, .80, 0), (0, .45, 0), (0, .02, 0)], [.145, .185, .235, .285], .04, flach=.92, sp=False, up=(0, 0, 1))
    return sim('stola', P, S, (v < 1e-6)*1., (n, m), (K, *netzkasten(.4, 1.2), .010), 40, 9, .20, 120, 9, selbst=False)
def aermel():
    """Weiter hängender Ärmel (rechts gebaut, wird gespiegelt), endet am halben Unterarm"""
    n, m = 150, 130; u, v = raster(n, m, True); w = u*2*np.pi; A, E, H = R.A-R.d*.005, R.E, R.E+(R.W-R.E)*.50; l1 = np.linalg.norm(E-A); l2 = np.linalg.norm(H-E); s = v*(l1+l2); c_ = np.where(s[:, None] < l1, A+R.d*s[:, None], E+R.d*(s-l1)[:, None]); r = np.interp(v, [0, .1, .4, .7, 1], [.062, .070, .082, .115, .165]); D = np.cos(w)[:, None]*o_+np.sin(w)[:, None]*V(0, 0, -1); f = np.cos(w*9+1.3*np.sin(w*2)+v*2); P = c_+D*(r*(1-.10*(np.cos(w) > .3))+f*(.004+.016*v))[:, None]; wt = r*1.22; S = np.stack([np.cos(w)*wt, v*(l1+l2)*1.16, np.sin(w)*wt], 1)
    K = Form(False); K.kurve([R.A-R.d*.05, R.A+R.d*.12, R.E, R.W], [.054, .046, .043, .034], glatt=False); return sim('aermel', P, S, (v < .001)*1., (n, m), (K, (.10, .85, -.08), (.62, 1.56, .12), .008), 110, 10, .16, 70, .8, zu=True)

if __name__ == '__main__':
    import time; os.makedirs(DIR, exist_ok=True); D = os.path.join(ROOT, 'cache', 'bilder')
    for w in sys.argv[1:] or ['unter', 'ober', 'umhang', 'stola', 'aermel']:
        t = time.time(); globals()[w](); d = np.load(os.path.join(DIR, 'tuch_%s.npz' % w)); q = d['P']; n, m = q.shape[:2]; i = np.arange(n if d['zu'] else n-1)[:, None]; j = np.arange(m-1)[None]; a = (i*m+j).ravel(); b = (((i+1) % n)*m+j).ravel(); T = np.r_[np.stack([a, b, b+1], 1), np.stack([a, b+1, a+1], 1)]; P = q.reshape(-1, 3); N = normalen(P, T); c = (P.max(0)+P.min(0))/2; e = np.ptp(P, 0).max()*2.2; print(w, '%.0f s' % (time.time()-t), P.min(0), P.max(0), flush=True)
        for k, x in enumerate(((0, .1, 1) if w == 'umhang' else (0, .1, -1), (.7, .2, .7), (-.8, .1, .3))): zeig(P, N, T, D+'/t%d.png' % k, c+V(*x)*e, c, 28, farbe=np.full(P.shape, (.25, .27, .24), F))
        blatt([D+'/t%d.png' % k for k in range(3)], D+'/tuch_%s.png' % w)
