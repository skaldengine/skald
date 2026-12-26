from shapes import *


def pol(cx, cy, r, a):
    a = math.radians(a)
    return np.array([cx + r * math.cos(a), cy + r * math.sin(a)])


def raven(mouth=True, feathers=True, eye="slot"):
    r = 43
    C = (126, 84)
    D = (126, 170)
    o = arc(*C, r, -58, -270, 200)
    u = arc(*D, r, -90, 75, 120)
    p = np.r_[o, u[1:]]
    t = length(p)
    t /= t[-1]
    w = np.interp(t, [0, 0.12, 0.34, 0.6, 0.85, 1], [47, 46, 38, 42, 49, 50])
    w = np.convolve(np.pad(w, 20, "edge"), np.ones(41) / 41, "valid")
    k = band(p, w)
    a = math.radians(-58)
    q = p[0]
    n = np.array([math.cos(a), math.sin(a)])
    outside = q + n * w[0] / 2
    inside = q - n * w[0] / 2
    tg = np.array([-n[1], n[0]])
    sp = np.array([238, 103.0])
    upper = bezier(outside, outside + tg * 34, (222, 58), sp)
    bottom = bezier(sp, (212, 76), (178, 66), inside - tg * 2)
    schn = Polygon(np.r_[upper, bottom, [inside], [q - tg * 6]]).buffer(0)
    k = unary_union([k, schn.buffer(0.3)])
    if mouth:
        m = np.array(bezier((232, 95), (212, 70), (192, 63), (168, 64), 80))
        s = np.linspace(0, 1, 80)
        k = k.difference(band(m, np.interp(s, [0, 0.15, 1], [5.5, 4.2, 0.4])))
    if eye == "slot":
        e = Point(0, 0).buffer(13, 128).intersection(Point(0, 13.5).buffer(13 + 3.2, 128))
        e = Polygon([(-9, -3.4), (8.5, 1.2), (5, 4.6), (-1, 5)]).buffer(1.1)
        k = k.difference(affinity.translate(affinity.rotate(e, 8, origin=(0, 0)), 154, 48))
    else:
        k = k.difference(Point(152, 48).buffer(6))
    if feathers:
        R1, R0 = r + 25, r - 25
        g = 4.6
        b = (R1 - R0 - 2 * g) / 3
        parts = []
        for i, finish in enumerate([206, 180, 156]):
            ro = R1 - i * (b + g)
            ri = ro - b
            into = [46, 48, 52][i]
            off = arc(*D, ro, 70, finish, 120)
            inn = arc(*D, ri, finish - into, 70, 120)
            sp0 = off[-1]
            kn = inn[0]
            A = math.radians(finish)
            B = math.radians(finish - into)
            t1 = np.array([-math.sin(A), math.cos(A)])
            t2 = np.array([-math.sin(B), math.cos(B)])
            l = np.linalg.norm(sp0 - kn)
            lock = bezier(sp0, sp0 - t1 * l * 0.55, kn + t2 * l * 0.18, kn, 40)
            parts.append(Polygon(np.r_[off, lock[1:-1], inn]).buffer(0))
        trunk = k
        k = unary_union([k, *parts])
        for i in (0, 1):
            rr = R1 - (i + 1) * b - i * g - g / 2
            s = arc(*D, rr, 38 + i * 6, 80, 80)
            k = k.difference(band(s, np.linspace(0.2, g, 80)))
    k = k.buffer(-0.5, 32).buffer(1.0, 32).buffer(-0.5, 32)
    throat = k.buffer(11, 64).buffer(-11, 64).intersection(box(118, 40, 172, 110))
    k = unary_union([k, throat]).difference(affinity.translate(affinity.rotate(e, 8, origin=(0, 0)), 154, 48))
    k = affinity.skew(k, -5, 0, origin=(128, 128))
    x0, y0, x1, y1 = k.bounds
    f = 206 / (y1 - y0)
    k = affinity.scale(k, f, f, origin=(x0, y0))
    x0, y0, x1, y1 = k.bounds
    c = k.centroid.x * 0.45 + (x0 + x1) / 2 * 0.55
    return affinity.translate(k, 128 - c, 128 - (y0 + y1) / 2)


if __name__ == "__main__":
    G = "#F2A541"
    K = "#0F1217"
    W = "#F4EFE6"

    def sv(d, s, bg, c):
        return (
            f'<svg width="{s}" height="{s}" viewBox="0 0 256 256">'
            f'<rect width="256" height="256" rx="56" fill="{bg}"/>'
            f'<path fill-rule="evenodd" fill="{c}" d="{d}"/></svg>'
        )

    h = '<!doctype html><meta charset=utf-8><body style="margin:0;background:#8a8f98;padding:16px;width:1100px">'
    for v in [dict(mouth=False)]:
        d = route(raven(**v))
        h += (
            '<div style="display:flex;gap:16px;align-items:end;margin-bottom:12px">'
            + sv(d, 420, K, G)
            + sv(d, 200, G, K)
            + sv(d, 200, W, K)
            + sv(d, 64, K, G)
            + sv(d, 32, K, G)
            + sv(d, 16, K, G)
            + "</div>"
        )
    open("probe2.html", "w").write(h)
