"""Gegossene und getriebene Teile der Rüstung: Brustpanzer mit Drachenrelief, Tierkopf (Schulter, Knie, Gürtel), Arm- und Beinschienen, Handschuh, Stiefel."""
from held_maske import *
from figure import Rig

R = Rig()
PROF = [(.80, .150, .112, .0), (.90, .160, .118, .0), (.96, .158, .115, .0), (1.05, .146, .104, .004), (1.12, .144, .102, .008), (1.24, .160, .114, .012), (1.34, .172, .120, .016), (1.41, .166, .108, .020), (1.46, .120, .088, .022), (1.50, .072, .070, .022), (1.56, .060, .062, .016)]
PROF = [tuple(q) for q in spline(PROF, 70)]

def drache(S, x0, y0, sc=1.):
    """Eingerollter Drache in einer Scheibe um (x0, y0), Maße in Zentimetern"""
    B = S.stand(); w = lambda q, h=0.: B.von_vorn(np.c_[x0+np.asarray(q)[:, 0]*sc/100, y0+np.asarray(q)[:, 1]*sc/100], 0)+V(0, 0, -1)*np.broadcast_to(np.asarray(h, F), len(q))[:, None]*sc/100
    def k(q, r, h=0., kk=.06, **kw): S.kurve(w(np.asarray(q, float), h), np.asarray(r)*sc/100, kk/100, up=kw.pop('up', (.25, 0, -1)), **kw)
    a = np.radians(np.linspace(-395, 172, 34)); r = np.linspace(1.15, 5.0, 34)+.28*np.sin(np.linspace(0, 15, 34)); L = np.c_[np.cos(a)*r, np.sin(a)*r]; t = np.linspace(0, 1, 34); rad = .16+.60*st(0, .5, t)*(1-.22*st(.75, 1, t)); hh = .10+.22*np.sin(t*19)
    # Rückenkamm zuerst, der Leib überdeckt seine Wurzeln
    P = spline(np.c_[L, rad, hh], 60); D = np.gradient(P[:, :2], axis=0); D /= np.linalg.norm(D, axis=1)[:, None]; O = np.c_[D[:, 1], -D[:, 0]]
    for i in range(4, 57, 2): p, rr = P[i, :2], P[i, 2]; k([p+O[i]*rr*.6, p+O[i]*(rr+.35)-D[i]*.15, p+O[i]*(rr+.62)-D[i]*.50], [.24*rr/.8+.05, .17, .03], P[i, 3], glatt=False, form=1.4)
    # Beine mit Krallen
    for i, s, kn in ((17, 1, .9), (24, -1, .8), (29, 1, .9)):
        p, d, o = L[i], D[int(i*59/33)], O[int(i*59/33)]*s; e = p+o*1.15-d*.55; f = e+o*.25+d*1.15; k([p, e, f], [.52, .36, .24], .25, form=2, schuppe=(.0034, .00035))
        for c_ in (-.6, 0, .6): q = f+d*.45+o*c_*.55; k([f, q, q+d*.35-o*.12], [.17, .15, .02], .35, form=1.6)
        k([e, e-d*.7+o*.35, e-d*1.25+o*.15], [.22, .16, .02], .2, form=1.4)
    k(L, rad, hh, form=2., schuppe=(.0040, .00062), n=150)
    k(L[:7]+0, [.02, .1, .16, .2, .2, .2, .2], .1); T0 = L[0]
    for g in (-.9, -.2, .5): d = np.array([np.cos(g+2.2), np.sin(g+2.2)]); k([T0, T0+d*.7, T0+d*1.3+np.array([d[1], -d[0]])*.35], [.2, .22, .02], .1, form=1.4, rillen=2, tief=.0003)
    # Kopf: Schädel, Schnauze, offener Kiefer, Hörner, Mähne, Barteln
    n = L[-1]; d = np.array([.72, -.62]); d /= np.linalg.norm(d); u = np.array([d[1], -d[0]])*-1; H = lambda f, o: n+d*f+u*o
    for j, g in enumerate((2.3, 1.9, 1.45, 1.0, .5)): v_ = -d*np.cos(g-1.2)+u*np.sin(g-1.2)*1.; k([H(-.1, .15*j-.2), H(-.1, .15*j-.2)+v_*.9, H(-.1, .15*j-.2)+v_*1.7+d*.25], [.34, .30, .03], .28, form=1.4, rillen=2, tief=.0003)
    k([H(-.5, 0), H(.5, .10), H(1.2, .12)], [.78, .80, .62], .42, .2); k([H(1.0, .15), H(1.9, .22), H(2.6, .30)], [.52, .44, .36], .55, .15); k([H(2.45, .52), H(2.75, .62)], [.26, .24], .75, .12)
    k([H(.7, -.55), H(1.5, -.72), H(2.2, -.62)], [.36, .27, .15], .35, .12); k([H(.6, .62), H(1.1, .66), H(1.5, .50)], [.16, .26, .10], .95, .08); S.ell(w([H(.95, .30)], 1.05)[0], (.0030*sc, .0026*sc, .0022*sc), .0002)
    for f in (1.45, 1.8, 2.15): k([H(f, -.02), H(f+.02, -.36)], [.11, .02], .72, .02, glatt=False)
    k([H(.15, .55), H(-.5, 1.25), H(-1.3, 1.55), H(-1.9, 1.35)], [.24, .22, .16, .03], .75, form=1.7); k([H(-.55, 1.22), H(-.75, 1.75), H(-1.05, 2.0)], [.14, .11, .03], .7)
    k([H(2.5, .35), H(3.1, 1.0), H(2.6, 1.7), H(1.7, 1.85)], [.10, .09, .07, .02], .55)

