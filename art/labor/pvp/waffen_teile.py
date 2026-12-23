"""Was an mehreren Waffen vorkommt: Stoffe, Abzug, Bügel, Schrotpatrone"""

import numpy as np

STAHL, BLANK, HOLZ = "pvp_waffe_stahl", "pvp_waffe_blank", "pvp_waffe_holz"
LEDER, SCHWARZ, ROT, MESSING = "pvp_waffe_leder", "pvp_waffe_schwarz", "pvp_waffe_rot", "pvp_messing"


def kasten(w, stoff, x0, x1, y0, y1, z0, z1, fase=0.001, **k):
    w.kasten(stoff, (x0, y0, z0), (x1, y1, z1), fase, **k)


def buegel(w, stoff, z0, z1, y, tief, breit=0.009, dick=0.0022):
    """Abzugsbügel von z0 (hinten) bis z1 (vorn)"""
    t = np.linspace(0, np.pi, 22)
    m, h = (z0 + z1) / 2, abs(z1 - z0) / 2
    z = m + h * np.sign(np.cos(t)) * np.abs(np.cos(t)) ** 0.55
    w.band(stoff, np.stack([z, y - tief * np.sin(t) ** 0.6], 1), breit, dick)


def abzug(w, stoff, z, y, hoch=0.026):
    t = np.linspace(0, 1, 9)
    v = np.stack([z - 0.005 * np.sin(t * np.pi) - 0.001, y - t * hoch], 1)
    h = np.stack([z + 0.006 - 0.0048 * np.sin(t * np.pi) - 0.003 * t, y - t * hoch], 1)
    w.stanze(stoff, np.concatenate([v, h[::-1]]), -0.003, 0.003, 0.0008)


def patrone(w, zu, R, lang=0.056, r=0.0092):
    w.dreh(ROT, [(0.012, r), (-lang + 0.013, r), (-lang + 0.012, r - 0.0012), (-lang + 0.0128, 0)], n=16, R=R, zu=zu)
    w.dreh(
        MESSING,
        [(0.013, 0.0), (0.013, r + 0.0010), (0.0112, r + 0.0010), (0.0108, r + 0.0003), (0, r + 0.0003), (0, r)],
        n=16,
        R=R,
        zu=zu,
    )
