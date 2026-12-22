"""Kopf eines Erleuchteten: halb geschlossene Augen, Lockenhaar mit Scheitelwulst, lange Ohren. Kinn bei y −1, Scheitel bei 1, blickt nach −z"""
from sdf import *
def spiegel(p): q = p.copy(); q[:, 0] = np.abs(q[:, 0]); return q
def gesicht(p):
    q = spiegel(p); d = ell(q, (0, .30, .12), (.78, .82, .90)); d = smin(d, ell(q, (0, -.24, -.10), (.68, .80, .70)), .25); d = smin(d, ell(q, (0, -.80, -.48), (.24, .19, .22)), .28); d = smin(d, ell(q, (.36, -.33, -.44), (.29, .33, .27)), .22)
    d = smin(d, limb(q, (0, -.7, .12), (0, -1.75, .22), [(0, .44), (.5, .42), (1, .58)]), .16)                                       # Hals mit drei Falten
    for y in (-1.10, -1.24, -1.40): d = d+.030*np.exp(-((p[:, 1]-y-.10*(p[:, 2]+.2))/.022)**2)*st(-.9, -1.02, p[:, 1])
    d = smax(d, -ell(q, (.33, .055, -.90), (.27, .125, .20)), .15)                                                                    # Augenhöhlen
    d = smin(d, limb(q, (0, .20, -.74), (0, -.30, -.97), [(0, .055), (.55, .085), (.88, .125), (1, .10)]), .13); d = smin(d, ell(q, (.115, -.315, -.86), (.085, .068, .095)), .06); d = smax(d, -ell(q, (.065, -.385, -.90), (.036, .022, .05)), .03)
    d = smin(d, poly(q, [(.05, .165, -.79), (.20, .265, -.785), (.38, .28, -.715), (.56, .19, -.585), (.66, .06, -.45)], [.018, .026, .028, .024, .012]), .055)      # Brauenbogen
    d = smin(d, ell(q, (.315, .015, -.655), (.215, .120, .155), rot('y', -20)), .035)                                                # gewölbtes Lid
    lid = np.interp(q[:, 0], [.10, .18, .30, .42, .53], [-.030, -.058, -.075, -.055, -.005]).astype(F); vorn = st(-.45, -.6, p[:, 2])*st(.08, .13, q[:, 0])*st(.56, .50, q[:, 0]); d = d+.030*np.exp(-((p[:, 1]-lid)/.011)**2)*vorn; d = d+.014*np.exp(-((p[:, 1]-lid-.135+.35*(q[:, 0]-.31)**2)/.014)**2)*vorn
    # Lippen: geschwungen, Mundwinkel leicht gehoben
    d = smin(d, poly(q, [(0, -.492, -.835), (.065, -.470, -.832), (.15, -.492, -.785), (.245, -.500, -.700)], [.040, .046, .034, .010]), .045); d = smin(d, poly(q, [(0, -.592, -.815), (.09, -.588, -.800), (.17, -.558, -.755), (.24, -.512, -.700)], [.056, .052, .036, .010]), .045)
    mund = np.interp(q[:, 0], [0, .06, .15, .27], [-.545, -.538, -.532, -.498]).astype(F); d = d+.036*np.exp(-((p[:, 1]-mund)/.012)**2)*st(-.55, -.66, p[:, 2])*st(.30, .25, q[:, 0]); d = d+.022*np.exp(-(q[:, 0]/.030)**2-((p[:, 1]+.425)/.035)**2)*(p[:, 2] < -.6); d = d+.020*np.exp(-((p[:, 1]+.68)/.035)**2-(q[:, 0]/.16)**2)*(p[:, 2] < -.6)
    d = smin(d, ball(q, (0, .29, -.775), .042), .012)                                                                                  # Mal zwischen den Brauen
    o = ell(q, (.80, -.02, .10), (.085, .36, .21), rot('x', -8)); o = smin(o, ell(q, (.775, -.52, .02), (.070, .30, .115)), .10); o = smax(o, -ell(q, (.90, .03, .06), (.075, .24, .12)), .05); o = smax(o, -ell(q, (.80, -.60, .02), (.12, .14, .045)), .03); return smin(d, o, .04)
def haar(p):
    c, r = V(0, .30, .14), V(.835, .875, .955); q = (p-c)/r; k = ln(q).clip(1e-6); n = q/k[:, None]; grund = ell(p, c, r)
    linie = .40+.10*np.cos(np.clip(np.abs(p[:, 0])/.62, 0, 1)*np.pi)*(p[:, 2] < 0)-1.15*st(-.35, .35, p[:, 2])+.0; d = smax(grund, (linie-p[:, 1])*.8, .05)
    sch = ell(p, (0, 1.10, .22), (.36, .34, .38)); d = smin(d, sch, .10)
    # Locken: Reihen kleiner Schnecken auf der Kugel
    def locken(n, nr):
        b = np.arcsin(np.clip(n[:, 1], -1, 1)); z = np.floor(b*nr+.5); br = (b*nr+.5) % 1-.5; m = np.maximum(np.round(2*np.pi*nr*np.cos(z/nr)*.95), 1); a = np.arctan2(n[:, 0], -n[:, 2])/(2*np.pi)*m+.5*(z % 2); ar = a % 1-.5; h = np.hypot(ar, br); return np.sqrt(np.clip(1-(h/.56)**2, 0, 1))*(1+.22*np.sin(h*20+np.arctan2(br, ar)))
    l = np.where(sch < grund, locken((p-V(0, 1.10, .22))/V(.36, .34, .38)/ln((p-V(0, 1.10, .22))/V(.36, .34, .38)).clip(1e-6)[:, None], 4.2), locken(n, 10.5)); return d-.052*l.astype(F)
def kopf(p): return np.minimum(gesicht(p), haar(p))
