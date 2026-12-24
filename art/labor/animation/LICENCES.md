# Sources of the recorded motion

Everything here may be used and passed on in a free or commercial game. The packed libraries `held.skmo`, `gang.skmo` and `lauf.skmo` in `games/labor/motions` carry the origin of every single motion (`skald motions held/*` prints it). None of the original files are in the repository or in a finished game.

| Source | Used for | Licence | Where |
|---|---|---|---|
| **100STYLE** by Ian Mason, Sebastian Starke, Taku Komura | steps in guard: forward, backward, sideways. `gang.skmo`: 5½ minutes of changes of direction in the styles Neutral, Rushed and Proud. `lauf.skmo`: running forward, sideways and backward in the styles Rushed and Angry | CC BY 4.0 | Zenodo, record 8127870 |
| **Touché** by the University of Bath (CAMERA) and Ninja Theory | two-handed sword: guard, low cut, parry | CC BY 4.0 (`animation_data.zip`) | University of Bath Research Data Archive, doi:10.15125/BATH-00754 |
| **ACCAD Motion Lab**, Ohio State University | walking, running, starts, stops, turns, standing | CC BY 3.0 | Open Motion Project, accad.osu.edu |
| **Universal Animation Library 1 and 2** (standard) by Quaternius | sprint, sword strikes, dash, block, hits, knockback, getting up, roll, death, climbing one metre, torch arm | CC0 1.0 | quaternius.com |

## Text for the credits of a game

> Motion capture: 100STYLE by Ian Mason, Sebastian Starke and Taku Komura (CC BY 4.0). Touché by the University of Bath and Ninja Theory (CC BY 4.0). ACCAD Motion Lab, The Ohio State University (CC BY 3.0). Universal Animation Library by Quaternius (CC0). All motions were cut, retargeted and adjusted.

The CMU database (mocap.cs.cmu.edu) was only used to test the importer. Nothing of it is in the library.

## Changes

Cut, carried over to another skeleton, straightened, closed into loops, speed adjusted, foot contacts found, mirrored while playing. The recipes are `held.toml`, `gang.toml` and `lauf.toml`.
