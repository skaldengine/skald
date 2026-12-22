"""Skelett, Rumpfprofil und die Mitten von Maske, Schädel und Schulter"""

from figure import Rig
from held_form import spline
from sdf import V


class RigO(Rig):
    """Hager, lange Arme, der Kopf hängt nach vorn: die Ruhelage ist schon leicht gebeugt"""

    def __init__(s):
        super().__init__(sh=(0.178, 1.470, 0.040), arm=(0.325, 0.312), hip=0.088, head=1.612, chest=1.27, neck=1.520)

        def setze(n, z):
            i = s.i[n]
            q = s.b[i]
            s.b[i] = (q[0], q[1], V(q[2][0], q[2][1], z))

        for n, z in (("spine", 0.014), ("chest", 0.048), ("neck", 0.030), ("head", -0.030)):
            setze(n, z)
        s.end |= {
            "spine": s.p("chest"),
            "chest": s.p("neck") - V(0, 0.02, 0),
            "neck": s.p("head"),
            "head": s.p("head") + V(0, 0.2, -0.02),
        }


R = RigO()
o_ = -R.inw  # Außenseite des rechten Arms
# Rumpf: Höhe, halbe Breite, halbe Tiefe, Mitte z. Eingefallener Bauch, Buckel
PROF = [
    (0.80, 0.122, 0.094, 0.0),
    (0.90, 0.134, 0.100, 0.0),
    (0.96, 0.130, 0.096, 0.002),
    (1.05, 0.110, 0.080, 0.008),
    (1.12, 0.103, 0.074, 0.014),
    (1.24, 0.134, 0.100, 0.034),
    (1.34, 0.152, 0.114, 0.046),
    (1.42, 0.148, 0.106, 0.052),
    (1.47, 0.112, 0.086, 0.048),
    (1.52, 0.058, 0.060, 0.030),
    (1.60, 0.046, 0.050, -0.004),
]
PROF = [tuple(q) for q in spline(PROF, 70)]
MG = V(0, 1.690, -0.052)  # Mitte des Gesichts
MS = V(0, 1.800, -0.030)  # Mitte des Drachenschädels
SB = R.A + V(0.002, -0.022, 0)  # Schultermitte
