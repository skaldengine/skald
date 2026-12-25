"""Banner, Fahne, Tischtuch und Zelt"""

from formen import *


def wappen(u, v):
    """Schräger Balken und Rand, u quer, v von unten nach oben"""
    x, y = u - 0.5, v - 0.55
    rand = np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v)) < 0.035
    sonne = np.abs(np.hypot(x, y * 1.6) - 0.22) < 0.035
    g = np.arctan2(y * 1.6, x)
    strahl = (np.hypot(x, y * 1.6) > 0.27) & (np.hypot(x, y * 1.6) < 0.36) & (np.cos(g * 12) > 0.45)
    kern = np.hypot(x, y * 1.6) < 0.10
    return (rand | sonne | strahl | kern) * 1.0


def banner():
    """1,1 × 3 m, hängt vom Ursprung herab, unten zwei Zungen"""
    f = lambda u, v: np.stack([(u - 0.5) * 1.1, (v - 1) * 3.0, 0.012 * np.sin(u * 19) * (1 - v)], 1)
    s = lambda u, v: v - 0.16 + np.abs(np.abs(u - 0.5) - 0.25) * 0.64
    return [tuch(f, 110, 300, "physik_banner", s, lambda u, v: wappen(u, (v - 0.35) / 0.62))]


def fahne():
    """2 × 1,2 m, Mast bei x 0, weht nach +x"""
    f = lambda u, v: np.stack([u * 2.0, (v - 0.5) * 1.2, 0.01 * np.sin(u * 14)], 1)
    s = lambda u, v: 0.76 + np.abs(v - 0.5) * 0.48 - u
    return [tuch(f, 200, 120, "physik_fahne", s, lambda u, v: wappen(v, u / 0.8 * 0.95))]


def tischtuch():
    def f(u, v):
        x, z = (u - 0.5) * 2.5, (v - 0.5) * 1.62
        # Liegt schon fast auf dem Tisch, den Rest erledigt das Fallen
        return np.stack([x, 0 * x, z], 1)

    m = (
        lambda u, v: (np.minimum(np.minimum(u, 1 - u) * 1.54, np.minimum(v, 1 - v)) % 0.09 < 0.02)
        * (np.minimum(np.minimum(u, 1 - u) * 1.54, np.minimum(v, 1 - v)) < 0.17)
        * 1.0
    )
    return [tuch(f, 210, 136, "physik_leinen", None, m)]


def zelt():
    """Zeltdach 4 × 3,2 m, First bei y 2,3 längs z, Traufe 1,1"""

    def f(u, v):
        x = (u - 0.5) * 2
        y = 2.3 - np.abs(x) ** 1.0 * 1.25
        return np.stack([x * 1.65, y, (v - 0.5) * 4.0], 1)

    return [tuch(f, 190, 200, "physik_plane", None, lambda u, v: ((v * 8) % 1 < 0.5) * 1.0)]
