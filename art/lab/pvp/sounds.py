import numpy as np

from sound_parts import R, T, down, band, extra, click, bang, slab, noise, slide, textile, time
from tone import emit


def shots():
    for i in range(1, 5):
        r = np.random.RandomState(100 + i)
        x = bang(r, 0.55, 0.0011, (190, 74, 0.050, 0.75), (260, 3800, 0.030, 0.85), (0.11, 0.22, 3400), 1.0, 2.8)
        extra(x, 0.024, click(r, 1500, 0.08, 0.010), -21)
        emit("pvp_smg_%d" % i, x, peak=-2.5)
    for i in range(1, 4):
        r = np.random.RandomState(120 + i)
        x = bang(r, 0.7, 0.0013, (170, 62, 0.065, 0.85), (220, 3200, 0.040, 0.9), (0.15, 0.26, 3000), 1.0, 2.9)
        extra(x, 0.036, click(r, 1750, 0.09, 0.013), -19)
        emit("pvp_pistol_%d" % i, x, peak=-2)
        r = np.random.RandomState(140 + i)
        x = bang(r, 1.3, 0.0026, (120, 40, 0.120, 1.35), (110, 2300, 0.085, 1.1), (0.30, 0.42, 2200), 0.8, 3.2)
        emit("pvp_flinte_%d" % i, x, peak=-0.8)
        r = np.random.RandomState(160 + i)
        x = bang(r, 1.7, 0.0018, (150, 46, 0.100, 1.15), (160, 4200, 0.060, 1.1), (0.46, 0.42, 2600), 1.35, 3.4)
        emit("pvp_rifle_%d" % i, x, peak=-0.8)
        r = np.random.RandomState(180 + i)
        x = band(
            bang(r, 1.2, 0.0030, (110, 52, 0.09, 1.1), (120, 900, 0.09, 1.0), (0.34, 0.6, 900), 0.3, 2.0), None, 1500
        )
        emit("pvp_fern_%d" % i, x, peak=-5)


def castle():
    def new(name, seconds, sowing, *parts, peak=-9):
        r = np.random.RandomState(sowing)
        x = np.zeros(int(seconds * R))
        for t, f, db in parts:
            extra(x, t, f(r), db)
        emit(name, x, peak=peak)

    dull = lambda r: band(click(r, 640, 0.16, 0.020, 0.5), None, 3200)
    new(
        "pvp_magazine_out",
        0.36,
        1,
        (0, lambda r: click(r, 2300, 0.07, 0.006), -4),
        (0.03, lambda r: slide(r, 0.14), -9),
        (0.17, lambda r: click(r, 1100, 0.12, 0.012, 0.4), -12),
    )
    new(
        "pvp_magazine_rein",
        0.42,
        2,
        (0, lambda r: slide(r, 0.12), -10),
        (0.11, dull, 0),
        (0.118, lambda r: click(r, 1500, 0.12, 0.014), -3),
        (0.15, lambda r: click(r, 2600, 0.06, 0.006), -13),
    )
    new(
        "pvp_rechamber",
        0.46,
        3,
        (0, lambda r: slide(r, 0.09, 1100, 6500), -8),
        (0.085, lambda r: click(r, 1250, 0.10, 0.011), -4),
        (0.21, lambda r: slide(r, 0.05, 1500, 8000), -9),
        (0.255, lambda r: click(r, 980, 0.16, 0.018), 0),
        (0.257, dull, -5),
    )
    new(
        "pvp_sled",
        0.34,
        4,
        (0, lambda r: slide(r, 0.06, 1600, 8000), -10),
        (0.10, lambda r: click(r, 1700, 0.12, 0.014), 0),
        (0.103, dull, -9),
    )
    for i in (1, 2, 3):
        new(
            "pvp_pump_%d" % i,
            0.50,
            10 + i,
            (0, lambda r: slide(r, 0.11, 700, 5200), -8),
            (0.10, lambda r: click(r, 760, 0.14, 0.018), -2),
            (0.102, dull, -3),
            (0.21, lambda r: slide(r, 0.09, 800, 5600), -9),
            (0.295, lambda r: click(r, 900, 0.16, 0.020), 0),
            (0.297, dull, -2),
        )
        new(
            "pvp_cartridge_rein_%d" % i,
            0.30,
            20 + i,
            (0, lambda r: slide(r, 0.10, 900, 4200), -11),
            (0.095, lambda r: click(r, 1350, 0.10, 0.012), 0),
            (0.10, dull, -7),
        )
        new(
            "pvp_sleeve_%d" % i,
            0.55,
            30 + i,
            *[
                (t + 0.012 * i * k, lambda r, k=k: slab(r, 3300 + 420 * i, 0.16, 7, 0.6, 0.035) * 0.4, -k * 5)
                for k, t in enumerate((0, 0.13, 0.22, 0.27))
            ],
            peak=-20,
        )
        new(
            "pvp_leather_%d" % i,
            0.42,
            40 + i,
            (0, lambda r: textile(r, 0.38, 2600), -3),
            (0.12, lambda r: click(r, 1400, 0.09, 0.012, 0.4), -13),
            (0.2, lambda r: click(r, 2100, 0.07, 0.008, 0.4), -17),
            peak=-15,
        )
        new(
            "pvp_cloth_%d" % i,
            0.75,
            50 + i,
            (0, lambda r: textile(r, 0.32, 5200), 0),
            (0.33, lambda r: textile(r, 0.38, 4200), -3),
            peak=-14,
        )
    new(
        "pvp_bolt_onto",
        0.42,
        5,
        (0, lambda r: click(r, 1300, 0.10, 0.013), -3),
        (0.07, lambda r: slide(r, 0.15, 900, 6000), -7),
        (0.215, lambda r: click(r, 860, 0.14, 0.020), -1),
    )
    new(
        "pvp_bolt_shut",
        0.44,
        6,
        (0, lambda r: slide(r, 0.15, 900, 6000), -8),
        (0.15, lambda r: click(r, 1020, 0.13, 0.016), -2),
        (0.24, lambda r: click(r, 1500, 0.12, 0.014), 0),
        (0.242, dull, -6),
    )
    new(
        "pvp_stripperclip",
        0.55,
        7,
        (0, lambda r: click(r, 1900, 0.08, 0.008), -8),
        *[(0.09 + 0.055 * k, lambda r: click(r, 2100, 0.07, 0.007), -7) for k in range(5)],
        (0.05, lambda r: slide(r, 0.34, 1200, 6500, 40), -10),
        (0.42, dull, -3),
    )
    new("pvp_empty", 0.14, 8, (0, lambda r: click(r, 2700, 0.09, 0.006), 0), peak=-12)


