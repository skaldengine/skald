from lib import *
ANG = math.radians(212); PITCH = math.radians(2.2); ROLL = math.radians(-9)
SWORD = Matrix.Translation((0.02, 0.0, .047)) @ Matrix.Rotation(ANG, 4, 'Z') @ Matrix.Rotation(PITCH, 4, 'Y') @ Matrix.Rotation(ROLL, 4, 'X')
FIRE = np.array([-.74, 1.42])
def seg2(a, b, p, q):
    d = np.subtract(q, p); t = np.clip(((a-p[0])*d[0]+(b-p[1])*d[1])/(d@d), 0, 1); return np.hypot(a-p[0]-t*d[0], b-p[1]-t*d[1])
_M = np.array(SWORD); _I = np.array(SWORD.inverted())
def ground(x, y, detail=True):
    """returns height, melt"""
    p2 = lambda f, o=0.: np.stack([x*f+o, y*f-o, 0*x+o*.37], -1)
    r = np.hypot(x+.1, y); rf = np.hypot(x-FIRE[0], y-FIRE[1])
    h = .060*fbm(p2(.75, 3), 3)*sstep(.3, 1.4, r)+.020*fbm(p2(2.3, 8), 3)+.55*fbm(p2(.13, 5), 3)*sstep(2.5, 9, r)+.05*np.clip(r-3, 0, 40)*sstep(3, 12, r)
    if detail:
        near = sstep(6, 2.5, r); w = fbm(p2(9, 2), 3)
        h += near*(.0125*fbm(p2(6.5, 11)+w[..., None]*.5, 4, mode='billow')+.0078*fbm(p2(19, 4)+w[..., None], 4)+.0030*fbm(p2(60, 7), 3)+.0009*fbm(p2(190, 1), 2))
    # fire pit
    n = fbm(p2(5.5, 21), 4); rm = rf+.11*n; melt = np.clip(1.35-rm/.36, 0, 1.2)
    pit = sstep(.62, .30, rm); h = h*(1-.65*pit)-.050*pit+.016*np.exp(-((rm-.66)/.09)**2)
    # sword bed
    dx, dy = x-_M[0, 3], y-_M[1, 3]; ca, sa = math.cos(ANG), math.sin(ANG); a = dx*ca+dy*sa; b = -dx*sa+dy*ca
    ww = np.clip(.0275-.0055*a/.8, .01, .0275)*np.sqrt(np.clip((.93-a)/.13, .001, 1))
    dB = np.maximum(np.abs(b)-ww, np.maximum(-a, a-.92)); dG = seg2(a, b, (-.03, 0), (-.235, 0))-.0165; dP = seg2(a, b, (-.235, 0), (-.27, 0))-.022; dK = np.maximum(np.abs(b)-.035, np.maximum(-.037-a, a-.055))
    ab = np.abs(b); dQ = np.minimum(np.minimum(seg2(a, ab, (-.002, .03), (0, .07)), seg2(a, ab, (0, .07), (.012, .105))), seg2(a, ab, (.012, .105), (.03, .133)))-.0095; dS = seg2(a, ab, (.012, .035), (.02, .055))-.026
    plane = _M[2, 3]+(a*_M[2, 0]+b*_M[2, 1])
    parts = [(dB, .003), (dG, .0135), (dP, .020), (dK, .0195), (dQ, .010), (dS, .004)]; d = np.min([q for q, _ in parts], 0)
    hug = np.exp(-(np.clip(d, 0, 9)/.065)**2)*sstep(-.45, -.30, a)*sstep(1.15, .95, a); bed = plane-.0055*sstep(.0, .1, a)-.021*sstep(.09, .0, a)
    h = h*(1-.93*hug)+bed*hug+hug*(.0045*fbm(p2(16, 31), 4))*(detail*1.)
    nn = fbm(p2(24, 13), 4); drift = .030*sstep(.70, .88, a+.10*nn)+.010*sstep(.55, .9, nn+.45)*sstep(.1, .4, a)*0
    drift = drift+.016*sstep(.105, .13, b+.03*nn)
    lim = np.min([plane-t+.0012+np.clip(q+.0015, 0, 9)*1.35*(1+.7*nn)+drift for q, t in parts], 0); berm = .0065*np.exp(-((d-.020)/.013)**2)*np.clip(.6+1.5*nn, 0, 2)
    return np.minimum(h+berm, lim), melt
