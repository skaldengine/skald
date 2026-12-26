import zlib

import numpy as np

from .display import boss_name, heal, heart, quest, ui_choice
from .battle import music_fight1, music_fight2
from .steps import boss_step, ice_breaks, ice_crunches, step, stomper
from .voices import boss_breath, boss_loud, boss_pain, roar, hero_loud, hero_pain
from .pieces import music_finish, music_awaken, music_calm
from .environment import icewave, fire, wind, decay
from .weapons import dodge, boss_swing, swing, swing_heavy, clatter, perfect, hits_ice, hits_hero, pull
from .tool import R

JOBS = {
    **{
        f"{f.__name__}_{i}": (f, i)
        for f, c in (
            (swing, 3),
            (swing_heavy, 2),
            (boss_swing, 2),
            (hits_ice, 4),
            (hits_hero, 3),
            (clatter, 2),
            (dodge, 2),
            (step, 6),
            (boss_step, 4),
            (ice_crunches, 3),
            (boss_loud, 3),
            (boss_pain, 2),
            (boss_breath, 2),
            (hero_loud, 3),
            (hero_pain, 2),
        )
        for i in range(1, c + 1)
    },
    **{
        f.__name__: (f, None)
        for f in (
            perfect,
            pull,
            stomper,
            ice_breaks,
            roar,
            decay,
            icewave,
            fire,
            ui_choice,
            heal,
            quest,
            heart,
            boss_name,
            music_calm,
            music_fight1,
            music_fight2,
            music_finish,
            music_awaken,
        )
    },
    "wind": (lambda: wind("wind", 24, 1.0, 0.16), None),
    "storm": (lambda: wind("storm", 20, 1.5, 0.34), None),
}


def job(k):
    R.bit_generator.state = np.random.default_rng(zlib.crc32(k.encode())).bit_generator.state
    f, i = JOBS[k]
    f(i) if i else f()
    return k