def impacts():
    for i in range(1, 6):
        r = np.random.RandomState(300 + i)
        x = np.zeros(int(0.6 * R))
        extra(x, 0, band(noise(r, 0.12), 500, 9000) * down(int(0.12 * R), 0.007, 0.0001), -4)
        extra(x, 0, band(noise(r, 0.2), 120, 700) * down(int(0.2 * R), 0.022), -3)
        for _ in range(26):
            extra(
                x,
                0.02 + r.exponential(0.11),
                band(noise(r, 0.02), 1800, 9000) * down(int(0.02 * R), 0.0018),
                r.uniform(-34, -18),
            )
        emit("pvp_hits_stone_%d" % i, x, peak=-6)
        x = np.zeros(int(0.9 * R))
        m = slab(r, r.uniform(310, 560), 0.85, 22, 0.86, 0.17, 0.12)
        extra(x, 0, m / np.abs(m).max(), -5)
        extra(x, 0, click(r, 2600, 0.1, 0.010), -1)
        emit("pvp_hits_metal_%d" % i, x, peak=-6)
        x = np.zeros(int(0.4 * R))
        h = slab(r, r.uniform(170, 260), 0.3, 9, 0.72, 0.028, 0.15)
        extra(x, 0, h / np.abs(h).max(), -2)
        extra(x, 0, band(noise(r, 0.1), 700, 6000) * down(int(0.1 * R), 0.006, 0.0001), -6)
        for _ in range(7):
            extra(x, 0.008 + r.exponential(0.03), click(r, 1500, 0.03, 0.003), r.uniform(-28, -14))
        emit("pvp_hits_wood_%d" % i, x, peak=-7)
        x = np.zeros(int(0.25 * R))
        extra(x, 0, band(noise(r, 0.2), 90, 520) * down(int(0.2 * R), 0.024, 0.0008), 0)
        extra(x, 0.002, band(noise(r, 0.1), 700, 3200) * down(int(0.1 * R), 0.012, 0.0006), -7)
        emit("pvp_hits_body_%d" % i, x, peak=-6)
        if i <= 4:
            t = time(0.75)
            f = (
                r.uniform(2600, 4200)
                * np.exp(-t * r.uniform(1.1, 2.0))
                * (1 + 0.02 * np.sin(T * r.uniform(28, 55) * t))
            )
            x = np.sin(T * np.cumsum(f) / R) * np.exp(-t / 0.17) * (1 - np.exp(-t / 0.01))
            x += band(noise(r, 0.75), 1500, 6000) * np.exp(-t / 0.06) * 0.15
            emit("pvp_ricochet_%d" % i, x, peak=-15)


