"""Bewuchs auf Felsen, Blöcken und Totholz"""

from .bausteine import FERN


def felsbewuchs(streu, talgras, W3, H2):
    """Auf Felsen, Blöcken, Statue und Totholz"""
    streu(
        FERN,
        1700,
        on='["fels"]',
        scale=[0.8, 2.4],
        sink=0.03,
        tilt=14,
        spacing=0.5,
        clump=0.45,
        max_slope=52,
        align=0.7,
        wind="true",
    )
    streu(
        W3 + H2,
        900,
        on='["fels"]',
        scale=[0.45, 0.9],
        tilt=10,
        clump=0.35,
        spacing=0.5,
        max_slope=46,
        wind="true",
        rt="false",
        align=1,
    )
    streu(
        ["island_tree_01", "island_tree_02"],
        34,
        on='["fels"]',
        avoid=[[10, -34, 11], [20, -26, 13]],
        scale=[0.8, 1.7],
        sink=0.1,
        tilt=14,
        spacing=2.6,
        max_slope=38,
        align=0.35,
        wind="true",
    )
    streu(
        [
            "grass_medium_01_mid_a",
            "grass_medium_01_mid_b",
            "grass_medium_01_small_a",
            "celandine_01_a",
            "weed_plant_02_c",
        ],
        1300,
        on='["block", "holz"]',
        scale=[0.7, 1.5],
        tilt=8,
        clump=0.45,
        max_slope=38,
        **talgras,
    )
    streu(
        ["grass_medium_01_large_a", "grass_medium_01_mid_a", "fern_02_a", "fern_02_d", "grass_medium_02_d"],
        260,
        on='["statue"]',
        scale=[0.9, 2.0],
        tilt=12,
        max_slope=40,
        spacing=0.15,
        wind="true",
        align=0.7,
    )
