"""Einzelne Klänge der Klangszene: Schritte (aufbereitet), Vögel, Grillen, Tropfen, Tür, Becher (gerechnet)
python art/labor/klang/klaenge.py"""

import os
import numpy as np
from scipy.signal import resample_poly
from ton import R, WURZEL, band, lesen, schreiben

LAGER = os.path.join(WURZEL, "cache/lager/sounds")  # gefüllt von art/labor/lager.py


def schritte():
    """Aufnahmen aus dem Lager (Quellen in LICENCES.md): mono, Einsatz am Anfang, gleich laut"""
    for alt, neu, laut in (
        ("stein", "stone", -21),
        ("kies", "gravel", -23),
        ("moos", "grass", -25),
        ("wasser", "water", -22),
    ):
        for i in range(1, 7):
            x, r = lesen(os.path.join(LAGER, "schritt_%s_%d.wav" % (alt, i)))
            x = x.mean(1)
            if r != R:
                x = resample_poly(x, R // np.gcd(R, r), r // np.gcd(R, r))
            x = band(x, lo=45)
            los = np.argmax(np.abs(x) > 0.06 * np.abs(x).max())
            x = x[max(0, los - 200) :]
            x[:120] *= np.linspace(0, 1, 120)
            x[-1500:] *= np.linspace(1, 0, 1500)
            schreiben("klang_step_%s_%d" % (neu, i), x, rms=laut)


def dielen():
    """Schritt auf Bretterboden: Absatz regt Biegemoden der Dielen an, der Ballen folgt leiser"""
    for i in range(6):
        r = np.random.RandomState(40 + i)
        n = int(0.42 * R)
        t = np.arange(n) / R
        y = np.zeros(n)
        g = r.uniform(74, 96)
        for ab, laut in ((0, 1.0), (r.uniform(0.07, 0.11), 0.42)):
            s = np.maximum(t - ab, 0)
            an = t >= ab
            for q, a, d in (
                (1, 1, 0.055),
                (2.3, 0.8, 0.035),
                (3.7, 0.5, 0.024),
                (5.6, 0.42, 0.016),
                (8.4, 0.25, 0.01),
                (13, 0.12, 0.007),
            ):
                f = g * q * r.uniform(0.94, 1.06)
                y += (
                    an
                    * laut
                    * a
                    * r.uniform(0.7, 1.2)
                    * np.sin(2 * np.pi * f * s + r.uniform(0, 1))
                    * np.exp(-s / d)
                )
            y += an * laut * 0.5 * band(r.randn(n), 700, 4200, 1) * np.exp(-s / 0.006)
        if i % 3 == 1:
            # Eine Diele knarrt leise
            f = np.cumsum(230 + 60 * np.sin(t * 9)) / R
            k = (np.sin(2 * np.pi * f) > 0.93) * np.exp(-(((t - 0.2) / 0.07) ** 2))
            y += 0.6 * band(k, 300, 2600, 1)
        schreiben("klang_step_wood_%d" % (i + 1), y * np.minimum(t / 0.001, 1), rms=-22)


def voegel():
    """Rufe aus gleitenden Tönen: kurze Motive, jedes in Varianten"""
    arten = [
        [(0, 0.09, 3600, 4300), (0.13, 0.09, 3600, 4300), (0.27, 0.30, 4500, 3300)],
        [(k * 0.085, 0.055, 5200 - 90 * k, 6100 - 160 * k) for k in range(9)],
        [(0, 0.22, 2500, 2950), (0.30, 0.16, 2950, 2300), (0.50, 0.38, 2350, 2600)],
        [(k * 0.16, 0.11, 4100 + 500 * (k % 2), 3700 + 700 * (k % 2)) for k in range(6)],
    ]
    for a, motiv in enumerate(arten):
        for v in range(3):
            r = np.random.RandomState(100 + a * 10 + v)
            hoch = r.uniform(0.92, 1.09)
            ende = max(s + d for s, d, *_ in motiv) + 0.15
            y = np.zeros(int(ende * R))
            for s, d, f0, f1 in motiv:
                n = int(d * r.uniform(0.9, 1.12) * R)
                u = np.linspace(0, 1, n)
                f = hoch * (f0 + (f1 - f0) * u**1.4) * (1 + 0.012 * np.sin(2 * np.pi * r.uniform(26, 40) * u * d))
                w = np.sin(2 * np.pi * np.cumsum(f) / R) + 0.10 * np.sin(4 * np.pi * np.cumsum(f) / R)
                k = int((s + r.uniform(-0.006, 0.006) + 0.01) * R)
                w = w * np.sin(np.pi * u) ** 0.7 * r.uniform(0.7, 1) * (1 + 0.15 * band(r.randn(n), hi=300, n=1))
                y[k : k + n] += w[: len(y) - k]
            schreiben("klang_bird_%d_%d" % (a + 1, v + 1), y, spitze=-6)


def grillen():
    """Schleife aus vielen Grillen, Stereo, 16 s"""
    n = 16 * R
    r = np.random.RandomState(7)
    y = np.zeros((n, 2))
    for _ in range(26):
        f, takt = r.uniform(3900, 5200), round(16 * r.uniform(1.6, 2.9)) / 16
        laut, p = r.uniform(0.15, 1) ** 2, r.uniform(0.05, 0.95)
        t = np.arange(n) / R
        ph = (t * takt + r.rand()) % 1
        puls = np.sin(np.pi * np.clip(ph * 26 % 2, 0, 1)) ** 2 * (ph < 0.26)
        w = np.sin(2 * np.pi * round(f * 16) / 16 * t) * puls * laut
        y += w[:, None] * np.array([np.cos(p * 1.57), np.sin(p * 1.57)])
    schreiben("klang_crickets", y, rms=-34)


def tropfen():
    """Tropfen in Wasser: Aufschlag und eine Luftblase, deren Ton steigt (Minnaert)"""
    for i in range(8):
        r = np.random.RandomState(60 + i)
        n = int(0.32 * R)
        t = np.arange(n) / R
        y = 0.35 * band(r.randn(n), 1500, 9000, 1) * np.exp(-t / 0.0022)
        for b in range(1 + (r.rand() < 0.6) + (r.rand() < 0.3)):
            s = np.maximum(t - r.uniform(0.004, 0.03) * (1 + 2 * b), 0)
            f = r.uniform(700, 2300)
            ph = 2 * np.pi * f * (s + r.uniform(3, 9) * s * s)
            y += 0.9**b * np.sin(ph) * np.exp(-s / r.uniform(0.012, 0.03)) * (s > 0)
        schreiben("klang_drip_%d" % (i + 1), y * np.exp(-t / 0.2), spitze=-5)


@__import__("numba").njit(cache=True)
def _reibung(tempo, rau, f, d, a):
    """Haftgleiten: die Angel ruckt, jeder Ruck regt die Moden des Türblatts an"""
    n, m = len(tempo), len(f)
    y = np.zeros(n)
    s1, s2 = np.zeros(m), np.zeros(m)
    weg, grenze = 0.0, 1.0
    c = 2 * np.exp(-1 / (d * 48000)) * np.cos(2 * np.pi * f / 48000)
    q = np.exp(-2 / (d * 48000))
    for i in range(n):
        weg += tempo[i]
        k = 0.0
        if weg > grenze:
            weg = 0.0
            grenze = 0.8 + 0.5 * rau[i]
            k = 0.5 + rau[i]
        for j in range(m):
            v = c[j] * s1[j] - q[j] * s2[j] + k * a[j]
            s2[j], s1[j] = s1[j], v
            y[i] += v
    return y


def tuer():
    r = np.random.RandomState(8)
    f = np.array([212, 347, 508, 731, 1090, 1480, 2130, 3050.0])
    d = np.array([0.03, 0.026, 0.022, 0.018, 0.013, 0.01, 0.007, 0.005])
    a = np.array([0.5, 0.8, 1, 0.9, 0.8, 0.6, 0.5, 0.3]) * f / 900
    for name, dauer, hoch in (("open", 1.25, 1.0), ("close", 1.0, 0.85)):
        n = int(dauer * R)
        t = np.linspace(0, 1, n)
        z = (
            90
            + 190 * np.sin(np.pi * t**0.7) ** 2 * (1 + 0.4 * np.sin(t * 17))
            + 60 * band(r.randn(n), hi=9, n=1) * 20
        ) * hoch
        y = _reibung(np.clip(z, 15, None) / R, r.rand(n), f, d, a) * np.sin(np.pi * t) ** 0.6
        y = band(y, lo=150) / (np.abs(y).max() + 1e-9) * 0.3
        # Riegel, beim Schließen dazu der Anschlag im Rahmen
        for wann, laut, tief in ((0.0, 0.5, 0), *(((dauer - 0.03, 1.0, 1),) if name == "close" else ())):
            m = int(0.4 * R)
            s = np.arange(m) / R
            k = np.zeros(m)
            for q, g, e in (
                (88, 1.1 * tief, 0.07),
                (171, 0.9 * tief, 0.05),
                (330, 0.7, 0.03),
                (900, 0.4, 0.012),
                (2700, 0.3, 0.006),
                (4300, 0.2, 0.02),
            ):
                k += g * np.sin(2 * np.pi * q * s) * np.exp(-s / e)
            y = np.pad(y, (0, max(0, int(wann * R) + m - len(y))))
            y[int(wann * R) : int(wann * R) + m] += laut * k
        schreiben("klang_door_" + name, y, spitze=-4)


def becher():
    """Schänke: Zinnbecher und Klopfen auf den Tisch"""
    for i in range(5):
        r = np.random.RandomState(80 + i)
        n = int(0.6 * R)
        t = np.arange(n) / R
        g = r.uniform(900, 1500)
        y = np.zeros(n)
        for k in range(1 + i % 2):
            s = np.maximum(t - 0.11 * k, 0)
            for q, l, e in ((1, 1, 0.09), (2.41, 0.6, 0.06), (3.9, 0.5, 0.04), (5.3, 0.3, 0.03)):
                y += (t >= 0.11 * k) * l * np.sin(2 * np.pi * g * q * s) * np.exp(-s / e) * 0.4
            y += (t >= 0.11 * k) * np.sin(2 * np.pi * 145 * s) * np.exp(-s / 0.04)
        schreiben("klang_mug_%d" % (i + 1), y, spitze=-6)


if __name__ == "__main__":
    for f in (schritte, dielen, voegel, grillen, tropfen, tuer, becher):
        f()