def wolke(S, w, q, r=.30, groesse=1., seite=1, dreh=0., heb=.05):
    """Wolkenschnecke mit auslaufendem Schweif"""
    s = np.r_[spirale((0, 0), 1.0*groesse, .16, 200, -1.35, 22)[::-1], [[-1.25*groesse, -.75*groesse], [-.6*groesse, -1.25*groesse], [.5*groesse, -1.35*groesse], [1.6*groesse, -1.0*groesse]]]; c_, s_ = np.cos(dreh), np.sin(dreh); s = np.c_[s[:, 0]*c_-s[:, 1]*s_, s[:, 0]*s_+s[:, 1]*c_]*[seite, 1]
    S.kurve(w(s+np.asarray(q), heb), np.r_[np.full(20, r), np.linspace(r, .04, 6)]/100, .0006, form=1.45, up=(0, 0, -1))

def brust():
    """Vorder- und Rückenplatte. Marken: 0 Eisenblech, 1 Bronze, 4 innen, 5 Leder"""
    S = Form(); S.rumpf(PROF, .024); w0 = lambda q, h=0.: B.von_vorn(np.asarray(q, float)/100+[0, 1.30])+V(0, 0, -1)*np.broadcast_to(np.asarray(h, F), len(q))[:, None]/100
    # Muskelandeutung: gewölbte Brust, Mittelgrat
    S.ell((.080, 1.335, -.075), (.092, .090, .062), .03); S.kurve([(0, 1.42, -.128), (0, 1.33, -.141), (0, 1.24, -.137), (0, 1.19, -.130)], [.010, .012, .011, .002], .02, form=1.4, up=(0, 0, -1), sp=False)
    B = S.stand()
    # Scheiben mit Wulstrand
    X, Y = .083, 1.332; kr = lambda r, n=40: np.c_[8.3+np.cos(np.linspace(0, 2*np.pi, n))*r, 3.2+np.sin(np.linspace(0, 2*np.pi, n))*r]
    S.kurve(w0(kr(7.15)), .0052, .001, tag=1, form=1.6, n=120, up=(.3, 0, -1)); S.kurve(w0(kr(6.35), .02), .0022, .0005, tag=1, n=120, up=(.3, 0, -1))
    for a in np.arange(0, 360, 15): S.ell(w0([[8.3+np.cos(np.radians(a))*6.75, 3.2+np.sin(np.radians(a))*6.75]], .12)[0], (.0021,)*3, .0003, tag=1)
    n0 = len(S.o); C_ = S.stand(); drache(S, X, Y, 1.12)
    for i in range(n0, len(S.o)): S.o[i] = S.o[i][:4]+(1,)+S.o[i][5:]
    # Mitte: flammende Perle, Wolken, Bänder
    n0 = len(S.o); S.ell(w0([[0, 7.3]], .3)[0], (.011, .011, .008), .001, sp=False); S.kurve(w0(np.c_[np.cos(np.linspace(0, 6.283, 30))*1.55, 7.3+np.sin(np.linspace(0, 6.283, 30))*1.55]), .0018, .0004, sp=False, up=(0, 0, -1), n=70)
    for a, L in ((90, 2.6), (62, 2.1), (118, 2.1), (30, 1.7), (150, 1.7), (-30, 1.4), (210, 1.4)): d = np.array([np.cos(np.radians(a)), np.sin(np.radians(a))]); q = np.array([-d[1], d[0]]); S.kurve(w0([[0, 7.3]+d*1.6, [0, 7.3]+d*(1.6+L*.5)+q*.25, [0, 7.3]+d*(1.6+L)-q*.10], [.05, .12, .1]), [.0036, .0032, .0003], .0006, form=1.4, up=(0, 0, -1), sp=False)
    for q, g, s, d in (((2.6, -3.0), 1.25, 1, .5), ((2.9, -7.6), 1.55, 1, .0), ((7.6, -7.4), 1.7, 1, .05), ((12.4, -7.0), 1.6, 1, .3), ((15.4, -3.6), 1.2, 1, .9), ((5.2, -10.8), 1.25, -1, .0), ((10.2, -10.9), 1.3, -1, .05), ((14.4, -10.0), 1.1, -1, .15), ((2.7, 10.3), .9, 1, .5), ((13.8, 10.0), 1.1, -1, -.7), ((15.6, 7.0), .8, -1, -1.2)): wolke(S, w0, q, .30*g+.06, g, s, d)
    for a_, r_ in zip(np.arange(0, 360, 30), [2.9, 5.5]*6): q = np.array([8.3+np.cos(np.radians(a_+12))*r_, 3.2+np.sin(np.radians(a_+12))*r_]); wolke(S, w0, q, .15, .52, 1, np.radians(a_), .0)
    S.kurve(w0([(0, 5.0), (0, 1), (0, -4), (0, -9.4)], .05), [.0036, .0052, .0056, .0040], .0008, form=1.4, up=(0, 0, -1), sp=False)
    for y in (3.2, 0, -3.4, -6.8): S.ell(w0([[0, y]], .28)[0], (.0048, .0060, .0036), .0006, sp=False)
    for i in range(n0, len(S.o)): S.o[i] = S.o[i][:4]+(1,)+S.o[i][5:]
    # Rücken: große Scheibe, Wolken
    H = lambda q, h=0.: B.treffer(np.c_[np.asarray(q, float)/100+[0, 1.30], np.full(len(q), .5)], (0, 0, -1), 1.)+V(0, 0, 1)*np.broadcast_to(np.asarray(h, F), len(q))[:, None]/100
    for r, d in ((8.2, .0055), (7.2, .0024), (3.0, .0040)): t = np.linspace(0, 2*np.pi, 40); S.kurve(H(np.c_[np.cos(t)*r, 2+np.sin(t)*r]), d, .001, tag=1, form=1.6, n=120, up=(0, 0, 1), sp=False)
    for q, g, s, d in (((2.2, 6.9), 1.3, 1, .1), ((5.2, 3.4), 1.3, 1, 1.0), ((4.9, -.9), 1.3, 1, 1.9), ((1.9, -3.4), 1.2, 1, 2.8), ((12.2, 7.0), 1.7, 1, 0), ((12.4, 1.6), 1.6, -1, 0), ((12.2, -4.2), 1.7, 1, .2), ((6.4, -9.2), 1.7, -1, 0), ((1.8, -10.2), 1.1, 1, 0)): n0 = len(S.o); wolke(S, H, q, .32*g+.05, g, s, d); S.o[n0] = S.o[n0][:4]+(1,)+S.o[n0][5:]
    # Zuschnitt: Hals, Arme, Unterkante, Seitenspalt
    S.auf(); S.ell((0, 1.52, -.05), (.108, .115, .20), 0, tag=0); S.zu(.003, 1); S.kurve([R.A-V(.012, .02, 0), R.A+R.d*.3], [.074, .115], .003, mode=1, glatt=False, tag=0); S.ebene((0, 1.155, 0), (0, -1, 0), .003); S.ebene((0, 1.455, 0), (0, 1, 0), .003)
    S.auf(); S.quader((.18, 1.2, .012), (.06, .3, .004)); S.zu(.002, 1)
    S.rauh(.00035, 45, 3, 7); S.schale(.0050, .001)
    # Randwulst rundum: dieselbe Schale etwas größer, nur am Rand
    N = Form(); N.auf(); N.rumpf(PROF, .0265); N.ell((.080, 1.335, -.075), (.0945, .0925, .0645), .03); N.schale(.008, .002)
    def reg(T, m):
        T.auf(); T.ebene((0, 1.155+m, 0), (0, -1, 0), 0, 0); T.ebene((0, 1.455-m, 0), (0, 1, 0), .004); T.auf(); T.ell((0, 1.52, -.05), (.108+m, .115+m, .20+m)); T.zu(.003, 1); T.kurve([R.A-V(.012, .02, 0), R.A+R.d*.3], [.074+m, .115+m], .003, mode=1, glatt=False); T.auf(); T.quader((.18, 1.2, .012), (.06, .3, .004+m)); T.zu(.002, 1)
    reg(N, -.0005); N.zu(.0022, 2); reg(N, .0085); N.zu(.0015, 1); N.zu(.001, 0); N.o = [(o[0], o[1], o[2], o[3], 1, o[5], o[6]) for o in N.o]; S.o += N.o
    return S

