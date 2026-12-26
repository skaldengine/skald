# Sources of the arena

| Files in `tests/lab` | Source | Licence |
|---|---|---|
| `models/pvp_*` and `textures/pvp_*` of machines, crates, barrels, lamps and other things that stand around; `pvp_rifle`, `pvp_pistol`, `pvp_machete`, `pvp_granate`, `pvp_mask`; surfaces `pvp_ground`, `pvp_brick`, `pvp_plaster`, `pvp_corrugated`, `pvp_rust`, `pvp_slab`, `pvp_lacquer`, `pvp_lacquer2`, `pvp_concrete` | Poly Haven, https://polyhaven.com, full list in `fetch.py` | CC0 1.0 |
| `models/pvp_soldier`, `models/pvp_hand_*`, `textures/pvp_hose_*`, `pvp_boot_*` | Body, overalls and boots of MakeHuman and its system assets, https://github.com/makehumancommunity/makehuman, list in `human_fetch.py`. Reshaped, dressed and rigged by `soldier.py` and `hands.py` | CC0 1.0 |
| `motions/pvp.skmo` | 100STYLE by Ian Mason, Sebastian Starke, Taku Komura | CC BY 4.0 |
| | ACCAD Motion Lab, The Ohio State University | CC BY 3.0 |
| | Universal Animation Library 1 and 2 by Quaternius | CC0 1.0 |
| `fonts/pvp_barlow_*.ttf` | Barlow Condensed by Jeremy Tribby, https://github.com/google/fonts/tree/main/ofl/barlowcondensed | SIL Open Font License 1.1 |
| Hall, containers, submachine gun, shotgun, moving parts of the weapons, bullet holes, steel, all sounds `pvp_*` and `ui_pvp_*` | Computed by the scripts in this folder | As the engine |

None of these files are in the repository. Which motion comes from where stands in `motion.toml`, with cuts and changes, and inside the library itself: `skald --game lab motions pvp/*`.

## Text for the credits of a game

> Motion capture: 100STYLE by Ian Mason, Sebastian Starke and Taku Komura (CC BY 4.0). ACCAD Motion Lab, The Ohio State University (CC BY 3.0). All motions were cut, retargeted and adjusted.
