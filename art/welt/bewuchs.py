"""Streufelder: Wald, Felsen, Sträucher, Gras und Trümmer. Die Engine verteilt sie beim Laden"""

from plan import GASSE, HAEUSER, STEG, WEG, fluss_x

from .lage import ax, az, bx, bz, px, pz, tx, tz, x0, z0
from .schreiber import block, titel

BACH = [[float(fluss_x(z)), z] for z in range(-198, 200, 12)]
pl = lambda P: [[float(a), float(b)] for a, b in P]
FREI = [
    [-4, 8, 22],
    [-25, 9, 21],
    [-38, 6, 14],
    [2, -14, 15],
    [2, 28, 15],
    [2, -34, 14],
    [-9, 38, 9],
    [x0, z0, 21],
    [ax, az, 27],
    [tx, tz, 9],
    [bx, bz, 15],
]
P = [pl(WEG), pl(GASSE), pl(STEG)]


def kiefern():
    """Kiefernwald im Tal und auf den Bergen"""
    titel("Wald, Felsen, Bewuchs")
    block(
        "scatter",
        models=["kiefer0", "kiefer1", "kiefer2", "kiefer3"],
        count=1500,
        seed=11,
        radius=[0, 192],
        scale=[0.8, 1.6],
        sink=0.1,
        tilt=4,
        align=0,
        clump=0.35,
        wind=True,
        spacing=3.0,
        snow=0.66,
        max_slope=46,
        avoid=FREI,
        paths=P + [BACH],
        path_width=9.5,
        collide=0.3,
    )
    for cx, cz, c in ((-120, -160, 230), (120, -160, 200), (-20, -195, 60)):
        block(
            "scatter",
            models=["kiefer0", "kiefer1", "kiefer2", "kiefer3"],
            count=c,
            seed=241 + int(cx),
            center=[cx, cz],
            radius=[0, 78],
            scale=[0.8, 1.6],
            sink=0.1,
            tilt=4,
            align=0,
            clump=0.35,
            wind=True,
            spacing=3.0,
            snow=0.66,
            max_slope=46,
            avoid=FREI,
            paths=P + [BACH],
            path_width=9.5,
        )


def steine_kraut():
    """Steine am Fluss und in den Hängen, kahle Sträucher, Gras, Kiesel am Platz"""
    block(
        "scatter",
        models=["rock0", "rock1", "rock2", "rock3"],
        count=170,
        seed=4,
        radius=[0, 190],
        scale=[0.4, 2.2],
        max_slope=34,
        sink=0.3,
        tilt=25,
        height=[-1.35, -0.1],
        spacing=1.8,
        avoid=[[bx, bz, 7]],
        paths=P,
        path_width=2.6,
        snow=0.85,
    )
    block(
        "scatter",
        models=["rock0", "rock1", "rock2", "rock3"],
        count=260,
        seed=9,
        radius=[20, 195],
        scale=[0.6, 4.5],
        max_slope=34,
        sink=0.34,
        tilt=25,
        height=[0.5, 80],
        clump=0.4,
        spacing=2.4,
        avoid=FREI,
        paths=P,
        path_width=4.5,
        snow=0.85,
    )
    block(
        "scatter",
        models=["shrub0", "shrub1", "shrub2"],
        count=420,
        seed=7,
        radius=[0, 120],
        scale=[1.2, 2.8],
        clump=0.45,
        wind=True,
        height=[-0.6, 40],
        avoid=[[px, pz, 9], [x0, z0, 17], [bx, bz, 11]] + [[h[1], h[2], 6.4] for h in HAEUSER],
        paths=P,
        path_width=2.6,
    )
    block(
        "scatter",
        models=["grass0", "grass1", "grass2"],
        count=2600,
        seed=6,
        center=[2, 10],
        radius=[0, 95],
        scale=[0.9, 1.9],
        clump=0.6,
        wind=True,
        rt=False,
        height=[-1.0, 14],
        avoid=[[bx, bz, 13], [px, pz, 6]] + [[h[1], h[2], 4.0] for h in HAEUSER],
        paths=P,
        path_width=1.7,
    )
    block(
        "scatter",
        models=["peb0", "peb1", "peb2", "peb3"],
        count=500,
        seed=5,
        center=[px, pz],
        radius=[1.2, 34],
        scale=[0.02, 0.11],
        sink=0.2,
        tilt=180,
        rt=False,
        avoid=[[bx, bz, 13]] + [[h[1], h[2], 4.5] for h in HAEUSER],
    )


