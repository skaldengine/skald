"""Maschinenpistole: gestanztes Blech, Klappschulterstütze aus Stangen. Gebaut von waffen.py"""

import numpy as np

from formen import rund
from waffen_teile import BLANK, HOLZ, LEDER, SCHWARZ, STAHL, abzug, buegel, kasten


def smg_verschluss(w, zu=(0, 0, 0)):
    x, y, z = zu
    w.dreh(BLANK, [(z + 0.020, 0), (z + 0.020, 0.0155), (z - 0.020, 0.0155), (z - 0.020, 0)], um=(x, y))
    q = np.array([[0, 0, 1], [0, 1, 0], [-1, 0, 0]], float)
    w.dreh(
        BLANK,
        [(0.02, 0.0042), (-0.034, 0.0042), (-0.036, 0.0072), (-0.051, 0.0078), (-0.054, 0.005), (-0.054, 0)],
        n=18,
        R=q,
        zu=np.array([x, y, z + 0.012]),
    )


def smg_magazin(w, zu=(0, 0, 0)):
    """Ursprung am oberen Ende, nach vorn gebogen"""
    t = np.linspace(0, 1, 14)
    y = -t * 0.176
    bug = -0.030 * t**2
    um = np.concatenate([np.stack([0.0165 + bug, y], 1), np.stack([-0.0165 + bug, y - 0.010 * t], 1)[::-1]])
    w.stanze(STAHL, um, -0.0105, 0.0105, 0.0022, zu=np.asarray(zu, float))
    for a in (-0.006, 0.006):
        r = np.concatenate([np.stack([a + 0.002 + bug, y], 1)[3:12], np.stack([a - 0.002 + bug, y], 1)[3:12][::-1]])
        w.stanze(STAHL, r, -0.0117, 0.0117, 0.0010, zu=np.asarray(zu, float))
    b = np.array([[0.020, -0.170], [-0.0215, -0.182], [-0.0225, -0.190], [0.019, -0.178]]) + [-0.030, 0]
    w.stanze(STAHL, b, -0.0125, 0.0125, 0.0014, zu=np.asarray(zu, float))


SMG_VERSCHLUSS, SMG_MAGAZIN = (0, 0.062, -0.082), (0, 0.020, -0.100)


