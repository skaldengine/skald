"""Belag der Passstraße: quer eine Fahrbahn von 6,5 m, längs 12 m, dann von vorn. Schreibt gelaende_road_{base,norm,orm,
height}.png nach games/labor/textures.   python art/labor/gelaende/strasse.py"""
import os
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, distance_transform_edt

N, BREIT, LANG = 2048, 6.5, 12.0
ZIEL = os.path.join(os.path.dirname(__file__), '../../../games/labor/textures')
w = np.random.default_rng(41)
PX = N / BREIT, N / LANG  # Punkte je Meter quer und längs


def rauschen(meter, oktaven=1, saat=0):
    """Weiches Rauschen mit Flecken dieser Größe, längs nahtlos, etwa −1 bis 1"""
    r, out, stark = np.random.default_rng(saat), np.zeros((N, N)), 1.0
    for k in range(oktaven):
        m = meter / 2**k
        a = gaussian_filter(r.standard_normal((N, N)), (m * PX[1] / 3, m * PX[0] / 3), mode=('wrap', 'nearest'))
        out += a / (a.std() + 1e-9) * stark
        stark *= 0.5
    return out / out.std() / 2.2


def weich(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


v, u = np.mgrid[0:N, 0:N] / N
x = (u - 0.5) * BREIT                      # Meter rechts der Mitte
y = v * LANG
rand = BREIT / 2 - np.abs(x)               # Meter bis zur Kante

# Splitt im Asphalt: helle und dunkle Körner von 4 bis 12 mm
korn = gaussian_filter(w.standard_normal((N, N)), (0.8, 1.3), mode='wrap')
korn /= korn.std()
grob = gaussian_filter(w.standard_normal((N, N)), (1.3, 2.4), mode='wrap')
grob /= grob.std()
hoehe = 0.0016 * np.tanh(korn) + 0.0022 * np.tanh(grob)

# Spuren der Räder: glatter, dunkler, zwei Zentimeter tiefer
spur = sum(np.exp(-((x - m) / 0.34) ** 2) for m in (-2.35, -0.85, 0.85, 2.35))
spur *= 0.75 + 0.25 * rauschen(3, 2, 5)
hoehe = hoehe * (1 - 0.55 * np.clip(spur, 0, 1)) - 0.012 * spur

# Ein Flicken mit Naht, klein: Er kommt alle zwölf Meter wieder
flick = np.zeros((N, N))
for mx, my, bx, by in ((-1.5, 9.0, 0.35, 0.55),):
    dx, dy = np.abs(x - mx) - bx, np.abs((y - my + LANG / 2) % LANG - LANG / 2) - by
    flick = np.maximum(flick, 1 - weich(-0.02, 0.02, np.maximum(dx, dy) + 0.03 * rauschen(0.3, 2, 9)))
naht = np.exp(-((flick - 0.5) / 0.3) ** 2)
hoehe += 0.006 * flick - 0.006 * naht

# Risse: Nullstellen von Rauschen, längs gestreckt und quer, dazu ein Netz am Rand
def risse(meter, breite, saat):
    r = rauschen(meter, 4, saat)
    g = np.hypot(np.gradient(r, axis=1) * PX[0], np.gradient(r, axis=0) * PX[1]) + 1e-6
    return 1 - weich(breite * 0.4, breite, np.abs(r) / g)
wo = weich(-0.3, 0.6, rauschen(2.2, 2, 13))
lang = np.maximum(risse(1.9, 0.014, 21), risse(3.4, 0.018, 24)) * wo
netz = risse(0.42, 0.008, 22) * weich(0.9, 0.25, rand) * weich(-0.4, 0.5, rauschen(1.5, 2, 23))
riss = np.maximum(lang, netz)
hoehe -= 0.014 * riss

# Ausgebrochene Kante: Schotter, Erde, Moos
kante = rand + 0.16 * rauschen(0.8, 4, 31) + 0.05 * rauschen(0.12, 2, 32)
belag = weich(0.05, 0.16, kante)
stein = gaussian_filter(w.standard_normal((N, N)), (2.0, 3.6), mode='wrap')
stein = np.tanh(stein / stein.std())
hoehe = hoehe * belag + (1 - belag) * (0.010 * stein - 0.045 - 0.02 * weich(0.2, -0.4, kante))
sand = np.clip(weich(0.75, 0.1, rand) * (0.6 + 0.6 * rauschen(0.7, 3, 41)), 0, 1) * belag

# Farben in linearem Licht
grau = 0.074 + 0.016 * rauschen(2.5, 3, 51) + 0.030 * np.tanh(korn) * (korn > 0.7) - 0.012 * (grob < -0.8)
grau = grau * (1 - 0.22 * np.clip(spur, 0, 1)) * (1 - 0.18 * flick) * (1 - 0.6 * riss) * (1 - 0.5 * naht)
base = grau[..., None] * np.array([1.03, 1.0, 0.95])
kies = (0.17 + 0.07 * stein + 0.03 * rauschen(0.6, 3, 52))[..., None] * np.array([1.08, 1.0, 0.84])
moos = np.array([0.055, 0.075, 0.022]) * (1 + 0.4 * rauschen(0.05, 2, 53))[..., None]
gruen = (weich(0.1, 0.7, rauschen(0.9, 3, 54)) * weich(0.5, 0.05, kante))[..., None]
kies = kies * (1 - gruen) + moos * gruen
base = base * (1 - 0.7 * sand[..., None]) + 0.7 * sand[..., None] * kies * 0.8
base = base * belag[..., None] + kies * (1 - belag[..., None])

# Linien: am Rand durchgezogen, in der Mitte 3 m Strich, 3 m Lücke. Abgefahren
ab = weich(-0.75, 0.55, rauschen(0.16, 3, 61) + 0.5 * rauschen(1.3, 2, 62) + 0.6 * np.tanh(grob) * 0.5)
strich = (np.abs(x) < 0.06) & (y % 6.0 > 1.5) & (y % 6.0 < 4.5)
seite = np.abs(np.abs(x) - (BREIT / 2 - 0.42)) < 0.055
farbe = gaussian_filter((strich | seite).astype(float), (0.7, 1.2), mode='wrap') * ab * belag * (1 - riss) * (1 - flick)
base = base * (1 - farbe[..., None]) + farbe[..., None] * np.array([0.52, 0.51, 0.46])
hoehe += 0.0015 * farbe

rauh = 0.86 - 0.16 * np.clip(spur, 0, 1) - 0.10 * flick - 0.12 * farbe + 0.04 * rauschen(0.7, 2, 71)
rauh = rauh * belag + 0.95 * (1 - belag)
weit = gaussian_filter(hoehe, (4, 8), mode='wrap')
ao = np.clip(1 - np.clip(weit - hoehe, 0, 1) * 70, 0.25, 1)

nx = -np.gradient(hoehe, axis=1) * PX[0]
ny = -(np.roll(hoehe, -1, 0) - np.roll(hoehe, 1, 0)) / 2 * PX[1]
n = np.stack([nx, ny, np.ones_like(nx)], -1)
n /= np.linalg.norm(n, axis=-1, keepdims=True)


def srgb(a):
    a = np.clip(a, 0, 1)
    return np.where(a < 0.0031308, a * 12.92, 1.055 * a ** (1 / 2.4) - 0.055)


def schreibe(name, a):
    f = os.path.join(ZIEL, f'gelaende_road_{name}.png')
    Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)).save(f + '.neu', 'PNG')
    os.replace(f + '.neu', f)


os.makedirs(ZIEL, exist_ok=True)
schreibe('base', srgb(base))
schreibe('norm', n * 0.5 + 0.5)
schreibe('orm', np.stack([ao, rauh, np.zeros_like(ao)], -1))
lo, hi = np.percentile(hoehe, (0.5, 99.5))
schreibe('height', (hoehe - lo) / (hi - lo))
print('Höhe von', round(lo * 1000), 'bis', round(hi * 1000), 'mm')