def umziehen(S, B, aussen, innen, schnitt, tag=0, k=.0004):
    """Blech, das der Form B im Abstand folgt; schnitt(S) setzt die Schnittflächen"""
    S.auf(); T = B.stand(); T.weiter(aussen); S.o += [(o[0], o[1], o[2], o[3], tag, o[5], o[6]) for o in T.o]; schnitt(S); S.auf(); T = B.stand(); T.weiter(innen); S.o += T.o; S.zu(.0004, 1); S.zu(k)

SB = R.A+V(-.008, -.030, .0)
def schulterblech():
    """Drei geschobene Bleche über der rechten Schulter, Kanten umgebördelt und genietet. Marken: 0 Eisen, 1 Bronze"""
    S = Form(False); B = Form(False); B.ell(SB, (.112, .118, .104), 0, rot('z', -20)); E = lambda w: V(np.cos(np.radians(w)), np.sin(np.radians(w)), 0)
    def strahl(phi, psi, off): phi, psi = np.radians(np.broadcast_to(phi, np.shape(psi))), np.radians(psi); D = np.stack([np.cos(phi)*np.cos(psi), np.sin(phi)*np.cos(psi), np.sin(psi)], 1); return B.treffer((SB+D*.3).astype(F), (-D).astype(F), .4)+D*off, D
    for j, (a, b) in enumerate(((114, 70), (77, 41), (48, 12))):
        off = .0030*(2-j)+.001; p0, p1 = E(a), E(b); n0 = V(-p0[1], p0[0], 0); n1 = V(p1[1], -p1[0], 0); umziehen(S, B, off, off-.0026, lambda S: (S.ebene(SB, n0, .001), S.ebene(SB, n1, .001), S.ebene(SB+V(0, 0, -.080), (0, -.25, -1), .003), S.ebene(SB+V(0, 0, .080), (0, -.25, 1), .003)))
        psi = np.linspace(-48, 48, 40); q, D = strahl(b+1.2, psi, off); S.kurve(q, .0026, .0006, tag=1); q, D = strahl(b+4.6, psi, off); S.kurve(q, .0011, .0004, tag=1)
        for w in np.linspace(-42, 42, 7): q, D = strahl(b+8.5, np.array([w]), off); S.ell(q[0], (.0032,)*3, .0004, tag=1)
        if j < 2:
            for m in (-1, 1):
                for c0 in (14, 40): t = np.array(spirale((0, 0), 7.5-(j*1.), 1.6, 90*m, 1.7*m, 28)); q, D = strahl((a+b)/2+5+t[:, 1], m*c0+t[:, 0], off); S.kurve(q, np.linspace(.0023, .0012, 28), .0005, tag=1, up=D[14], form=1.6)
    S.rauh(.0005, 30, 3, 4); return S

