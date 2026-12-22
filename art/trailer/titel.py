"""Schrift: Texte mit Beginn, Ende und Lage"""

import os

import numpy as np

from orte import ROOT
from .ablauf import T

W, H = 2560, 1440


def schrift(name, zeilen, x, y, mitte=False, dunkel=False):
    """zeilen: (Text, Größe, Schrift, Sperrung, Farbe, Abstand)"""
    from PIL import Image, ImageDraw, ImageFont, ImageFilter

    S = {"titel": "grenze.woff2", "text": "source-sans-3.woff2"}
    o = Image.new("RGBA", (W, H))
    sch = Image.new("L", (W, H))
    d, ds = ImageDraw.Draw(o), ImageDraw.Draw(sch)
    for text, g, s, sp, farbe, ab in zeilen:
        f = ImageFont.truetype(os.path.join(ROOT, "site", "fonts", S[s]), g)
        try:
            f.set_variation_by_axes([600 if s == "titel" else 560])
        except Exception:
            pass
        b = sum(f.getlength(c) + sp for c in text) - sp
        q = x - b / 2 if mitte else x
        y += ab
        for c in text:
            d.text((q, y), c, font=f, fill=farbe, anchor="ls")
            ds.text((q, y), c, font=f, fill=255, anchor="ls")
            q += f.getlength(c) + sp
    # Zwei Schatten: einer eng um die Buchstaben, einer weit für ruhigen Grund
    eng, weit = (np.asarray(sch.filter(ImageFilter.GaussianBlur(r)), np.float32) / 255 for r in (7, 70))
    s = 1 - (1 - np.clip(eng * 1.5, 0, 1) * 0.62) * (1 - np.clip(weit * 3.2, 0, 1) * 0.58)
    u = Image.new("RGBA", (W, H), (4, 7, 12, 0))
    u.putalpha(Image.fromarray((s * 255).astype(np.uint8)))
    u.alpha_composite(o)
    u.save(os.path.join(T, name + ".png"))


HELL, GRAU = (244, 246, 250, 255), (222, 228, 237, 255)
TEXTE = [  # Name, Beginn, Ende, Zeilen, x, y, mittig
    (
        "t_titel",
        3.0,
        7.6,
        [("SKALD", 250, "titel", 46, HELL, 0), ("A game engine for story games", 62, "text", 3, GRAU, 112)],
        W // 2,
        700,
        True,
    ),
    (
        "t_text",
        11.6,
        16.2,
        [
            ("Rust, Vulkan, Luau.", 60, "text", 1, HELL, 0),
            ("No editor. Everything is a text file.", 60, "text", 1, GRAU, 78),
        ],
        150,
        1220,
        False,
    ),
    (
        "t_cluster",
        27.7,
        29.6,
        [("Clusters", 76, "titel", 2, HELL, 0), ("The GPU picks the detail of each one.", 50, "text", 1, GRAU, 66)],
        150,
        1250,
        False,
    ),
    (
        "t_norm",
        30.3,
        32.2,
        [
            ("Surfaces", 76, "titel", 2, HELL, 0),
            ("Snow, moss and wear are computed, not painted.", 50, "text", 1, GRAU, 66),
        ],
        150,
        1250,
        False,
    ),
    (
        "t_licht",
        32.9,
        34.8,
        [("Light", 76, "titel", 2, HELL, 0), ("Ray traced. Nothing is baked.", 50, "text", 1, GRAU, 66)],
        150,
        1250,
        False,
    ),
    (
        "t_code",
        53.4,
        57.6,
        [
            ("Every model, texture and sound", 60, "text", 1, HELL, 0),
            ("was made with scripts.", 60, "text", 1, GRAU, 78),
        ],
        150,
        1220,
        False,
    ),
    (
        "t_ende",
        96.4,
        104.0,
        [
            ("SKALD", 210, "titel", 40, HELL, 0),
            ("0.0.1  ·  github.com/vibec-studios/skald", 58, "text", 2, HELL, 118),
            ("Rendered in engine, frame by frame, above real-time settings.", 38, "text", 1, GRAU, 86),
        ],
        W // 2,
        520,
        True,
    ),
]
