# Labor

A game made of small test scenes, one per engine feature. Every feature has `scenes/<topic>.toml`, `scripts/<topic>.luau`, its materials in `materials/<topic>.toml`, a bot `bots/<topic>.luau` that passes or fails, and views in `pictures.toml`.

```sh
skald --game labor dev --scene <topic>
skald --game labor test <topic>
```

The basic models and textures are not in the repository. `skald new` generates the same ones: create a throwaway game and copy its `models/`, `textures/` and `terrain.hgt` here.

Texture sets and sounds that several topics share are computed by `python art/labor/grund.py` into this folder. It only makes what is missing, and says how to get the recorded motions of `animation`. The laboratory needs nothing from `cache/art`.

The light lab makes its own hall, lamps and projector pictures: run `dinge.py`, `halle.py` and `bilder.py` in `art/labor/licht/`.
