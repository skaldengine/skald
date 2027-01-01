# The laboratory

A game made of small test scenes, one per engine feature. Every feature has `scenes/<topic>.toml`, `scripts/<topic>.luau`, its materials in `materials/<topic>.toml`, a bot `bots/<topic>.luau` that passes or fails, and views in `pictures.toml`.

```sh
skald --game lab dev --scene <topic>
skald --game lab test <topic>
```

It uses the packages `cars`, `effects`, `platformer` and `racing`. `python scripts/packages.py` loads them into `packages/` of the repository, in the version that the tests are made for: `scripts/packages.txt` names the commit of [skaldengine/packages](https://github.com/skaldengine/packages).

The basic models and textures are not in the repository. `skald new` generates the same ones: create a throwaway game and copy its `models/`, `textures/` and `terrain.hgt` here.

Texture sets and sounds that several topics share are computed by `python art/lab/base.py` into this folder. It only makes what is missing, and says how to get the recorded motions of `animation`. The laboratory needs nothing from `cache/art`.

Some topics use models and scans that other scripts make. They are kept in a store, `cache/store`. `python art/lab/store.py` fills it, `--scans` downloads the free scans from Poly Haven, and `art/lab/store.toml` says where each file comes from. The scripts of the topics take them from there and give them names of their own. `python art/lab/twofold.py` finds texture sets that are there twice and points all materials to one of them.

The pictures of the 2D scenes (`flat_…`) come from `python scripts/flat_art/cave.py tests/lab`, those of the figure on bones from `python scripts/flat_art/knight.py tests/lab`.

Everything in `models` comes out of `skald model new`: `python art/lab/models/stock.py` writes the models, their prefabs and the pictures of their materials. The ground is made by `art/lab/surfaces/lacquer.py`.
The vans, lorries, bicycles and traffic lights of `vehicle_traffic` and `vehicle_two` come from `python art/lab/vehicle/traffic.py`, in half a minute and with numpy alone.

The film of `video` is drawn and converted by `python art/lab/video/film.py target/release/skald`, with Pillow and ffmpeg.

The light lab makes its own hall, lamps and projector pictures: run `things.py`, `hall.py` and `pictures.py` in `art/lab/light/`.

The scene `patchwork` is a large world of 120 zones on a land with a very long description. `python art/lab/terrain/patchwork.py` writes both in a second, `--rows 900000` makes the description as long as that of a hand painted country of several kilometres (22 MB). Without it the scene is an empty landscape.
