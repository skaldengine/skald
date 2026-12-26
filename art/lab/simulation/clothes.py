import numpy as np


def band(f, mat, middle, far, wide):
    from person import hose

    a, b = far
    hose(
        f,
        mat,
        [middle - [0, wide, 0], middle - [0, wide * 0.8, 0], middle + [0, wide * 0.8, 0], middle + [0, wide, 0]],
        [(a - 0.012, b - 0.012), (a + 0.004, b + 0.004), (a + 0.002, b + 0.002), (a - 0.012, b - 0.012)],
        12,
        shut=(False, False),
        var=0.3,
    )


def belt(f, p, far, bag):
    m = p.waist - [0, 0.022, 0]
    band(f, "leather", m, far, 0.024)
    f.casing("iron", m + [0.02, 0, -far[1] - 0.006], (0.022, 0.024, 0.006))
    f.casing("leather", m + [-0.035, -0.09, -far[1] - 0.034], (0.013, 0.08, 0.005), var=0.4)
    if bag:
        q = m + [far[0] + 0.03, -0.1, -0.03]
        f.casing("leather", q, (0.03, 0.065, 0.055), var=0.6)
        f.casing("leather", q + [0.012, 0.035, 0], (0.028, 0.036, 0.06), var=0.8)


def loincloth(f, p, thick):
    from person import FRONT, hose

    h, deep = p.hip, abs(p.leg[0][1][2] - p.leg[1][1][2]) / 2
    ring = [(h - [0, 0.36, 0], (0.225, 0.21 + deep * 0.6)), (h - [0, 0.05, 0], (0.2, 0.178))]
    ring += [(p.waist, (0.165, 0.138)), (p.chest * 0.4 + p.waist * 0.6, (0.17, 0.143)), (p.chest, (0.188, 0.148))]
    bottom, upper = ring[:3], ring[2:]
    for part, arc, var in ((bottom, FRONT, 0.5), (upper, (58, 122), 0.55)):
        far = thick([r for _, r in part])
        hose(f, "leather", [q for q, _ in part], far, 7, shut=(False, False), arc=arc, var=var)
    for s in (-1, 1):
        a, b = p.chest + [s * 0.085, 0, -0.135], p.neck + [s * 0.06, -0.01, -0.02]
        hose(f, "leather", [a, (a + b) / 2 + [s * 0.012, 0.012, -0.012], b], [(0.012, 0.005)] * 3, 4, var=0.4)


def cloak(f, p, mat, thick):
    from person import hose

    b, h = p.chest, p.neck
    points = [b - [0, 0.114, -0.02], b - [0, 0.11, -0.01], b + [0, 0.03, 0.005], b * 0.4 + h * 0.6]
    points.append(h + [0, 0.015, 0.01])
    wheel = thick([(0.225, 0.155), (0.25, 0.175), (0.245, 0.17), (0.175, 0.125), (0.075, 0.075)])
    hose(f, mat, points, wheel, shut=(False, False), var=0.7, folds=(8, [0.1, 0.1, 0.07, 0.05, 0.02]))
    a = b + [0.02, -0.02, -0.165]
    corner = [a - [0.03, 0.24, -0.01], a - [0.012, 0.1, 0.012], a]
    hose(f, mat, corner, [(0.045, 0.012), (0.036, 0.014), 0.02], 6, var=0.6)


def coat(f, p, thick):
    from person import hose

    h, b = p.hip, p.chest
    wind = 0.5 * (p.leg[0][2][2] + p.leg[1][2][2])
    points = [[h[0], 0.24, 0.05 + wind * 0.3], h - [0, 0.3, -0.04], h + [0, 0.05, 0.025], b, b * 0.4 + p.neck * 0.6]
    points.append(p.neck + [0, 0.01, 0.01])
    wheel = thick([(0.33, 0.31), (0.3, 0.27), (0.255, 0.21), (0.245, 0.17), (0.18, 0.13), (0.08, 0.08)])
    folds = (10, [0.14, 0.13, 0.1, 0.06, 0.03, 0])
    hose(f, "coat", points, wheel, shut=(False, False), arc=(158, 382), var=0.5, folds=folds)
    f.casing("gold", p.neck + [0.0, -0.05, -0.085], (0.018, 0.018, 0.008))


def beard(f, d):
    from person import hose

    ring = [d + [0, -0.19, -0.075], d + [0, -0.13, -0.07], d + [0, -0.07, -0.05], d + [0, -0.035, -0.045]]
    hose(f, "hair", ring, [(0.018, 0.014), (0.045, 0.034), (0.062, 0.05), (0.066, 0.042)], 8, var=0.4)


def extra(f, p, head, pieces, mat, thick):
    if "loincloth" in pieces:
        loincloth(f, p, thick)
    if "cloak" in pieces:
        cloak(f, p, mat, thick)
    if "coat" in pieces:
        coat(f, p, thick)
    if "beard" in pieces:
        beard(f, head)
