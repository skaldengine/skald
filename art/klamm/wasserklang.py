"""Bach und Wasserfall als Schleifen"""

import os

import numpy as np

from .verlauf import SPIEL


def klang():
    """Bach und Wasserfall als nahtlose Schleifen: gefiltertes Rauschen, darüber viele kleine Tropfentöne"""
    from scipy.io import wavfile

    r = np.random.default_rng(5)
    sr = 44100
    os.makedirs(SPIEL + "sounds", exist_ok=True)

    def rausch(n, kurve):
        s = np.fft.rfft(r.normal(size=n))
        f = np.fft.rfftfreq(n, 1 / sr)
        return (lambda x: x / np.abs(x).max())(np.fft.irfft(s * kurve(np.maximum(f, 1)), n))

    def huelle(n, k, tief):
        return (
            1
            - tief
            + tief
            * (lambda x: (x - x.min()) / np.ptp(x))(
                np.fft.irfft(np.where(np.arange(n // 2 + 1) < k, 1, 0) * np.exp(2j * np.pi * r.random(n // 2 + 1)), n)
            )
        )

    def tropfen(n, zahl, f0, f1, d0, d1):
        y = np.zeros(n)
        for _ in range(zahl):
            d = int(sr * r.uniform(d0, d1))
            t = np.arange(d) / sr
            f = np.exp(r.uniform(np.log(f0), np.log(f1)))
            y[(r.integers(n) + np.arange(d)) % n] += (
                np.sin(2 * np.pi * (f * t + f * r.uniform(1, 5) * t * t))
                * np.exp(-t * r.uniform(35, 90))
                * np.minimum(t * 900, 1)
                * r.random() ** 2
            )
        return y / np.abs(y).max()

    n = sr * 12
    for name, spur in (
        (
            "bach",
            lambda: (
                rausch(n, lambda f: f**-0.35 * np.exp(-((np.log(f / 900) / 1.1) ** 2))) * 0.32 * huelle(n, 40, 0.5)
                + tropfen(n, 5200, 380, 2600, 0.02, 0.07) * 0.55
            ),
        ),
        (
            "fall",
            lambda: (
                rausch(n, lambda f: f**-0.55 * (f > 45) * np.exp(-((f / 7500) ** 2))) * 0.75 * huelle(n, 60, 0.25)
                + rausch(n, lambda f: np.exp(-((np.log(f / 3200) / 0.8) ** 2))) * 0.22 * huelle(n, 220, 0.6)
            ),
        ),
    ):
        y = np.stack([spur(), spur()], 1)
        y = 0.8 * y / np.abs(y).max()
        wavfile.write(SPIEL + f"sounds/{name}.wav", sr, (y * 32767).astype("<i2"))
