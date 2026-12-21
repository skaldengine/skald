import numpy as np
from mathutils import Vector
# campfire layout in local campfire space (m): (start, end, radius)
def logs():
    rn = np.random.RandomState(11); L = []
    for i in range(7):
        a = i*2*np.pi/7+rn.uniform(-.18, .18); R = rn.uniform(.24, .30); top = rn.uniform(.33, .42)
        d = np.array([np.cos(a), np.sin(a)]); L.append((np.array([*(d*R), .0]), np.array([*(-d*rn.uniform(.03, .08)), top]), rn.uniform(.028, .040)))
    L.append((np.array([.05, -.25, .055]), np.array([.62, -.10, .075]), .072))     # big logs pushed into the fire
    L.append((np.array([-.10, -.20, .05]), np.array([-.60, -.30, .06]), .060))
    L.append((np.array([-.30, .12, .05]), np.array([.30, .22, .06]), .058))
    return L

def fire_material():
    import bpy
    from lib import Sh
    s = Sh('Fire'); s.N.remove(s.bsdf)
    fl = s.attr('flame'); de = s.attr('density')
    f = s.ramp(fl, .04, .92, 0, 1, smooth=False)
    col = s.cramp(f, [(0, (1, .22, .010)), (.35, (1, .29, .016)), (.70, (1, .40, .035)), (1, (1, .56, .10))])
    st = s.m('MULTIPLY', s.m('POWER', f, 1.5), 52.)
    em = s.n('Emission', Color=col, Strength=st)
    s.L.new(em, s.out.inputs['Volume']); return s.mat
