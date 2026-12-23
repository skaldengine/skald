"""Kopfhörer-Filter der Engine aus den Messungen der SADIE-II-Datenbank (Kunstkopf KU100) rechnen.

python art/hrtf.py D1_48K_24bit_256tap_FIR_SOFA.sofa      schreibt crates/skald-sound/data/head.bin

Quelle: https://sofacoustics.org/data/database/sadie/ (Apache-2.0, University of York). Braucht numpy und h5py.
Gemessen sind 8802 Richtungen. Wir behalten ein Gitter von 10 x 15 Grad, nur das linke Ohr (der Kopf ist
symmetrisch) und trennen Laufzeit und Klangfarbe: minimalphasige Filter lassen sich ohne Auslöschungen mischen.
"""

import struct
import sys
from pathlib import Path

import h5py
import numpy as np

AZ, EL, LOW, TAPS, RATE = 36, 11, -60, 96, 48000


def minimal(h, n=2048):
    """Gleicher Betrag, kleinste Laufzeit"""
    log = np.log(np.maximum(np.abs(np.fft.fft(h, n)), 1e-5))
    c = np.fft.ifft(log).real
    c[1 : n // 2] *= 2
    c[n // 2 + 1 :] = 0
    return np.fft.ifft(np.exp(np.fft.fft(c))).real


def delay(h, m, up=16):
    """Laufzeit in Abtastungen: wie weit das Filter gegen seine minimalphasige Fassung verschoben ist"""
    n = 1024
    x = np.fft.rfft(h, n) * np.conj(np.fft.rfft(m[:256], n))
    x[int(n * 3000 / RATE) :] = 0  # Unten hört das Ohr Laufzeiten
    y = np.fft.irfft(np.concatenate([x, np.zeros(n * up // 2 + 1 - len(x))]), n * up)
    k = int(np.argmax(y[: n * up // 2]))
    return k / up


def main():
    f = h5py.File(sys.argv[1])
    ir, pos = np.array(f["Data.IR"]), np.array(f["SourcePosition"])
    a, e = np.radians(pos[:, 0]), np.radians(pos[:, 1])
    dirs = np.stack([np.cos(e) * np.cos(a), np.cos(e) * np.sin(a), np.sin(e)], 1)
    filters, delays = np.zeros((EL, AZ, TAPS)), np.zeros((EL, AZ))
    fade = np.ones(TAPS)
    fade[-16:] = np.cos(np.linspace(0, np.pi / 2, 16)) ** 2
    for i in range(EL):
        for j in range(AZ):
            el, az = np.radians(LOW + 15 * i), np.radians(10 * j)
            want = np.array([np.cos(el) * np.cos(az), np.cos(el) * np.sin(az), np.sin(el)])
            for ear, mirror in ((0, 1), (1, -1)):
                # Rechtes Ohr gespiegelt: gemittelt verschwinden kleine Fehler der Messung
                k = int(np.argmax(dirs @ (want * [1, mirror, 1])))
                m = minimal(ir[k, ear])
                filters[i, j] += m[:TAPS] * fade * 0.5
                delays[i, j] += delay(ir[k, ear], m) * 0.5
    delays -= delays.min()
    w = np.cos(np.radians(LOW + 15 * np.arange(EL))).clip(0.05)[:, None]
    energy = (filters**2).sum(2)
    filters /= np.sqrt(2 * (energy * w).sum() / (w.sum() * AZ))
    # Unter 100 Hz hört man keine Richtung, dort soll jede gleich laut sein
    peak = np.abs(filters).max()
    out = Path(__file__).resolve().parent.parent / "crates/skald-sound/data/head.bin"
    head = struct.pack("<4s4Hf", b"SKHR", AZ, EL, TAPS, 60, peak)
    out.write_bytes(
        head + delays.astype("<f4").tobytes() + np.round(filters / peak * 32767).astype("<i2").tobytes()
    )
    print(out, out.stat().st_size, "delay max", delays.max(), "peak", peak)
    side, front = np.fft.rfft(filters[4, 9], 512), np.fft.rfft(filters[4, 0], 512)
    far = np.fft.rfft(filters[4, 27], 512)
    for hz in (100, 500, 1000, 3000, 8000):
        k = hz * 512 // RATE
        print(hz, *(round(float(20 * np.log10(abs(x[k]))), 1) for x in (front, side, far)))


main()