def smg(w):
    A = (0, 0.062)
    # Gehäuse als Rohr mit Fenster: vor und hinter dem Fenster rund, dazwischen offen
    w.dreh(
        STAHL,
        [
            (0.118, 0.0),
            (0.118, 0.012),
            (0.114, 0.0165),
            (0.108, 0.0205),
            (0.092, 0.0205),
            (0.0915, 0.019),
            (0.0, 0.019),
        ],
        A,
    )
    w.dreh(STAHL, [(0.0, 0.019), (-0.056, 0.019)], A)
    w.dreh(STAHL, [(-0.112, 0.019), (-0.172, 0.019), (-0.172, 0.0205), (-0.182, 0.0205), (-0.182, 0.0)], A)
    for k in range(7):
        w.dreh(STAHL, [(0.107 - k * 0.0021, 0.0204), (0.1065 - k * 0.0021, 0.0211), (0.106 - k * 0.0021, 0.0204)], A)
    # Fensterbereich: Schale links und unten, rechts frei
    a = np.radians(np.linspace(62, 332, 25))
    ring = np.concatenate(
        [np.stack([np.cos(a), np.sin(a)], 1) * 0.019, (np.stack([np.cos(a), np.sin(a)], 1) * 0.0168)[::-1]]
    )
    um = np.array([[0, 0, 1], [0, 1, 0], [1, 0, 0]], float)
    w.stanze(STAHL, ring + [0, 0.062], -0.112, -0.056, 0.0004, R=um)
    w.dreh(
        SCHWARZ,
        [
            (-0.055, 0.0165),
            (-0.056, 0.0),
        ],
        A,
    )
    w.dreh(SCHWARZ, [(-0.1125, 0.0165), (-0.1115, 0.0)], A)
    # Schlitz des Spannhebels
    kasten(w, SCHWARZ, 0.0168, 0.01925, 0.0585, 0.0655, -0.056, 0.004, 0.0003)
    # Laufmantel mit Langlöchern, darin der Lauf
    for z in (-0.182, -0.214, -0.247, -0.280, -0.313):
        w.dreh(STAHL, [(z, 0.0135), (z, 0.0172), (z - 0.009, 0.0172), (z - 0.009, 0.0135)], A)
    for k in range(8):
        R = np.array(
            [
                [np.cos(k * np.pi / 4), -np.sin(k * np.pi / 4), 0],
                [np.sin(k * np.pi / 4), np.cos(k * np.pi / 4), 0],
                [0, 0, 1],
            ]
        )
        w.kasten(STAHL, (-0.0032, 0.0135, -0.320), (0.0032, 0.0170, -0.184), 0.0006, R, (0, 0, 0))
        p, n, t, c, u = w.t[STAHL].pop()
        w.netz(STAHL, p + [0, 0.062, 0], n, t, c)
    w.dreh(BLANK, [(-0.180, 0.0085), (-0.322, 0.0085)], A)
    w.dreh(
        STAHL,
        [
            (-0.322, 0.0),
            (-0.322, 0.0165),
            (-0.326, 0.0175),
            (-0.330, 0.0175),
            (-0.334, 0.013),
            (-0.352, 0.0122),
            (-0.356, 0.0105),
            (-0.356, 0.0052),
        ],
        A,
    )
    w.dreh(SCHWARZ, [(-0.356, 0.0053), (-0.340, 0.0048), (-0.340, 0)], A)
    # Abzugskasten, Magazinschacht, Griff
    w.stanze(
        STAHL,
        rund(
            [(0.070, 0.050), (-0.078, 0.050), (-0.078, 0.029), (-0.030, 0.026), (0.030, 0.028), (0.070, 0.040)], 0.004
        ),
        -0.0125,
        0.0125,
        0.0022,
    )
    w.stanze(
        STAHL,
        rund(
            [(-0.076, 0.056), (-0.124, 0.056), (-0.126, 0.006), (-0.120, 0.002), (-0.080, 0.002), (-0.076, 0.006)],
            0.003,
        ),
        -0.0150,
        0.0150,
        0.0022,
    )
    w.stanze(
        STAHL,
        rund([(-0.077, 0.014), (-0.127, 0.014), (-0.128, 0.001), (-0.076, 0.001)], 0.003),
        -0.0168,
        0.0168,
        0.0014,
    )
    griff = rund(
        [
            (-0.020, 0.032),
            (0.026, 0.032),
            (0.031, 0.010),
            (0.034, -0.010),
            (0.050, -0.058),
            (0.046, -0.067),
            (0.010, -0.069),
            (0.004, -0.058),
            (-0.004, -0.025),
            (-0.013, 0.004),
        ],
        0.007,
    )
    w.stanze(STAHL, griff, -0.0085, 0.0085, 0.0015)
    schale = rund(
        [
            (-0.013, 0.020),
            (0.022, 0.022),
            (0.029, 0.004),
            (0.031, -0.012),
            (0.046, -0.056),
            (0.042, -0.063),
            (0.012, -0.064),
            (0.007, -0.054),
            (-0.001, -0.022),
            (-0.009, 0.004),
        ],
        0.006,
    )
    for v in (-1, 1):
        w.stanze(HOLZ, schale, *sorted((v * 0.0080, v * 0.0158)), 0.0042)
        q = np.array([[0, 0, -v], [0, 1, 0], [v, 0, 0]], float)
        for z, y in ((0.010, 0.010), (0.028, -0.046)):
            w.dreh(
                BLANK,
                [(0, 0.0042), (-0.0010, 0.0040), (-0.0014, 0.003), (-0.0014, 0)],
                n=14,
                R=q,
                zu=np.array([v * 0.0156, y, z]),
            )
    buegel(w, STAHL, -0.014, -0.074, 0.028, 0.034)
    abzug(w, BLANK, -0.036, 0.028)
    # Kimme und Korn
    kasten(w, STAHL, -0.010, 0.010, 0.079, 0.086, 0.052, 0.082, 0.0015)
    for v in (-1, 1):
        kasten(w, STAHL, *sorted((v * 0.0022, v * 0.0095)), 0.084, 0.1005, 0.054, 0.0575, 0.0006)
        w.stanze(
            STAHL,
            rund([(-0.304, 0.076), (-0.326, 0.076), (-0.321, 0.108), (-0.309, 0.108)], 0.003),
            *sorted((v * 0.0062, v * 0.0084)),
            0.0005,
        )
    kasten(w, STAHL, -0.0084, 0.0084, 0.076, 0.081, -0.326, -0.304, 0.0008)
    kasten(w, BLANK, -0.0011, 0.0011, 0.080, 0.1000, -0.3165, -0.3135, 0.0003)
    # Klappstütze: zwei Stangen, Schulterplatte, mit Leder umwickelt
    for v in (-1, 1):
        w.rohr(
            STAHL,
            [
                (v * 0.0175, 0.062, 0.095),
                (v * 0.0178, 0.061, 0.16),
                (v * 0.0178, 0.056, 0.26),
                (v * 0.0172, 0.050, 0.318),
            ],
            0.0042,
            12,
        )
        kasten(w, STAHL, *sorted((v * 0.0140, v * 0.0235)), 0.052, 0.072, 0.086, 0.106, 0.0025)
    w.stanze(
        STAHL,
        rund(
            [
                (0.314, 0.082),
                (0.324, 0.084),
                (0.330, 0.050),
                (0.330, 0.0),
                (0.322, -0.032),
                (0.313, -0.030),
                (0.320, 0.0),
                (0.320, 0.050),
            ],
            0.004,
        ),
        -0.019,
        0.019,
        0.003,
    )
    w.zug(
        LEDER,
        [
            (0.175, 0.060, 0.0235, 0.0090, 3),
            (0.180, 0.060, 0.0265, 0.0115, 3),
            (0.215, 0.058, 0.027, 0.0120, 3),
            (0.250, 0.0565, 0.0262, 0.0115, 3),
            (0.255, 0.056, 0.0232, 0.0090, 3),
        ],
    )
    # Riemenbügel, Band um den Mantel
    w.rohr(
        STAHL,
        [(-0.0205, 0.060 + 0.010 * np.sin(t), -0.150 + 0.013 * np.cos(t)) for t in np.linspace(0, 2 * np.pi, 17)],
        0.0018,
        8,
    )
    w.wickel(LEDER, -0.205, -0.278, A, 0.0175)