def tier():
    """Tierkopf mit Schneckenmähne auf gewölbtem Grund, Mitte im Nullpunkt, blickt nach vorn (f). Etwa 15 cm breit. Marken: 0 Bronze, 1 Zahn, 3 Mähne, 4 innen"""
    S = Form(); M = V(0, 0, 0); P, E, K, haft = werkzeug(S, M); z = (0, 0, -6)
    E(0, 0, -3.2, 7.6, 7.8, 6.6); E(0, -1.8, 2.6, 4.0, 2.9, 3.2, 1.8); E(0, -2.6, 4.4, 3.2, 1.9, 2.5, 1.2)
    E(3.9, -1.2, 2.0, 1.9, 1.6, 1.8, .8)                                                    # Wangen
    E(2.35, 1.35, 3.6, 1.7, 1.25, 1.6, .7, rot('z', 14), mode=1); E(2.25, 1.15, 2.75, 1.12, 1.05, 1.05, .1, tag=0); S.ell(P(2.35, 1.10, 3.75), (.0040, .0040, .004), .0008, mode=1, tag=4)      # Augäpfel mit gebohrter Pupille
    K([(1.0, .75, 3.6), (1.7, 1.95, 3.9), (2.7, 2.2, 3.6), (3.6, 1.7, 2.7)], [.18, .30, .30, .12], .15, form=1.5); K([(1.0, .70, 3.6), (1.8, .22, 3.9), (2.8, .30, 3.6), (3.6, .95, 2.7)], [.14, .24, .24, .1], .15, form=1.5)
    K([(0, 1.9, 3.4), (0, .6, 4.2), (0, -.6, 5.6)], [.62, .60, .8], .5, form=1.6); E(0, -.95, 6.1, 1.05, .75, .8, .4); E(1.25, -1.05, 5.6, .92, .72, .95, .3, rot('z', -20)); E(.85, -1.35, 6.6, .42, .30, .8, .15, mode=1, tag=4)
    haft.basis = S.stand()
    for y, w in ((1.7, 1.0), (1.0, 1.1), (.3, 1.2)): K(haft([(0, y-.3, 5), (w*.5, y-.1, 5), (w, y+.3, 4.6)], .02, z), [.18, .2, .03], .12, form=1.35)
    # Brauen aus drei Flammen, Stirnwolke
    for x0, y0, w, L, r in ((.7, 1.9, 72, 2.4, .50), (1.6, 2.45, 55, 2.7, .55), (2.6, 2.6, 38, 2.9, .52), (3.4, 2.2, 22, 2.9, .45)):
        t = np.linspace(0, 1, 6); a = np.radians(w+30*t**2-10*t); x = x0+np.cumsum(np.r_[0, np.cos(a[1:])*L/5]); y = y0+np.cumsum(np.r_[0, np.sin(a[1:])*L/5]); K(haft(np.c_[x, y, 3.8-.08*x**2], .25+.35*np.sin(np.pi*t), z, 4), r*np.array([.6, 1, 1, .8, .5, .05]), .1, form=1.45, flach=.8, rillen=2, tief=.0005, tag=3)
    q = spirale((0, 0), 1.0, .15, 90, 1.3, 22); K(haft(np.c_[q[:, 0]+1.0, q[:, 1]+4.7, np.full(22, 2.6)], .10, z), np.linspace(.32, .22, 22), .08, form=1.45, tag=3); K(haft([(0, 3.2, 3.6), (0, 4.4, 3.1), (0, 5.9, 2.0), (0, 7.0, .8)], .2, z), [.45, .55, .45, .05], .12, form=1.4, tag=3, sp=False)
    # Oberlippe mit Schnurrbartschnecken, Zähne
    S.auf(); E(0, -4.9, 5.0, 3.7, 1.75, 4.6, tag=4); E(2.4, -4.2, 4.0, 1.7, 1.2, 4.2, .4, rot('z', 20), tag=4); S.zu(.25/100, mode=1)
    haft.basis = None
    K([(0, -3.05, 6.7), (1.1, -2.95, 6.4), (2.2, -2.85, 5.6), (3.3, -3.1, 4.1), (4.2, -3.8, 2.4)], [.36, .42, .46, .42, .30], .2, form=1.5)
    for sx in (.36, 1.02): S.quader(P(sx, -3.75, 5.9-.2*sx), (.0031, .0052, .0026), .0018, .0004, rot('y', -sx*12), tag=1)
    K([(1.75, -3.1, 5.4), (1.92, -4.3, 5.8), (1.85, -5.7, 5.5)], [.50, .46, .05], .05, tag=1); K([(2.7, -3.2, 4.5), (2.85, -4.0, 4.7), (2.85, -4.7, 4.5)], [.40, .34, .05], .05, tag=1)
    haft.basis = S.stand()
    for (cx, cy), r0, a0, dr, w in (((3.0, -2.2), .95, 200, -1.3, .30), ((4.9, -3.4), 1.0, 170, -1.25, .33), ((5.9, -1.2), 1.15, 200, -1.35, .36), ((6.1, 1.6), 1.2, 230, -1.35, .38), ((5.4, 4.2), 1.2, 260, -1.35, .38), ((3.6, 6.2), 1.15, 290, -1.35, .36), ((1.5, 7.2), 1.0, 320, -1.35, .33), ((4.4, -5.6), 1.0, 150, -1.25, .33)):
        s = spirale((0, 0), r0*1.12, .2, a0, dr, 24); K(haft(np.c_[cx+s[:, 0], cy+s[:, 1], 2.6-.085*((cx+s[:, 0])**2+(cy+s[:, 1])**2)*.9], .10+.45*np.linspace(0, 1, 24), z, 2), np.linspace(w*1.25, w*.8, 24), .06, form=1.5, tag=3)
    haft.basis = None
    S.rauh(.0004, 50, 3, 4); S.schale(.0045, .001); S.ebene(P(0, 0, -4.4), (0, 0, 1), .002)
    return S

