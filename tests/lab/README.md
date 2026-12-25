# The laboratory

A game made of small test scenes, one per engine feature. Every feature has `scenes/<topic>.toml`, `scripts/<topic>.luau`, its materials in `materials/<topic>.toml`, a bot `bots/<topic>.luau` that passes or fails, and views in `pictures.toml`.

```sh
skald --game lab dev --scene <topic>
skald --game lab test <topic>
```

It uses the packages `effects` and `platformer`. `python scripts/packages.py` loads both into `packages/` of the repository, in the version that the tests are made for: `scripts/packages.txt` names the commit of [skaldengine/packages](https://github.com/skaldengine/packages).

The basic models and textures are not in the repository. `skald new` generates the same ones: create a throwaway game and copy its `models/`, `textures/` and `terrain.hgt` here.

Texture sets and sounds that several topics share are computed by `python art/lab/grund.py` into this folder. It only makes what is missing, and says how to get the recorded motions of `animation`. The laboratory needs nothing from `cache/art`.

Some topics use models and scans that other scripts make. They are kept in a store, `cache/lager`. `python art/lab/lager.py` fills it, `--scans` downloads the free scans from Poly Haven, and `art/lab/lager.toml` says where each file comes from. The scripts of the topics take them from there and give them names of their own. `python art/lab/doppelt.py` finds texture sets that are there twice and points all materials to one of them.

The pictures of the 2D scenes (`flach_…`) come from `python scripts/flat_art/cave.py tests/lab`, those of the figure on bones from `python scripts/flat_art/knight.py tests/lab`.

Everything in `modelle` comes out of `skald model new`: `python art/lab/modelle/vorrat.py` writes the models, their prefabs and the pictures of their materials. The ground is made by `art/lab/stoffe/lack.py`.
The vans, lorries, bicycles and traffic lights of `fahrzeug_verkehr` and `fahrzeug_zwei` come from `python art/lab/fahrzeug/verkehr.py`, in half a minute and with numpy alone.

The light lab makes its own hall, lamps and projector pictures: run `dinge.py`, `halle.py` and `bilder.py` in `art/lab/licht/`.
