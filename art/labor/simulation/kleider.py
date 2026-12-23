"""Was die Leute über Rock und Kittel tragen: Gürtel, Tasche, Schurz, Umhang, Mantel, Bart. Jedes Stück liegt einen
Finger breit über dem darunter, damit man die Kante sieht."""

import numpy as np


def band(f, mat, mitte, weit, breit):
    """Schmaler Ring um den Leib, mit einer Kante oben und unten"""
    from figur import schlauch

    a, b = weit
    schlauch(
        f,
        mat,
        [mitte - [0, breit, 0], mitte - [0, breit * 0.8, 0], mitte + [0, breit * 0.8, 0], mitte + [0, breit, 0]],
        [(a - 0.012, b - 0.012), (a + 0.004, b + 0.004), (a + 0.002, b + 0.002), (a - 0.012, b - 0.012)],
        12,
        zu=(False, False),
        var=0.3,
    )


def guertel(f, p, weit, tasche):
    """Leder mit Schnalle, das Ende hängt herab. Wer eine Tasche trägt, hat sie rechts"""
    m = p.taille - [0, 0.022, 0]
    band(f, "leder", m, weit, 0.024)
    f.kasten("eisen", m + [0.02, 0, -weit[1] - 0.006], (0.022, 0.024, 0.006))
    f.kasten("leder", m + [-0.035, -0.09, -weit[1] - 0.034], (0.013, 0.08, 0.005), var=0.4)
    if tasche:
        q = m + [weit[0] + 0.03, -0.1, -0.03]
        f.kasten("leder", q, (0.03, 0.065, 0.055), var=0.6)
        f.kasten("leder", q + [0.012, 0.035, 0], (0.028, 0.036, 0.06), var=0.8)


def schurz(f, p, dick):
    """Lederschurz der Handwerker: Latz auf der Brust, unten fast bis zum Knie"""
    from figur import VORN, schlauch

    h, tief = p.huefte, abs(p.bein[0][1][2] - p.bein[1][1][2]) / 2
    ring = [(h - [0, 0.36, 0], (0.225, 0.21 + tief * 0.6)), (h - [0, 0.05, 0], (0.2, 0.178))]
    ring += [(p.taille, (0.165, 0.138)), (p.brust * 0.4 + p.taille * 0.6, (0.17, 0.143)), (p.brust, (0.188, 0.148))]
    unten, oben = ring[:3], ring[2:]
    for teil, bogen, var in ((unten, VORN, 0.5), (oben, (58, 122), 0.55)):
        weit = dick([r for _, r in teil])
        schlauch(f, "leder", [q for q, _ in teil], weit, 7, zu=(False, False), bogen=bogen, var=var)
    # Der Riemen um den Hals
    for s in (-1, 1):
        a, b = p.brust + [s * 0.085, 0, -0.135], p.hals + [s * 0.06, -0.01, -0.02]
        schlauch(f, "leder", [a, (a + b) / 2 + [s * 0.012, 0.012, -0.012], b], [(0.012, 0.005)] * 3, 4, var=0.4)


def umhang(f, p, mat, dick):
    """Schultertuch, vorn übereinandergelegt"""
    from figur import schlauch

    b, h = p.brust, p.hals
    punkte = [b - [0, 0.114, -0.02], b - [0, 0.11, -0.01], b + [0, 0.03, 0.005], b * 0.4 + h * 0.6]
    punkte.append(h + [0, 0.015, 0.01])
    rad = dick([(0.225, 0.155), (0.25, 0.175), (0.245, 0.17), (0.175, 0.125), (0.075, 0.075)])
    schlauch(f, mat, punkte, rad, zu=(False, False), var=0.7, falten=(8, [0.1, 0.1, 0.07, 0.05, 0.02]))
    a = b + [0.02, -0.02, -0.165]
    zipfel = [a - [0.03, 0.24, -0.01], a - [0.012, 0.1, 0.012], a]
    schlauch(f, mat, zipfel, [(0.045, 0.012), (0.036, 0.014), 0.02], 6, var=0.6)


def mantel(f, p, dick):
    """Halber Mantel über dem Rücken, vorn offen. Das Material hat zwei Seiten"""
    from figur import schlauch

    h, b = p.huefte, p.brust
    wind = 0.5 * (p.bein[0][2][2] + p.bein[1][2][2])
    punkte = [[h[0], 0.24, 0.05 + wind * 0.3], h - [0, 0.3, -0.04], h + [0, 0.05, 0.025], b, b * 0.4 + p.hals * 0.6]
    punkte.append(p.hals + [0, 0.01, 0.01])
    rad = dick([(0.33, 0.31), (0.3, 0.27), (0.255, 0.21), (0.245, 0.17), (0.18, 0.13), (0.08, 0.08)])
    falten = (10, [0.14, 0.13, 0.1, 0.06, 0.03, 0])
    schlauch(f, "mantel", punkte, rad, zu=(False, False), bogen=(158, 382), var=0.5, falten=falten)
    f.kasten("gold", p.hals + [0.0, -0.05, -0.085], (0.018, 0.018, 0.008))


def bart(f, d):
    from figur import schlauch

    ring = [d + [0, -0.19, -0.075], d + [0, -0.13, -0.07], d + [0, -0.07, -0.05], d + [0, -0.035, -0.045]]
    schlauch(f, "haar", ring, [(0.018, 0.014), (0.045, 0.034), (0.062, 0.05), (0.066, 0.042)], 8, var=0.4)


def dazu(f, p, kopf, stuecke, mat, dick):
    """Alles, was in `stuecke` steht und nicht schon mit dem Kleid entstanden ist"""
    if "schurz" in stuecke:
        schurz(f, p, dick)
    if "umhang" in stuecke:
        umhang(f, p, mat, dick)
    if "mantel" in stuecke:
        mantel(f, p, dick)
    if "bart" in stuecke:
        bart(f, kopf)