def arm_xyz(h, w, r):
    """Punkt am rechten Unterarm: h = Lage 0 Ellbogen … 1 Handgelenk, w = Winkel in Grad (0 außen, 90 vorn), r Abstand"""
    a, b = R.E, R.W; o = -R.inw; w = np.radians(w); return a+(b-a)*h+o*np.cos(w)*r+V(0, 0, -1)*np.sin(w)*r
def armschiene():
    """Rechte Armschiene: getriebenes Blech außen, Leder innen mit Schnürung. Marken: 0 Eisen, 1 Bronze, 5 Leder, 6 Schnur"""
    S = Form(False); a, b = R.E, R.W; o = -R.inw; L = float(np.linalg.norm(b-a)); q = lambda h: a+(b-a)*h; prof = [(.10, .0600), (.22, .0590), (.45, .0555), (.75, .0475), (.97, .0440)]
    leib = lambda T, off, tag=0: T.kurve([q(h) for h, _ in prof], [r+off for _, r in prof], tag=tag, n=24, flach=.94, up=o)
    leib(S, -.0035, 5); S.schale(.004); S.ebene(q(.10), -R.d, .002); S.ebene(q(.985), R.d, .002)
    S.auf(); leib(S, .0025); S.kurve([q(.10)+o*.050, q(.5)+o*.052, q(.97)+o*.040], [.010, .012, .008], .018, form=1.5, up=o); S.kurve([q(.13)+o*.055, q(-.02)+o*.072, q(-.12)+o*.080], [.030, .026, .010], .02, form=1.6, flach=.35, up=o)
    B = S.stand(); f = lambda P, heb=0.: (lambda P0, D: B.treffer(P0+D*.13, -D, .2)+D*np.broadcast_to(np.asarray(heb, F), len(P0))[:, None])(np.array([arm_xyz(h, w, 0) for h, w in P], F), np.array([arm_xyz(h, w, 1.)-arm_xyz(h, w, 0) for h, w in P], F))
    # Bänder, Randleisten, Ranken
    for h in (.27, .60, .88): w = np.linspace(-112, 112, 30); S.kurve(f([(h+.03*np.cos(np.radians(x)), x) for x in w], .0002), .0030, .0008, tag=1, form=1.6); S.kurve(f([(h+.035+.03*np.cos(np.radians(x)), x) for x in w], .0002), .0014, .0005, tag=1)
    for h0, g in ((.44, 1.), (.745, .82)):
        for sg in (-1, 1):
            s = spirale((0, 0), 1.35*g, .22, 90, -1.35*sg, 24); s = np.r_[s[::-1], [[-.9*g*sg, 1.6*g], [-2.2*g*sg, 1.1*g], [-3.2*g*sg, 1.6*g]]]*[1, 1]; S.kurve(f([(h0-.004-y/100/L*1.0, sg*(24*g+0)-x*11.) for x, y in s], .0004), np.r_[np.full(20, .0030), np.linspace(.0030, .0004, 7)], .0006, tag=1, form=1.45)
    S.kurve(f([(h, 0) for h in np.linspace(.0, .97, 16)], .0008), np.r_[np.linspace(.001, .0036, 4), np.full(12, .0036)], .0008, tag=1, form=1.4)
    for h in (.335, .665): 
        for x in (-84, -52, 52, 84): S.ell(f([(h+.03*np.cos(np.radians(x)), x)], .0006)[0], (.0036,)*3, .0004, tag=1)
    S.schale(.0055, .001)
    # Zuschnitt des Blechs: Innenseite offen, am Ellbogen spitz
    S.auf(); S.ebene(q(.5)-o*.024, -o, 0, 0); S.zu(.003, 2); S.ebene(q(.965), R.d, .002)
    S.ebene(q(-.14), -R.d, .002); S.zu(0, 0)
    # Randwulst handseitig, Lederschnüre innen
    w = np.linspace(-115, 115, 34); S.kurve([arm_xyz(.965, x, .0475) for x in w], .0034, .0008, tag=1)
    for i in range(7):
        h = .16+i*.115; r = np.interp(h, *zip(*prof))-.001
        for s in (-1, 1): S.kurve([arm_xyz(h, 180-s*32, r+.004), arm_xyz(h+.05, 180, r+.0045), arm_xyz(h+.10, 180+s*32, r+.004)], [.0021]*3, .0002, tag=6, rillen=0); S.ring(arm_xyz(h, 180-s*32, r+.001), arm_xyz(h, 180-s*32, 1)-arm_xyz(h, 180-s*32, 0), .0036, .0013, .0003, tag=1)
    S.rauh(.0004, 45, 3, 3); return S

