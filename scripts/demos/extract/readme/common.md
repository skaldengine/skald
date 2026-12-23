## Start

You need [Skald](SKALD), the engine. Its program `skald` has to be in your `PATH`. The models, textures and sounds are too large for Git. Get the archives of this game, put them into `dist/assets/` and unpack them:

```sh
python art/assets.py unpack
skald play
```

The first start prepares the models for the engine and takes a few minutes. The result is kept in `cache/`.

`skald check` names every file that is missing. `skald test` lets the bots play the game, `skald compare` checks the views in `pictures.toml` against `pictures/`. Notes for coding agents are in [AGENTS.md](AGENTS.md).
