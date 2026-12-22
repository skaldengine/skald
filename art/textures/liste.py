"""Welche Oberflächen es gibt"""

from .boden import ash, snow_fresh, snow_packed, soil
from .gestein import granit, ice, rock, ruin
from .gewebe import cloth_banner, cloth_boss, cloth_cloak, cloth_tunic, fur, leather
from .holz import bark, drygrass, needle, twig, wood, wood_end
from .koerper import bone, eye, skin
from .metall import chain, enamel, gold, iron, rost, steel

ALL = [
    granit,
    rost,
    cloth_banner,
    skin,
    eye,
    snow_fresh,
    snow_packed,
    soil,
    ash,
    rock,
    ruin,
    ice,
    bark,
    wood,
    wood_end,
    gold,
    steel,
    iron,
    enamel,
    leather,
    cloth_cloak,
    cloth_tunic,
    cloth_boss,
    fur,
    chain,
    twig,
    needle,
    drygrass,
    bone,
]
