# Sources of the sound lab

The files are not in the repository. `quelle.py`, `klaenge.py`, `musik.py` and `welt.py` in this folder make them.

## Recordings: footsteps

Taken from the finished sounds of the game Klamm (`games/klamm/lizenzen/Klang.md`), there edited and layered; here made mono, trimmed and levelled by `klaenge.py`.

| Our files | Recording | Author | Licence | Address |
|---|---|---|---|---|
| `klang_step_stone_1` … `_6` | Footsteps on Tiles.wav | RutgerMuller | CC0 1.0 | https://freesound.org/s/50725/ |
| | footsteps in a water puddle | hintringer | CC0 1.0 | https://freesound.org/s/249911/ |
| | Footsteps boots.wav | gpag1 | CC0 1.0 | https://freesound.org/s/392483/ |
| `klang_step_gravel_1` … `_6` | tlf-walking_running_gravel_01.wav | islandan | CC0 1.0 | https://freesound.org/s/394856/ |
| | Walk on a gravel.wav | 14FPanskaSilovsky_Petr | CC0 1.0 | https://freesound.org/s/419931/ |
| | Footsteps boots.wav | gpag1 | CC0 1.0 | https://freesound.org/s/392483/ |
| `klang_step_grass_1` … `_6` | WalkMedDryGrass.wav | UATaudio | **CC-BY 3.0** | https://freesound.org/s/31153/ |
| | footsteps over dry leaves .WAV | jesusXXX | CC0 1.0 | https://freesound.org/s/259697/ |
| | soil_18c_trekkingboots_run.wav | sturmankin | CC0 1.0 | https://freesound.org/s/278931/ |
| `klang_step_water_1` … `_6` | Stepping in puddles w ambient rain.wav | mffm | CC0 1.0 | https://freesound.org/s/236293/ |
| | Water Splashes | alegemaate | CC0 1.0 | https://freesound.org/s/364701/ |

Notice for the CC-BY recording:

> "WalkMedDryGrass.wav" by UATaudio, https://freesound.org/s/31153/, licensed under CC-BY 3.0 (https://creativecommons.org/licenses/by/3.0/), edited and layered.

## Textures and grass

From [Poly Haven](https://polyhaven.com/license), CC0, by way of Klamm, reduced and renamed by `quelle.py`:

| Our files | Page |
|---|---|
| `klang_rock_*` | https://polyhaven.com/a/rock_2 |
| `klang_cave_*` | https://polyhaven.com/a/rock_boulder_dry |
| `klang_meadow_*` | https://polyhaven.com/a/forrest_ground_01 |
| `klang_path_*` | https://polyhaven.com/a/brown_mud_leaves_01 |
| `klang_pits_*` | https://polyhaven.com/a/rock_pitted_mossy |
| `klang_grass_*` (texture and models) | https://polyhaven.com/a/grass_medium_01 |

## Head filters of the engine

`crates/skald-sound/data/head.bin` is computed by `art/hrtf.py` from the measurements of subject D1 (KU100 dummy head) of the SADIE II database, University of York, Apache License 2.0: https://www.york.ac.uk/sadie-project/database.html
C. Armstrong, L. Thresh, D. Murphy, G. Kearney: "A Perceptual Evaluation of Individual and Non-Individual HRTFs: A Case Study of the SADIE II Database", Applied Sciences 8 (11), 2018.

## Computed here

Birds, crickets, drops, door, mugs, steps on wood: `klaenge.py`. All music: `musik.py`. Landscape, tavern, barrel, torch: `welt.py`, `bau.py`.
