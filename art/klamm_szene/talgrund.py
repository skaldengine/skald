"""Bäume, Farne, Wiesen und Kräuter am Talboden"""

from .bausteine import FERN, M1, M2


def talboden(streu, FL, PF):
    """Bäume, Steine und Farne am Talboden"""
    streu(
        ["jacaranda_tree"],
        74,
        center=[0, -22],
        radius=[24, 78],
        height=[21, 90],
        avoid=[[14, -30, 15], [22, -23, 14]],
        scale=[0.55, 1.0],
        sink=0.15,
        align=0,
        tilt=4,
        spacing=9.5,
        max_slope=48,
        wind="true",
    )
    streu(
        ["island_tree_01", "island_tree_02"],
        60,
        center=[0, 0],
        radius=[14, 80],
        height=[9, 60],
        avoid=[[14, -30, 15], [22, -23, 14]],
        scale=[1.4, 2.4],
        sink=0.12,
        align=0.15,
        tilt=8,
        spacing=3.4,
        max_slope=58,
        wind="true",
    )
    streu(
        M1 + M2,
        90,
        along=FL,
        radius=[2.5, 14],
        scale=[0.22, 0.8],
        sink=0.22,
        tilt=14,
        spacing=2.2,
        path=PF,
        path_width=2.0,
        height=[-4, 3],
        max_slope=50,
        collide=0.7,
    )
    streu(
        ["rock_07", "rock_09", "rock_moss_set_02_rock08", "rock_moss_set_02_rock12"],
        900,
        along=FL,
        radius=[1.0, 6.5],
        scale=[0.12, 0.30],
        sink=0.04,
        tilt=25,
        path=PF,
        path_width=1.3,
        max_slope=45,
        rt="false",
        far=34,
    )
    streu(
        FERN,
        1500,
        along=FL,
        radius=[4.6, 17],
        scale=[0.8, 2.1],
        sink=0.02,
        tilt=10,
        spacing=0.42,
        clump=0.5,
        path=PF,
        path_width=1.55,
        height=[-3, 12],
        max_slope=62,
        wind="true",
        align=0.5,
    )


def wiesen(streu, FL, PF, talgras):
    """Wiesen und Kräuter"""
    W3, H2, K2 = ["wiese0", "wiese1", "wiese2"], ["hoch0", "hoch1"], ["kraut0", "kraut1"]
    gras = dict(wind="true", rt="false", align=1, tilt=3, far=46)
    streu(
        W3 + W3 + K2,
        2600,
        along=FL,
        radius=[3.6, 16],
        scale=[0.8, 1.35],
        sink=0.02,
        spacing=0.62,
        clump=0.30,
        path=PF,
        path_width=1.75,
        height=[-3, 6],
        max_slope=48,
        **gras,
    )
    streu(
        K2 + ["wiese0"],
        240,
        along=PF,
        radius=[1.0, 2.1],
        scale=[0.5, 0.9],
        sink=0.02,
        spacing=0.5,
        clump=0.3,
        height=[-3, 5],
        max_slope=40,
        **gras,
    )
    streu(
        H2,
        520,
        along=FL,
        radius=[3.7, 15],
        scale=[0.8, 1.4],
        sink=0.02,
        spacing=0.6,
        clump=0.62,
        path=PF,
        path_width=1.9,
        height=[-3, 9],
        max_slope=55,
        **gras,
    )
    streu(
        W3 + H2,
        1500,
        center=[0, -10],
        radius=[14, 62],
        height=[6, 60],
        scale=[1.0, 1.9],
        sink=0.03,
        spacing=0.9,
        max_slope=56,
        clump=0.3,
        **gras,
    )
    streu(
        FERN,
        1500,
        center=[0, 5],
        radius=[9, 60],
        height=[2, 45],
        scale=[1.0, 2.6],
        sink=0.04,
        spacing=0.7,
        clump=0.4,
        max_slope=66,
        tilt=12,
        align=0.7,
        wind="true",
    )
    streu(
        [
            "periwinkle_plant_01",
            "periwinkle_plant_02",
            "nettle_plant_tall_a",
            "nettle_plant_tall_b",
            "periwinkle_plant_03",
        ],
        420,
        along=FL,
        radius=[4.6, 14],
        scale=[1.0, 1.9],
        spacing=0.3,
        clump=0.75,
        path=PF,
        path_width=1.6,
        height=[-3, 6],
        max_slope=50,
        **talgras,
    )
    streu(
        ["weed_plant_02_a", "weed_plant_02_b", "celandine_01_c", "dandelion_01_a", "shrub_sorrel_01_d"],
        700,
        along=PF,
        radius=[1.0, 5],
        scale=[0.9, 1.8],
        clump=0.5,
        height=[-3, 6],
        max_slope=45,
        **talgras,
    )
    streu(
        [
            "dry_branches_medium_01_a",
            "dry_branches_medium_01_b",
            "dry_branches_medium_01_c",
            "bark_debris_01_a",
            "bark_debris_01_b",
        ],
        320,
        along=FL,
        radius=[4, 14],
        scale=[0.8, 1.9],
        tilt=12,
        height=[-3, 6],
        max_slope=45,
        align=1,
        path=PF,
        path_width=0.6,
        rt="false",
    )
    return W3, H2
