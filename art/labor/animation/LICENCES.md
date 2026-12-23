# Sources of the recorded motion

Everything here may be used and passed on in a free or commercial game. The packed library `cache/art/motions/held.skmo` carries the origin of every single motion (`skald motions held/*` prints it). None of the original files are in the repository or in a finished game.

| Source | Used for | Licence | Where |
|---|---|---|---|
| **100STYLE** by Ian Mason, Sebastian Starke, Taku Komura | walking, running, sideways, backwards, turning, standing | CC BY 4.0 | Zenodo, record 8127870 |
| **Touché** by the University of Bath (CAMERA) and Ninja Theory | two-handed sword: guard, steps, strikes, parries | CC BY 4.0 (`animation_data.zip`) | University of Bath Research Data Archive, doi:10.15125/BATH-00754 |
| **ACCAD Motion Lab**, Ohio State University | transitions: stand to walk, stops, quick turns, crouching | CC BY 3.0 | Open Motion Project, accad.osu.edu |
| **Universal Animation Library 1 and 2** (standard) by Quaternius | hits, knockback, getting up, roll, death | CC0 1.0 | quaternius.com |
| **CMU Graphics Lab Motion Capture Database** | comparison while testing the importer | free to use, copy, modify and redistribute; the data itself may not be sold as such | mocap.cs.cmu.edu |

## Text for the credits of a game

> Motion capture: 100STYLE by Ian Mason, Sebastian Starke and Taku Komura (CC BY 4.0). Touché by the University of Bath and Ninja Theory (CC BY 4.0). ACCAD Motion Lab, The Ohio State University (CC BY 3.0). Universal Animation Library by Quaternius (CC0). All motions were cut, retargeted and adjusted.

The database of CMU asks for this sentence where it is used: "The data used in this project was obtained from mocap.cs.cmu.edu. The database was created with funding from NSF EIA-0196217."

## Changes

Cut, carried over to another skeleton, straightened, closed into loops, speed adjusted, foot contacts found, mirrored while playing. The recipe is `held.toml`.
