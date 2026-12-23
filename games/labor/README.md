# Labor

A game made of small test scenes, one per engine feature. Every feature has `scenes/<topic>.toml`, `scripts/<topic>.luau`, its materials in `materials/<topic>.toml`, a bot `bots/<topic>.luau` that passes or fails, and views in `pictures.toml`.

```sh
skald --game labor dev --scene <topic>
skald --game labor test <topic>
```

The basic models and textures are not in the repository. `skald new` generates the same ones: create a throwaway game and copy its `models/`, `textures/` and `terrain.hgt` here.

The pictures of the 2D scenes (`flach_…`) come from `python scripts/flat_art/cave.py games/labor`.

The light lab makes its own hall, lamps and projector pictures: run `dinge.py`, `halle.py` and `bilder.py` in `art/labor/licht/`.