def laubholz():
    """Birken, tote Bäume, Beerensträucher, Farn, hohes Gras und Nadeln am Boden"""
    block(
        "scatter",
        models=["birke0", "birke1", "birke2"],
        count=230,
        seed=31,
        radius=[8, 150],
        scale=[0.75, 1.35],
        sink=0.1,
        tilt=5,
        align=0,
        clump=0.62,
        wind=True,
        spacing=2.2,
        snow=0.7,
        max_slope=38,
        height=[-0.6, 45],
        avoid=FREI[1:],
        paths=P + [BACH],
        path_width=6.0,
        collide=0.18,
    )
    block(
        "scatter",
        models=["totbaum0", "totbaum1"],
        count=70,
        seed=32,
        radius=[20, 170],
        scale=[0.7, 1.5],
        sink=0.1,
        tilt=9,
        align=0,
        spacing=9,
        snow=0.9,
        max_slope=44,
        avoid=FREI,
        paths=P + [BACH],
        path_width=6.5,
        collide=0.25,
    )
    block(
        "scatter",
        models=["strauch0", "strauch1", "strauch2"],
        count=520,
        seed=33,
        radius=[6, 125],
        scale=[0.7, 1.5],
        clump=0.5,
        wind=True,
        height=[-0.7, 40],
        spacing=1.2,
        snow=0.7,
        avoid=[[px, pz, 10], [x0, z0, 17], [bx, bz, 11]] + [[h[1], h[2], 6.0] for h in HAEUSER],
        paths=P,
        path_width=3.0,
    )
    block(
        "scatter",
        models=["farn0", "farn1"],
        count=700,
        seed=34,
        radius=[5, 90],
        scale=[0.7, 1.5],
        clump=0.6,
        wind=True,
        height=[-0.7, 30],
        snow=0.6,
        rt=False,
        avoid=[[bx, bz, 13], [px, pz, 9], [x0, z0, 16]] + [[h[1], h[2], 4.6] for h in HAEUSER],
        paths=P,
        path_width=2.6,
    )
    block(
        "scatter",
        models=["halme0", "halme1"],
        count=2600,
        seed=35,
        center=[2, 20],
        radius=[0, 110],
        scale=[0.7, 1.6],
        clump=0.62,
        wind=True,
        rt=False,
        height=[-1.1, 16],
        snow=0.5,
        avoid=[[bx, bz, 13], [px, pz, 7]] + [[h[1], h[2], 3.9] for h in HAEUSER],
        paths=P,
        path_width=1.9,
    )
    block(
        "scatter",
        models=["nadeln0", "nadeln1"],
        count=900,
        seed=36,
        radius=[6, 85],
        scale=[0.9, 2.2],
        clump=0.5,
        rt=False,
        height=[-1.0, 20],
        snow=0,
        avoid=[[bx, bz, 13], [x0, z0, 14]],
    )


def tempelrand():
    """Trümmer und Eisspitzen um den Tempel"""
    block(
        "scatter",
        models=["truemmer0", "truemmer1", "truemmer2", "truemmer3"],
        count=44,
        seed=13,
        center=[x0, z0],
        radius=[12.5, 21],
        scale=[0.25, 0.95],
        sink=0.3,
        tilt=60,
        paths=P,
        path_width=2.4,
        snow=0.8,
    )
    block(
        "scatter",
        models=["eis0", "eis1"],
        count=46,
        seed=24,
        center=[x0, z0 - 7.1],
        radius=[1.8, 5.2],
        scale=[0.05, 0.20],
        tilt=22,
        clump=0.35,
        snow=0.3,
        rt=False,
    )
