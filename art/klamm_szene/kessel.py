"""Statue, Blöcke und Schwellen im Wasser"""

import numpy as np

from klamm import FAELLE, POOL, STATUE, breite, fluss_x, pfad_x, spiegel
from .bausteine import M1, M2, by, ding_block


def statue(ding):
    """Statue und zwei Feuerschalen: warmes Licht auf der Schattenseite"""
    # ---------------- Statue
    ding("gothic_statue", (STATUE[0], -0.55, STATUE[1]), 180, 8.9, name='"statue"', tags='["statue"]')
    # Feuerschalen links und rechts: warmes Licht auf der Schattenseite
    for sx, sz in ((-5.0, 4.6), (3.9, 4.9)):
        x, z = STATUE[0] + sx, STATUE[1] + sz
        ding("rock_moss_set_01_rock04", (x, -1.62, z), 40 * sx, 1.5, tags='["block"]')
        ding("schale", (x, 0.16, z), 30 * sx, 1.45, glow=1, fire="{ pos = [0, 1.2, 0], scale = 2.0, power = 24 }")


def bloecke(r, ding):
    """Blöcke im und am Wasser"""
    for _ in range(46):
        z = r.uniform(-21, 72)
        s = r.choice([-1, 1])
        q = breite(z) / 2 + r.normal(0.2, 1.0)
        x = float(fluss_x(z)) + s * q
        if abs(x - float(pfad_x(z))) < 2.2 or (x < float(pfad_x(z)) and r.random() < 0.5):
            continue
        k = r.uniform(0.45, 1.0) if r.random() < 0.75 else r.uniform(1.1, 1.8)
        ding(
            r.choice(M1 + M2),
            (x, by(x, z) - 0.28 * k, z),
            r.uniform(0, 360),
            k,
            r.uniform(-12, 12),
            r.uniform(-12, 12),
            tags='["block"]',
            collider='{ shape = "sphere", size = [0.8] }',
        )
    for z in (-19.5, -18.6, -17.6, 4.0, 5.2, 6.0, 32.0, 33.5, 34.6, 66, 68):
        for _ in range(5):
            x = float(fluss_x(z)) + r.uniform(-0.55, 0.55) * breite(z)
            k = r.uniform(0.3, 0.8)
            ding(
                r.choice(M1 + M2),
                (x, by(x, z) - 0.1 * k, z + r.uniform(-0.7, 0.7)),
                r.uniform(0, 360),
                k,
                r.uniform(-14, 14),
                r.uniform(-14, 14),
                tags='["block"]',
            )


def schwellen(r, ding):
    """Schwellen: eine Reihe Steine bricht jede Stufe, das Wasser fällt dazwischen durch"""
    q = np.random.default_rng(23)
    for z0 in (-19.2, 4.2, 32.4, 65.6):
        for u in np.arange(-0.62, 0.63, 0.115):
            if q.random() < 0.22:
                continue
            z = z0 + q.uniform(-0.55, 0.7)
            x = float(fluss_x(z)) + (u + q.uniform(-0.03, 0.03)) * breite(z)
            k = q.uniform(0.42, 0.95)
            ding(
                q.choice(M1 + M2),
                (x, float(spiegel(z0 - 0.8)) - q.uniform(0.05, 0.42) * k - 0.12, z),
                q.uniform(0, 360),
                k,
                q.uniform(-14, 14),
                q.uniform(-14, 14),
                tags='["block"]',
            )
    for _ in range(34):
        a = r.uniform(-np.pi, 0)
        R = POOL[2] - r.uniform(-1, 5)
        x, z = POOL[0] + R * np.cos(a), POOL[1] + R * np.sin(a) / 1.12
        k = r.uniform(0.6, 2.0)
        if np.hypot(x - STATUE[0], z - STATUE[1]) < 5.5 or ding_block(x, z, k):
            continue
        ding(
            r.choice(M1 + M2),
            (x, by(x, z) - 0.25 * k, z),
            r.uniform(0, 360),
            k,
            r.uniform(-14, 14),
            r.uniform(-14, 14),
            tags='["block"]',
        )
    for a in np.linspace(0, 2 * np.pi, 13, endpoint=False):
        x, z = (
            STATUE[0] + (6 + r.uniform(-0.6, 1)) * np.cos(a),
            STATUE[1] + 0.4 + (5.4 + r.uniform(-0.6, 1)) * np.sin(a),
        )
        k = r.uniform(0.8, 1.7)
        ding(
            r.choice(M1 + M2),
            (x, by(x, z) + 0.35 * k, z),
            r.uniform(0, 360),
            k,
            r.uniform(-14, 14),
            r.uniform(-14, 14),
            tags='["block"]',
        )


def fallsteine(ding):
    """Steine in den Wasserfällen: an der Kante teilen sie das Wasser, auf den Absätzen spritzt es"""
    q = np.random.default_rng(31)
    for w in FAELLE:
        b, x0, z0, o = w["b"], w["x"], w["z"], w["oben"]
        for u, dy, dz, k in (
            ((-0.54, -0.45, -0.9, 1.5), (-0.17, -0.38, -0.3, 0.95), (0.22, -0.34, -0.4, 1.1), (0.56, -0.4, -0.9, 1.6))
            if b > 4
            else ((-0.62, -0.75, -1.0, 1.0), (0.6, -0.75, -1.0, 1.1))
        ):
            ding(
                q.choice(M1 + M2),
                (x0 + u * b, o + dy - 0.15 * k, z0 + dz),
                q.uniform(0, 360),
                k,
                q.uniform(-14, 14),
                q.uniform(-14, 14),
                tags='["block"]',
            )
        for u, h, dz, k in (
            ((-0.62, 0.10, -0.2, 2.6), (0.60, 0.13, -0.2, 2.8), (0.12, 0.02, 0.6, 2.2), (-0.35, 0.01, 1.0, 1.9))
            if b > 4
            else ((1.25, 0.06, 0.35, 2.0), (-1.3, 0.07, 0.2, 1.7), (0.9, 0.27, -0.3, 1.5), (-0.55, 0.30, -0.4, 1.4))
        ):
            ding(
                q.choice(M1 + M2),
                (x0 + u * b, o * h, z0 + dz),
                q.uniform(0, 360),
                k,
                q.uniform(-20, 20),
                q.uniform(-20, 20),
                tags='["block"]',
            )