def beinschiene():
    """Rechte Beinschiene mit Mittelgrat, Ranken, Riemen über gewickeltem Leder"""
    S = Form(False); a, b = R.N, R.F; q = lambda h: a+(b-a)*h; ax = (b-a)/np.linalg.norm(b-a); fr = V(.10, 0, -.995); fr = fr-ax*(fr@ax); fr /= np.linalg.norm(fr); sd = np.cross(ax, fr); L = float(np.linalg.norm(b-a))
    X = lambda h, w, r: q(h)+(fr*np.cos(np.radians(w))+sd*np.sin(np.radians(w)))*r; prof = [(.02, .067), (.18, .070), (.38, .071), (.62, .061), (.85, .052), (.99, .053)]; mid = lambda h: q(h)+V(0, 0, .012)*np.sin(np.clip(h*1.6, 0, 1)*np.pi)
    leib = lambda T, off, tag=0: T.kurve([mid(h) for h, _ in prof], [r+off for _, r in prof], tag=tag, n=26)
    # Wickel aus Lederstreifen
    leib(S, -.006, 5); 
    for i in range(11):
        h0 = .03+i*.088; S.kurve([mid(h0+.05*t/360)+(fr*np.cos(np.radians(t))+sd*np.sin(np.radians(t)))*(np.interp(h0+.05*t/360, *zip(*prof))-.0068) for t in range(0, 361, 24)], .0185, .001, tag=5, flach=.16, form=3.)
    S.schale(.006); S.ebene(q(.02), -ax, .002); S.ebene(q(.985), ax, .002)
    S.auf(); leib(S, .002); S.kurve([q(.02)+fr*.058, q(.4)+fr*.066, q(.8)+fr*.050, q(.95)+fr*.050], [.012, .014, .010, .008], .02, form=1.4, up=fr); S.kurve([q(.10)+fr*.06, q(-.05)+fr*.072], [.040, .034], .02, flach=.4, up=fr)
    B = S.stand(); f = lambda P, heb=0.: (lambda P0, D: B.treffer(P0+D*.14, -D, .22)+D*np.broadcast_to(np.asarray(heb, F), len(P0))[:, None])(np.array([mid(h) for h, w in P], F), np.array([X(h, w, 1.)-X(h, w, 0) for h, w in P], F))
    for h, u in ((.13, .05), (.50, .04), (.90, .03)): w = np.linspace(-108, 108, 30); S.kurve(f([(h+u*np.cos(np.radians(x)), x) for x in w], .0002), .0034, .0008, tag=1, form=1.6); S.kurve(f([(h+.026+u*np.cos(np.radians(x)), x) for x in w], .0002), .0015, .0005, tag=1)
    S.kurve(f([(h, 0) for h in np.linspace(.02, .97, 18)], .001), .0044, .001, tag=1, form=1.4)
    for h0, g in ((.33, 1.25), (.70, 1.1)):
        for sg in (-1, 1): 
            for k_, (dx, dy, gg) in enumerate(((0, 0, 1.), (1.9, 2.3, .72))):
                gr = g*gg; s = spirale((0, 0), 1.5*gr, .22, 90, -1.4*sg, 24); s = np.r_[s[::-1], [[-1.1*gr*sg, 1.7*gr], [-2.4*gr*sg, 1.2*gr], [-3.4*gr*sg, 1.9*gr]]]; S.kurve(f([(h0+dy/100/L-y/100/L, sg*(27*g+dx*9)-x*9.) for x, y in s], .0004), np.r_[np.full(20, .0034*gg), np.linspace(.0034*gg, .0004, 7)], .0006, tag=1, form=1.45)
    S.schale(.0055, .001); S.auf(); S.ebene(mid(.5)-fr*.016, -fr, 0, 0); S.zu(.003, 2); S.ebene(q(-.06), -ax, .002); S.ebene(q(.955), ax, .002); S.zu(0, 0)
    w = np.linspace(-103, 103, 34); S.kurve([mid(.955)+(X(.955, x, 1.)-q(.955))*.0575 for x in w], .0036, .0008, tag=1)
    # Riemen mit Schnallen hinten herum
    for h in (.22, .60, .84): r = np.interp(h, *zip(*prof)); S.kurve([mid(h)+(X(h, x, 1.)-q(h))*(r+.0045) for x in np.linspace(82, 278, 22)], .0095, .0004, tag=5, flach=.26, form=4.); c = mid(h)+(X(h, 128, 1.)-q(h))*(r+.0072); n = X(h, 128, 1.)-q(h); S.ring(c, n, .0095, .0019, .0002, tag=1); S.kurve([c-ax*.009, c+ax*.009], .0014, tag=1, glatt=False)
    S.rauh(.0004, 45, 3, 5); return S

