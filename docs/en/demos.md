# The demo games

Three games show what Skald can do. Each has a repository of its own with its texts, the programs that make its models, and a `README.md` that says how to play and change it. No game needs them, and the engine does not contain them. `skald example` lists them.

| | | Can I play it today? |
|---|---|---|
| [Klamm](https://github.com/skaldengine/klamm) | A small game: a gorge, a passage behind a waterfall, a temple with a boss in two forms and a dragon. Menu, two languages, saved games, quests | Yes |
| [Winterwacht](https://github.com/skaldengine/winterwacht) | A short story with one boss fight in the snow. The smallest complete one, read it first | Yes |
| [Weltenflug](https://github.com/skaldengine/weltenflug) | A camera flight through a valley, a village and a castle, with 31 people and a dragon | Yes, to watch |

Look into them when you want to see how a larger game is divided into files, or how a feature is used where it has to work together with others. To begin a game of your own they are the wrong place: `skald new` makes a small one that needs no download, see [kinds of games](kinds-of-games.md). To look up one key, `skald recipe` is quicker, see [examples](seeing.md#skald-recipe).

**Only play:** the [release 0.0.1](https://github.com/skaldengine/skald/releases/tag/v0.0.1) has Winterwacht and Weltenflug as finished programs that run without Skald.

**Change one:** the texts are in Git, the large files are not. Python 3.11 fetches them, 3.2 GB for Winterwacht or Weltenflug and 5.8 GB for Klamm:

```sh
git clone https://github.com/skaldengine/winterwacht
cd winterwacht
python art/assets.py
skald dev
```

Everything on these pages applies to it like to a game of your own. The scripts and file names of the demos are German, the pages about them say what they mean.

### When a file is missing

A game that starts without its files stops with a message that names the one it looked for: `Model '…' does not exist. Expected: …`, the same for a texture set or a sky. In a demo, run `python art/assets.py` in its folder. `skald check --all` names everything that is missing.

## The laboratory

The repository of the engine keeps one game for its tests, `lab` in the folder `tests/lab`: small scenes, one for every feature. They are the examples that [`skald recipe`](seeing.md#skald-recipe) prints, and the tests of the engine read them. Its 8 GB of models, textures and sounds are not in the repository. The `README.md` in its folder says how to make them. The texts can be read without them.

Every topic there has `scenes/<topic>.toml`, `scripts/<topic>.luau`, its materials in `materials/<topic>.toml` and mostly a bot. When you read about a feature in this documentation and want to see it in a scene, look here for the name and call `skald recipe <name>`:

| Topic | Scenes of the laboratory | Page |
|---|---|---|
| Light, picture and lens | `light`, `ambient`, `picture` | [Lights](lights.md), [picture](picture.md) |
| Sky, clouds, weather | `sky`, `sky_roof`, `sky_flight` | [Weather](weather.md) |
| Surfaces, wear, paint, cloth | `surfaces`, `surfaces_abrasion`, `surfaces_lacquer`, `surfaces_store`, `surfaces_fabric` | [Materials](materials.md) |
| Glass, liquids, rain on panes | `glass`, `glass_breakage`, `glass_drive`, `glass_rain`, `glass_trail` | [Transparency](transparency.md) |
| Hair and faces | `hair`, `faces` | [Hair](hair.md), [faces](faces.md) |
| Water and sea | `water`, `water_coast`, `sea`, `sea_beach` | [Scene format](scene-format.md) |
| Particles and effects | `effects`, `effects_show`, `spell` | [Effects](effects.md) |
| Shaders of the game | `shader`, `shader_water` | [Shaders](shaders.md) |
| Landscapes and digging | `terrain`, `trench`, `hiking` | [Landscapes](land.md) |
| Things that break, burn, fall | `physics`, `collapse`, `burning` | [Physics](physics.md) |
| Movement of figures | `animation`, `motion`, `motion_pick`, `motion_fall`, `motion_crowd` | [Animation](animation.md), [motion](motion.md) |
| Climbing and swimming | `climbing` | [Traversal](traversal.md) |
| Fighting | `fight` | [Moves](moves.md) |
| Animals and riding | `quadruped`, `riding` | [Beasts](beasts.md), [riding](riding.md) |
| Guards, squads, bosses, companions | `ai`, `heads`, `heads_squad`, `heads_boss`, `heads_companion` | [AI](ai.md), [squads](squads.md), [bosses](bosses.md), [companions](companions.md) |
| Villages and crowds | `heads_village`, `heads_life`, `crowd` | [Residents](residents.md), [villages](villages.md) |
| Simulation of masses | `simulation` | [Simulation](simulation.md) |
| Conversation, tasks, films | `story`, `tale` | [Dialogue](dialogue.md), [quests](quests.md), [cutscenes](cutscenes.md) |
| Sound and music | `sound` | [Sound](sound.md) |
| Cars, tracks, traffic | `vehicle`, `vehicle_pass`, `vehicle_workshop`, `vehicle_two`, `vehicle_traffic` | [Cars](cars.md), [racing](racing.md), [traffic](traffic.md) |
| Playing together | `net`, `modes`, `pvp`, `pvp_loot`, `pvp_village` | [Networking](networking.md), [matches](matches.md) |
| 2D | `flat_pixel`, `flat_bone`, `flat_water`, `flat_world`, `flat_net`, `flat_net_top` | [2D](2d.md) |
| Upscaling and settings | `upscale`, `settings` | [Upscaling](upscaling.md), [settings](settings.md) |
| One scene into the next | `transition`, `transition_cave` | [Scripting](scripting.md) |
| Models without a download | `models` | [Models](models.md) |
| Finding mistakes | `eyes`, `playtest` | [Seeing](seeing.md), [playtest](playtest.md) |
| Measuring | `map`, `beat`, `geometry` | [Performance](performance.md) |

Two of them are wrong on purpose. Every exhibit in `eyes` whose name starts with `bad_` has one fault that `skald inspect` must find, and `playtest` has three mistakes that `skald playtest` must find. Do not copy from them.

## Take something along

The files of the demos and the laboratory are ordinary text files, and copying from them is what they are there for. Three things have to come along with a part of a scene:

1. **The materials.** A name in `material = …` has to stand in `materials.toml` or in a file in `materials/` of your game.
2. **The models and textures** those lines name. Copy them into `models/` and `textures/` of your game.
3. **The modules** a script requires. `require("skald/…")` is part of the engine, every other name is a file in `scripts/`.

Then let the engine say what is still missing:

```sh
skald check
```

The [Apache License 2.0](../../LICENSE) covers the engine, the laboratory and everything its scripts generate. The repositories of the demo games name their own sources.