def rest():
    for i in range(1, 4):
        r = np.random.RandomState(400 + i)
        t = time(2.6)
        x = bang(r, 2.6, 0.0060, (95, 27, 0.30, 2.0), (60, 1500, 0.20, 1.5), (0.75, 0.8, 1300), 0.7, 3.6)
        for _ in range(60):
            extra(
                x,
                0.15 + r.exponential(0.5),
                band(noise(r, 0.03), 900, 6500) * down(int(0.03 * R), 0.003),
                r.uniform(-40, -22),
            )
        emit("pvp_blast_%d" % i, x * np.clip((2.6 - t) / 0.4, 0, 1), peak=-0.3)
        r = np.random.RandomState(420 + i)
        t = time(0.32)
        x = noise(r, 0.32)
        a = np.exp(-(((t - 0.13) / 0.055) ** 2))
        x = band(x, 350, 1500) * a + band(x, 1500, 5200) * a**2.4 * 0.9
        emit("pvp_swing_%d" % i, x, peak=-14)
        x = np.zeros(int(0.32 * R))
        extra(x, 0, band(noise(r, 0.2), 110, 700) * down(int(0.2 * R), 0.030, 0.0008), 0)
        extra(x, 0, band(noise(r, 0.16), 1500, 7000) * down(int(0.16 * R), 0.022, 0.003), -8)
        emit("pvp_cut_%d" % i, x, peak=-6)
        for n, f, tau, after in (("stone", 1250, 0.012, 500), ("metal", 520, 0.10, 300)):
            x = np.zeros(int(0.5 * R))
            p = slab(r, f * r.uniform(0.92, 1.08), 0.45, 12, 0.74, tau)
            extra(x, 0, p / np.abs(p).max(), -3)
            extra(x, 0, band(noise(r, 0.1), after, 4000) * down(int(0.1 * R), 0.008), -6)
            emit("pvp_granate_%s_%d" % (n, i), x, peak=-9)
        r = np.random.RandomState(440 + i)
        x = np.zeros(int(0.7 * R))
        n = band(noise(r, 0.6), 200, 4200) * down(int(0.6 * R), 0.17, 0.02)
        extra(x, 0, n / np.abs(n).max(), 0)
        extra(x, 0, textile(r, 0.3), -8)
        emit("pvp_batch_%d" % i, x, peak=-13)
    for i in range(1, 7):
        r = np.random.RandomState(460 + i)
        x = np.zeros(int(0.42 * R))
        for t, d in ((0, 0), (0.055 + r.uniform(0, 0.02), -5)):
            p = slab(r, r.uniform(150, 215), 0.32, 18, 0.80, 0.060, 0.12)
            extra(x, t, band(p / np.abs(p).max(), None, 3600), d)
            extra(x, t, band(noise(r, 0.06), 300, 3000) * down(int(0.06 * R), 0.007), d - 9)
        emit("pvp_step_metal_%d" % i, x, rms=-23)
    t = time(1.2)
    x = sum(
        np.sin(T * f * t) * np.exp(-t / d) * a for f, d, a in ((392, 0.5, 1), (587.3, 0.42, 0.7), (1174.7, 0.2, 0.25))
    )
    emit("ui_pvp_zone", x * (1 - np.exp(-t / 0.012)) * np.clip((1.2 - t) / 0.3, 0, 1), peak=-14)
    x = sum(
        np.sin(T * f * t) * np.exp(-t / d) * a for f, d, a in ((293.7, 0.5, 1), (233.1, 0.55, 0.8), (466.2, 0.2, 0.2))
    )
    emit("ui_pvp_lost", x * (1 - np.exp(-t / 0.012)) * np.clip((1.2 - t) / 0.3, 0, 1), peak=-14)
    t = time(0.08)
    emit("ui_pvp_hits", (np.sin(T * 2350 * t) + 0.5 * np.sin(T * 3520 * t)) * np.exp(-t / 0.011), peak=-15)
    t = time(0.16)
    x = np.sign(np.sin(T * 1980 * t)) * 0.4 + np.sin(T * 1980 * t) + 0.35 * np.sin(T * 5950 * t)
    x = band(x * np.clip(t / 0.002, 0, 1) * np.clip((0.085 - t) / 0.02, 0, 1), 700, 9000)
    emit("pvp_beep", x, peak=-9)
    t = time(0.3)
    x = np.sin(T * 1560 * t) * np.exp(-t / 0.05) + 0.6 * np.sin(T * 2340 * t) * np.exp(-t / 0.035)
    emit("ui_pvp_corpse", x, peak=-12)


if __name__ == "__main__":
    shots()
    castle()
    impacts()
    rest()
