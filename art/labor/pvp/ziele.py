"""Worum es geht: die Fahne einer Mannschaft und die Ladung. Ursprung unten in der Mitte, −z zeigt vom Rücken weg.
python art/labor/pvp/ziele.py [--blick]"""

import sys

import numpy as np

import netz
from formen import Waffe
from sdf import noise

F = np.float32
LIEGT = np.array([[1.0, 0, 0], [0, 0, -1], [0, 1, 0]])  # Drehkörper stehen: −z wird oben


def tuch(w, breit=0.74, hoch=0.50, oben=1.47):
    """Ein Rechteck Leinen am Mast: hängt am freien Ende durch, wirft Wellen, der Rand ist ausgefranst"""
    nx, ny = 75, 51
    A, B = np.meshgrid(np.linspace(0, 1, nx), np.linspace(0, 1, ny), indexing="ij")
    r = np.random.default_rng(5)
    # Ausgefranst: das letzte Stück am freien Ende und unten endet überall woanders
    f = np.convolve(r.random(ny + 4), [0.2, 0.3, 0.3, 0.2], "same")[2:-2] - 0.3
    franse = 1 - (0.02 + 0.10 * f[None] + 0.012 * r.random((1, ny))) * A**14
    saum = 1 - 0.03 * r.random((nx, 1)) * B**9
    x = 0.016 + A * franse * breit * (0.93 - 0.05 * B)
    y = oben - B * saum * hoch * (1 - 0.04 * A) - 0.15 * A**1.7 - 0.02 * np.sin(A * 9 + B * 2) * A
    z = 0.050 * np.sin(A * 10.5 + B * 2.6) * A**0.7 + 0.018 * np.sin(A * 23 - B * 5 + 1.0) * A
    P = np.stack([x, y, z], -1).reshape(-1, 3)
    P[:, 2] += noise((P * 1.0).astype(F), 9, 2, seed=8) * 0.012 * A.ravel()
    i = (np.arange(nx - 1)[:, None] * ny + np.arange(ny - 1)).ravel()
    T = np.concatenate([np.stack([i, i + ny, i + ny + 1], 1), np.stack([i, i + ny + 1, i + 1], 1)])
    # Zwei Löcher von Kugeln
    m = P[T].mean(1)
    for a, b, g in ((0.50, 1.24, 0.013), (0.31, 1.13, 0.010)):
        T = T[np.hypot(m[:, 0] - a, m[:, 1] - b) > g]
        m = P[T].mean(1)
    N = netz.normalen(P, T)
    C = np.zeros((len(P), 4), F)
    # Dunkler in den Falten und unten, wo es über den Boden geschleift ist
    C[:, 0] = np.clip(0.82 + 7 * (P[:, 2] - P[:, 2].mean()) * 0.5, 0.45, 1)
    C[:, 1] = np.clip(A.ravel() * 1.6 - 1.0, 0, 1) * 0.8
    C[:, 2] = np.clip(0.42 + 0.45 * noise(P.astype(F), 5, 3, seed=2), 0, 1)
    w.netz("pvp_tuch", P + N * 0.0007, N, T, C)
    w.netz("pvp_tuch", P - N * 0.0007, -N, T[:, ::-1], C)
    # Schlaufen am Mast
    for h in (1.44, 1.29, 1.14, 1.00):
        w.dreh("pvp_tuch", [(0, 0.0165), (-0.036, 0.0165)], n=20, R=LIEGT, zu=(0, h, 0))


def fahne():
    w = Waffe()
    w.dreh(
        "pvp_stahl",
        [(0, 0.0), (0, 0.165), (-0.010, 0.170), (-0.016, 0.160), (-0.022, 0.05), (-0.022, 0.0)],
        n=36,
        R=LIEGT,
    )
    w.dreh("pvp_farbe", [(-0.020, 0.030), (-0.13, 0.026), (-0.135, 0.0)], n=20, R=LIEGT)
    w.dreh("pvp_stahl", [(-0.02, 0.0128), (-1.50, 0.0128)], n=18, R=LIEGT)
    w.dreh(
        "pvp_farbe", [(-1.495, 0.0128), (-1.50, 0.021), (-1.515, 0.024), (-1.53, 0.019), (-1.538, 0.0)], n=20, R=LIEGT
    )
    for k in range(4):
        a = np.pi / 4 + k * np.pi / 2
        c = np.array([np.cos(a), 0, np.sin(a)]) * 0.125
        w.dreh("pvp_blech", [(-0.012, 0.012), (-0.026, 0.012), (-0.028, 0.0)], n=6, R=LIEGT, zu=c)
    tuch(w)
    return w