def hand():
    """Rechte Hand im Lederhandschuh, locker um einen Stab geschlossen, mit Blechen auf Handrücken und Fingern. Marken: 5 Leder, 0 Eisen, 1 Bronze"""
    S = Form(False); o = -R.inw; P = lambda x, u, z: R.W+R.d*x+o*u+V(0, 0, z); M = np.stack([R.d, o, V(0, 0, 1)], 1); FZ = (-.0335, -.0112, .0111, .0325); weg = []
    S.kurve([P(-.045, 0, 0), P(-.01, 0, 0), P(.02, .002, 0)], [.035, .029, .029], tag=5); S.quader(P(.047, .007, 0), (.048, .0135, .0385), .0125, .022, M, tag=5)
    S.auf()
    for i, z in enumerate(FZ):
        s = (1., 1.05, 1., .88)[i]; a = .0275+.0014*(i % 2)-.002*(i == 3); r = .0104*s; Q = [P(.078, .011, z), P(.088+a*.95, -.018+a*.62, z*1.05), P(.088+a*.86, -.020-a*.80, z*1.02), P(.088-a*.32, -.020-a*1.06, z*.97)]; weg.append((Q, r)); S.kurve(Q, [r*1.10, r*1.02, r*.97, r*.80], .0006, tag=5, glatt=False)
        for q, f in zip(Q[:3], (1.22, 1.13, 1.08)): S.ell(q, (r*f,)*3, .004, tag=5)
        for q, f in zip(Q[1:3], (1.15, 1.1)): m = (Q[0]+Q[3])/2; d = q-m; d /= np.linalg.norm(d); S.ring(q-d*.003, d, r*f, .0011, .0012, mode=1, tag=5)
    S.zu(.007)
    S.kurve([P(.008, -.002, -.030), P(.042, -.013, -.051), P(.070, -.033, -.0515), P(.094, -.046, -.034)], [.0185, .0150, .0128, .0098], .011, tag=5, glatt=False); S.ell(P(.070, -.033, -.0515), (.0142,)*3, .005, tag=5)
    B = S.stand()
    for i in range(4): S.kurve([arm_xyz(.995+.034*i, w, .0325-.0010*i+.0012*np.sin(w/50+i*2)) for w in range(0, 361, 20)], .0046, .004, tag=5)
    # Handrücken: drei Schienen, zum Knöchel hin übereinander, Kanten in Bronze
    def kante(x, off, r_, b=.0405): q = np.array([P(x+.0035*np.cos(z*70), .09, z) for z in np.linspace(-b, b, 21)], F); t = B.treffer(q, np.tile(-o, (21, 1)).astype(F), .12); return t[((q-t)@o) < .098]+o*off
    for j, (x0, x1) in enumerate(((-.004, .030), (.022, .054), (.046, .0765))):
        off = .0050+.0022*j; umziehen(S, B, off, off-.0028, lambda S: (S.ebene(P(x0, 0, 0), -R.d, .001), S.ebene(P(x1, 0, 0), R.d, .001), S.ebene(P(0, .0045, 0), -o, .001), S.quader(P(.036, .02, 0), (.0415, .06, .0445-.002*(j == 0)), .011, .0008, M, mode=2))); S.kurve(kante(x1-.0018, off+.0002, 0), .0019, .0004, tag=1); S.kurve(kante(x1-.0062, off+.0001, 0), .0008, .0003, tag=1)
    for s in (-1, 1):
        q = np.array([P(.012-.0+a, .09, s*(.018+b)) for a, b in spirale((0, 0), .0085, .002, 60, 1.6, 26)], F); S.kurve(B.treffer(q, np.tile(-o, (26, 1)).astype(F), .12)+o*.0055, np.linspace(.0018, .0010, 26), .0004, tag=1, up=o, form=1.6)
    # Knöchelbuckel und Fingerbleche
    for (Q, r), z in zip(weg, FZ):
        S.ell(Q[0]+o*(r*.95)+R.d*.0035, (.0108, .0088, .0104), .0012, M, tag=1); S.ell(Q[0]+o*(r*.95+.0085)+R.d*.0035, (.0040, .0044, .0040), .0015, M, tag=1)
        for k_, (l0, l1) in ((0, (.40, .94)), (1, (.10, .52)), (1, (.46, .90))):
            A_, E_ = Q[k_], Q[k_+1]; ax = E_-A_; L = np.linalg.norm(ax); ax = ax/L; n = np.cross(ax, V(0, 0, 1)); n = n*np.sign(n@((A_+E_)/2-P(.088, -.020, 0))); a, b = A_+ax*L*l0, A_+ax*L*l1; r0 = r*1.10+(.0008 if l0 == .10 else 0); S.auf(); S.kurve([a, b], [r0+.0030, r0+.0040], glatt=False); S.kurve([a-ax*.02, b+ax*.02], [r0+.0010, r0+.0022], 0, mode=1, glatt=False); S.ebene(a-n*.0005, -n, .001); S.ebene(a, -ax, .0012); S.ebene(b, ax, .0012); S.zu(.0003); m_ = np.array([b-ax*.0012+(n*np.cos(w)+V(0, 0, 1)*np.sin(w))*(r0+.0042) for w in np.linspace(-1.5, 1.5, 11)]); S.kurve(m_, .0010, .0002, tag=1)
    S.ebene(P(-.055, 0, 0), -R.d, .003); S.rauh(.0005, 60, 3, 8); return S