def ladung():
    """Vier Kartuschen in einem Blech, zwei Gurte, oben ein Kasten mit Uhr und Lampen, dazwischen Kabel"""
    w = Waffe()
    k = Waffe.kasten
    k(w, "pvp_blech", (-0.165, 0, -0.060), (0.165, 0.012, 0.060), 0.003)
    k(w, "pvp_blech", (-0.165, 0, 0.050), (0.165, 0.250, 0.060), 0.003)
    for i in range(4):
        x = -0.120 + i * 0.080
        prof = [(0.0, 0.0), (0.0, 0.034), (-0.006, 0.0375), (-0.215, 0.0375), (-0.232, 0.030), (-0.236, 0.014)]
        prof += [(-0.250, 0.013), (-0.252, 0.0)]
        w.dreh(
            "pvp_farbe" if i in (0, 3) else "pvp_helm", prof, n=26, var=0.35 + i * 0.09, R=LIEGT, zu=(x, 0.012, 0.004)
        )
    for y in (0.070, 0.185):
        k(w, "pvp_tasche", (-0.170, y - 0.013, -0.038), (0.170, y + 0.013, -0.0335), 0.0015)
        for s in (-1, 1):
            k(w, "pvp_tasche", (s * 0.1685 - 0.0025, y - 0.013, -0.036), (s * 0.1685 + 0.0025, y + 0.013, 0.058), 0.001)
        k(w, "pvp_stahl", (-0.020 + y * 0.2, y - 0.018, -0.0425), (0.022 + y * 0.2, y + 0.018, -0.0375), 0.002)
    # Kasten mit Anzeige
    k(w, "pvp_helm", (-0.082, 0.105, -0.078), (0.070, 0.176, -0.036), 0.005, var=0.7)
    k(w, "pvp_spalt", (-0.070, 0.124, -0.0795), (0.018, 0.165, -0.0775), 0.0006)
    for j, (x, breit) in enumerate(((-0.060, 0.012), (-0.042, 0.012), (-0.020, 0.012), (-0.002, 0.012))):
        for y in (0.129, 0.143, 0.157):
            k(w, "pvp_signal", (x, y, -0.0803), (x + breit, y + 0.0032, -0.0793), 0.0002)
        for s, yy in ((0, 0.131), (1, 0.145)):
            if (j + s) % 3 != 1:
                k(
                    w,
                    "pvp_signal",
                    (x + s * (breit - 0.003), yy, -0.0803),
                    (x + s * (breit - 0.003) + 0.003, yy + 0.012, -0.0793),
                    0.0002,
                )
    w.dreh("pvp_signal", [(0.001, 0.0055), (-0.004, 0.0048), (-0.006, 0.0)], n=14, zu=(0.045, 0.158, -0.078))
    for x, y in ((0.036, 0.132), (0.054, 0.132)):
        w.dreh(
            "pvp_stahl",
            [(0.001, 0.0062), (-0.003, 0.0058), (-0.003, 0.003), (-0.014, 0.0022), (-0.015, 0)],
            n=12,
            zu=(x, y, -0.078),
        )
    # Kabel von jeder Kartusche zum Kasten
    r = np.random.default_rng(3)
    for i in range(4):
        x = -0.120 + i * 0.080
        ziel = np.array([-0.060 + i * 0.036, 0.176, -0.055])
        a = np.array([x, 0.260, 0.004])
        t = np.linspace(0, 1, 15)[:, None]
        m = (a + ziel) / 2 + [r.uniform(-0.02, 0.02), 0.055 + 0.02 * r.random(), -0.045]
        p = (1 - t) ** 2 * a + 2 * t * (1 - t) * m + t * t * ziel
        w.rohr("pvp_kabel" if i % 2 else "pvp_farbe", p, 0.0032, 8)
    # Griff
    w.rohr(
        "pvp_leder",
        [
            (-0.09, 0.248, 0.056),
            (-0.088, 0.290, 0.056),
            (-0.07, 0.308, 0.056),
            (0.07, 0.308, 0.056),
            (0.088, 0.290, 0.056),
            (0.09, 0.248, 0.056),
        ],
        0.0085,
        12,
    )
    return w


if __name__ == "__main__":
    fahne().schreibe("pvp_fahne")
    ladung().schreibe("pvp_ladung")
    if "--blick" in sys.argv:
        import punktbild

        for n in ("fahne", "ladung"):
            a = ("rechts", "auge", punktbild.schraeg(200, 15), punktbild.schraeg(160, 15))
            punktbild.bild(punktbild.modell("pvp_" + n), a, 520).save("cache/pvp_z_%s.png" % n)