def stiefel():
    """Rechter Stiefel: genähtes Leder mit aufgebogener Spitze, geschichtete Sohle, Riemen am Knöchel, geschobene Bleche über Spann und Zehen. Marken: 5 Leder, 0 Eisen, 1 Bronze, 7 Sohle"""
    S = Form(False); x0 = R.F[0]; Z = lambda x, y, z: V(x0+x-(z+.02)*-.10, y, z)
    S.kurve([Z(0, .165, .022), Z(0, .12, .024), Z(0, .085, .026)], [.050, .047, .047], tag=5); S.ell(Z(0, .052, .044), (.038, .050, .048), .03, tag=5); S.ell(Z(-.002, .044, -.050), (.042, .040, .085), .045, tag=5); S.ell(Z(-.004, .032, -.125), (.0435, .0245, .060), .035, tag=5); S.kurve([Z(-.006, .029, -.165), Z(-.008, .033, -.194), Z(-.009, .046, -.214)], [.025, .0175, .0075], .022, tag=5); S.ebene((0, .016, 0), (0, -1, 0), .006); B = S.stand()
    def rund(z, y, neig, off, w0=100, n=31, f=B): w = np.radians(np.linspace(-w0, w0, n)); D = np.stack([np.sin(w), np.cos(w)*np.cos(neig), np.cos(w)*np.sin(neig)], 1); return f.treffer((Z(0, y, z)+D*.16).astype(F), (-D).astype(F), .2)+D*off
    def quer(y, neig, off, w0=180, n=49): w = np.radians(np.linspace(-w0, w0, n)); D = np.stack([np.sin(w), np.cos(w)*np.sin(neig), -np.cos(w)], 1); D /= np.linalg.norm(D, axis=1)[:, None]; return B.treffer((Z(0, y, .022)+D*.18).astype(F), (-D).astype(F), .2)+D*off
    for y, a in ((.150, .0024), (.137, .0030), (.124, .0024)): S.kurve(quer(y, -.12, 0), .1, amp=a, breit=.0045)
    # Sohle: zwei Lagen, Rahmennaht
    hw = lambda z: np.interp(z, [-.160, -.10, -.04, .02, .06, .088], [.0385, .0465, .043, .0375, .036, .026])
    for y, r, g in ((.0045, .0058, 1.12), (.0135, .0046, 1.08)): S.auf(); zz = np.linspace(-.150, .060, 9); S.kurve([Z(0, y, q) for q in zz], [hw(q)*g for q in zz], 0, tag=7, glatt=False); S.kurve([Z(-.004, y, -.15), Z(-.007, y+.003, -.188), Z(-.009, y+.014, -.212)], [.038, .019, .006], .02, tag=7); S.quader((x0, y, -.05), (.12, r, .28), .003, .003, mode=2); S.zu(.0012)
    # Spannbleche: von der Zehenkappe zum Rist, jedes unter das nächste geschoben
    G = ((-.30, -.135), (-.146, -.105), (-.116, -.075), (-.086, -.046), (-.057, -.020))
    for j, (z0, z1) in enumerate(G):
        off = .0042+.0021*j; ne = -.10-.16*j; umziehen(S, B, off, off-.0030, lambda S: (S.ebene(Z(0, .03, z0), (0, np.sin(ne), -np.cos(ne)), .001), S.ebene(Z(0, .03, z1), (0, -np.sin(ne), np.cos(ne)), .001), S.ebene((0, .021+.004*j, 0), (0, -1, 0), .0015)))
    for j in range(1, 5):
        z0 = G[j][0]; ne = -.10-.16*j; q = rund(z0+.0026, .03, ne, .0042+.0021*j, 82); q = q[q[:, 1] > .0225+.004*j]; S.kurve(q, .0017, .0004, tag=1)
    for s in (-1, 1):
        for j in range(5): q = rund((G[j][0]+G[j][1])/2+.006 if j else -.152, .03, -.10-.16*j, .0046+.0021*j, 80, 33)[4 if s < 0 else -5]; S.ell(q, (.0030,)*3, .0004, tag=1)
    q = np.array([Z(a, .15, -.158+b) for a, b in spirale((0, 0), .012, .002, 90, 1.6, 26)], F); S.kurve(B.treffer(q, np.tile((0, -1., 0), (26, 1)).astype(F), .2)+V(0, .0044, 0), np.linspace(.0022, .0012, 26), .0004, tag=1, up=(0, 1, 0), form=1.6)
    # Riemen: über Kreuz um Knöchel und Ferse, dazu Schnalle außen
    for y, ne, off in ((.098, .30, .0012), (.098, -.42, .0030), (.112, .02, .0040)): S.kurve(quer(y, ne, off), .0082, .0003, tag=5, flach=.30, form=3.)
    q = quer(.112, .02, .0062)[36]; n = q-Z(0, .112, .022); n /= np.linalg.norm(n); x = np.cross(V(0, 1, 0), n); M = np.stack([x, V(0, 1, 0), n], 1); S.auf(); S.quader(q, (.0095, .0125, .0020), .0018, 0, M, tag=1); S.quader(q, (.0055, .0085, .02), .001, .0005, M, mode=1, tag=1); S.zu(.0002); S.kurve([q-x*.008+n*.001, q+x*.009+n*.0025], .0015, .0003, tag=1)
    # Fersennaht
    S.kurve(B.treffer(np.array([Z(0, y, .16) for y in np.linspace(.03, .16, 14)], F), np.tile((0, 0, -1.), (14, 1)).astype(F), .2), .0028, .002, tag=5)
    S.rauh(.0006, 50, 3, 12); S.ebene((0, 0, 0), (0, -1, 0), .001); S.ebene((0, .165, 0), (0, 1, 0), .001); return S

KASTEN = {'schulterblech': ((.06, 1.36, -.13), (.33, 1.58, .13)), 'brust': ((-.24, 1.13, -.19), (.24, 1.48, .20)), 'tier': ((-.09, -.09, -.08), (.09, .10, .06)), 'armschiene': ((.28, .97, -.09), (.52, 1.33, .09)), 'beinschiene': ((.0, .05, -.11), (.21, .57, .12)), 'hand': ((.45, .82, -.08), (.69, 1.07, .075)), 'stiefel': ((.02, -.005, -.25), (.20, .17, .13))}
if __name__ == '__main__':
    import time; D = os.path.join(ROOT, 'cache', 'bilder'); w = sys.argv[1]; h = float(sys.argv[2]) if len(sys.argv) > 2 else .001; t = time.time(); S = globals()[w](); k = KASTEN[w]; P, N, T = netz(S, *k, h); print(len(T), time.time()-t); C = FARBE[S.marke(P)]; P, N, T = duenner(S, P, N, T, len(T)//4); C = FARBE[S.marke(P)]; print(len(T), time.time()-t); m = (P.max(0)+P.min(0))/2; d = np.ptp(P, 0).max()*2.6
    zeig(P, N, T, D+'/a1.png', m+V(0, .05, -1)*d, m, 26, farbe=C); zeig(P, N, T, D+'/a2.png', m+V(-.7, .15, -.72)*d, m, 26, farbe=C); zeig(P, N, T, D+'/a3.png', m+(V(.3, .1, 1) if w == 'brust' else V(.25, -.4, -.75)*.9)*d, m, 26, farbe=C); blatt([D+'/a%d.png' % i for i in (1, 2, 3)], D+'/a.png')
