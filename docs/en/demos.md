# The demo games

Three games and a laboratory come with the repository of Skald. They are examples: no game needs them, and an installed engine does not contain them. `skald example` lists them.

| | |
|---|---|
| `winterwacht` | A short story with one boss fight in the snow |
| `weltenflug` | A camera flight through a valley, a village and a castle, with 31 people and a dragon |
| `klamm` | A small game: a gorge, a passage behind a waterfall, a temple with a boss in two forms and a dragon |
| `labor` | The laboratory: one scene for every feature. Its texts are the examples that `skald recipe` prints. |

Look into them when you want to see how a larger game is divided into files, or how a feature is used where it has to work together with others. To begin a game of your own they are the wrong place: `skald new` makes a small one that needs no download, see [kinds of games](kinds-of-games.md). To look up one key, `skald recipe` is quicker, see [examples](seeing.md#skald-recipe).

What `skald example` prints for each of them: the name, the space it takes, one sentence and the way to get it.

```text
winterwacht (its texts 15 MB, models and textures 5 GB together with weltenflug)
  A short story with one boss fight in the snow
    To play:   skald-winterwacht.zip from https://github.com/vibec-studios/skald/releases/tag/v0.0.1
    To change: clone https://github.com/vibec-studios/skald and run scripts/demos/assets.ps1 (Linux: assets.sh) there
```

| You want to | Do this | On the disk |
|---|---|---|
| Play one of them | [Only play](#only-play) | The unpacked archive |
| Read how something is made | Clone the repository, open the text files | No assets needed |
| Change `winterwacht` or `weltenflug` and see it | [Run from the repository](#run-from-the-repository) | 5 GB in `cache/art`, 2.6 GB in `cache/cooked` |
| Do the same with `klamm` | [Klamm](#klamm) | 1.9 GB of scans on top, and the finished files of the cave |
| Run the laboratory | [The laboratory](#the-laboratory) | 8 GB |

## Only play

Download `skald-winterwacht.zip`, or both parts of `skald-weltenflug`, from the [release](https://github.com/vibec-studios/skald/releases/tag/v0.0.1). Unpack both parts into the same folder. The games run without Rust and without the repository. Klamm is newer than the release.

## Run from the repository

[Build Skald from its sources](getting-started.md#build-from-source) and fetch the [assets](#assets). Then, in the repository:

```sh
skald --game winterwacht play
skald --game weltenflug play
skald --game klamm play
```

| Action | Keyboard and mouse | Gamepad |
|---|---|---|
| Move, look | WASD or arrows, mouse | Sticks |
| Attack, heavy attack | Left, right mouse button (or J, K) | West or RB, North or RT |
| Dodge | Space | East |
| Lock on | Q, Tab or middle mouse button | Right stick click |
| Use | E or Enter | South |
| Heal, block | R or H, F | – , LB |
| Sprint, walk | Shift, left Alt | Left stick click or LT, – |
| Skip a cutscene | Hold Space or Enter | Hold South |
| Pause | Esc or P | Start |

F1 cycles the performance overlay, F11 toggles fullscreen.

Add `--scene` to start in another place, for example `skald --game klamm play --scene hoehle` to begin in the passage behind the waterfall. The scripts and file names of the demos are German, the [table of German words](getting-started.md#german-words-you-will-meet) helps with the ones that return often.

## What each of them teaches

The folders have the same structure as any other game, see [anatomy of a game](getting-started.md#anatomy-of-a-game). The scene file holds what stands around, the script of the same name holds what happens, and a long script requires its parts from a folder with its name.

### Inside Winterwacht

A hero wakes at a fire, follows a path, draws a sword from an altar and fights the guardian of the frost. One scene, one opponent, three [cutscenes](cutscenes.md): the smallest complete story of the three, and the one to read first.

| File in `games/winterwacht/` | What to learn there |
|---|---|
| `scripts/winterwacht.luau` | How the main script of a scene stays short: it requires the camp, the sword, the fight, the steps and the end from `scripts/winterwacht/` |
| `scripts/waechter.luau`, `characters/waechter.toml` | A boss written by hand instead of with a [mind](bosses.md) |
| `scripts/hud.luau` | Life, stamina and prompts drawn with the [interface](ui.md) functions |
| `cutscenes/intro.toml`, `erwachen.toml`, `sieg.toml` | Cameras, words and moves on one timeline |
| `bots/kaempfer.luau` | A [bot](testing.md) that plays the whole story and wins, with a limit of 420 seconds |
| `bots/steher.luau` | A bot that does not defend itself. It proves that the guardian can win and that the game goes on in the arena afterwards |
| `playtest.toml` | What `skald playtest` has to know about a duel, see [playtest](playtest.md) |

### Inside Weltenflug

Nobody plays here. The camera flies along one path while people go their ways below, which makes it the example for large outdoor pictures and for films.

| File in `games/weltenflug/` | What to learn there |
|---|---|
| `scripts/weltenflug.luau` | 37 lines that start the parts: people, giants, houses, sky |
| `scripts/weltenflug/leute.luau`, `mensch.luau` | People with rounds of their own, with `skald/crowd` |
| `cutscenes/flug.toml` | A long flight of the camera as a [cutscene](cutscenes.md) |
| `game.toml` | `preload` for models that only a script creates |
| `calm.toml` | What `skald calm` measures while the camera moves, see [calm](calm.md) |
| `scenes/schau.toml` | A second scene to look at the figures alone |

### Inside Klamm

The largest one, with everything a small game to be sold needs: a menu, two languages, saved games, quests and an end. Its two scenes are never on the graphics card together, and the change between them happens in the dark of a passage without a cut.

| File in `games/klamm/` | What to learn there |
|---|---|
| `game.toml` | `load = "scene"`, `[save]` with a version and two automatic saves, `[build]` with `split = "scenes"` and `max_size`. See [shipping](shipping.md#ways-to-split) |
| `scenes/klamm/*.toml` | A long scene spread over files by topic: rocks, blocks, trees, plants, water, the story, the pack |
| `werte/*.toml` | Numbers that belong to the logic, kept out of the scripts |
| `scripts/gang.luau`, `scripts/gang/` | One passage that belongs to two scenes, see [change of scenes](scripting.md) |
| `dialogue/halm.talk`, `dialogue/cast.toml` | A [conversation](dialogue.md) with choices that change facts |
| `quests/*.toml`, `facts.toml` | Two [quests](quests.md) |
| `codex/*.toml` | Texts the player finds and can read again |
| `moves/*.toml`, `pairs/kampf.toml` | [Moves](moves.md) of the hero and the boss, and moves of two bodies together |
| `moods/*.toml` | The light of five places, blended while the player walks |
| `texts/`, `ui.toml` | [Two languages](texts.md) and the look of the interface |
| `lizenzen/` | Source and licence of everything that was not made for the game |

Its bots are worth reading too, because each of them guards something that broke once or could break:

| `skald --game klamm test …` | What it proves |
|---|---|
| `weg` | From the title through the waterfall and the mountain into the temple, every inscription read, without getting stuck and without a jump at the seam |
| `hoehle` | The fight against the boss until he rests |
| `geschichte` | The quest, a save and a load in the middle and at the end: nothing is forgotten |
| `felsen` | Climbing three rocks beside the path and down again |
| `rudel` | The wolves growl and let him pass, and only fight when he comes too close |
| `ganz` | The whole game from the title to the credits and back to the title, up to 1800 seconds of game time |
| `rundgang`, `film_bewegung` | Quiet walks for films: `skald --game klamm film --bot rundgang --to 100 -o cache/film.mp4` |

## Assets

`winterwacht` and `weltenflug` share their models, textures and sounds in `cache/art`. These files are too large for the repository. Without them the demos cannot start.

<!-- ASSETS -->
The [release](https://github.com/vibec-studios/skald/releases/tag/v0.0.1) contains them, and a script downloads and unpacks them into `cache/art` (3.2 GB to download, 5 GB unpacked):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/demos/assets.ps1     # Linux: scripts/demos/assets.sh
```

The first start of a demo prepares the models for the engine and takes a few minutes. The result is kept in `cache/cooked`, about 2.6 GB.
<!-- /ASSETS -->

### Klamm

`klamm` has two scenes, a gorge and a cave. The gorge uses photoscanned rocks and plants, ground textures and a sky from [Poly Haven](https://polyhaven.com). They are in the public domain (CC0). Three scripts download them (1.9 GB into `cache/scans`), turn them into the game's files and build the terrain, path and sounds. They need Python 3.10 or newer with `numpy`, `scipy` and `pillow`:

```sh
cargo build --release
python scripts/demos/fetch_scans.py
python scripts/demos/klamm.py
python art/klamm.py
```

The cave, the hero, the boss and the dragons come from the scripts `art/hoehle*.py`, `art/held*.py`, `art/lindwurm*.py`, `art/drache_schwer.py` and `art/voegel.py`. The statues in the temple are Smithsonian scans in the public domain, which `art/quellen_holen.py` downloads. Sounds and music are recordings from several collections. `games/klamm/lizenzen` names the source and licence of each. They cannot be rebuilt by a script, so `skald --game klamm play` needs the finished files. `python scripts/demos/pack_assets.py` packs them into three archives named `skald-assets-klamm-…` for a release.

Controls: left mouse button strikes, right mouse button strikes hard, space dodges, F blocks and parries, Ctrl jumps, R drinks, E is the spirit strike, Q locks the view on an enemy, Shift runs, Esc pauses. Gamepads work too.

Some more models, such as the ravens, come from `cache/art` like those of the other two demos, so run `scripts/demos/assets.ps1` as well.

### When a file is missing

A demo that starts without its assets stops with a message that names the file it looked for:

| Message | What to do |
|---|---|
| `Model '…' does not exist. Expected: …` | For `winterwacht` and `weltenflug` run the script above. For `klamm` see [Klamm](#klamm), for `labor` see [the laboratory](#the-laboratory) |
| `Texture set '…' does not exist. Expected: …` | The same. A texture set is found by its file `…_base.png` |
| `Sky '…' does not exist. Expected: …` | The same |
| `Download failed: …` | The script stops at the first failure. Run it again, it continues an interrupted download |
| `Wrong checksum, nothing installed: … Run the script again.` | The archive arrived damaged and was deleted |
| `examples.toml is missing. Unpack Skald again.` | `skald example` reads this list beside the program. Unpack the whole archive, not the program alone |

The engine looks in the folder of the game first and then in `cache/art`, so a model of your own with the same name in `games/winterwacht/models/` replaces the one of the demo.

### The scripts behind the models

You do not have to run any of these. They need Python 3 with `numpy`, `scipy` and `Pillow`.

| Script | Produces |
|---|---|
| `art/tables.py` | `font.png`, `font.json`, `blue.png`. Finished copies are in `assets/`. |
| `art/textures.py [name …]` | Texture sets |
| `art/klang.py [name …]` | Sound effects and music as WAV |
| `art/terrain.py`, `art/tal.py` | Terrain, mountains and height maps of the two demos |
| `art/arena.py`, `art/ruine.py` | Winterwacht arena |
| `art/dorf.py`, `art/markt.py`, `art/deko.py`, `art/burg.py` | Weltenflug village, market, props, castle |
| `art/wanderer.py`, `art/waechter.py` | The two humanoid characters |

Four sources need more than Python. The sword, logs, rocks and plants are Blender scenes exported with `art/export.py`. The blade engraving starts from an EXR mask. The campfire comes from a Blender fluid simulation and is part of the engine, `assets/fire.vol`. The dragon is modelled in a separate project and only imported by `art/drache.py`.

### The laboratory

`labor` has 8 GB of models, textures and sounds that only its scripts in `art/labor/` make, some of them from the files of Klamm. The `README.md` in its folder says how. Its scenes can be read without them: `skald recipe`.

Every topic there has `scenes/<topic>.toml`, `scripts/<topic>.luau`, its materials in `materials/<topic>.toml` and mostly a bot. When you read about a feature in this documentation and want to see it in a scene, look here for the name and call `skald recipe <name>`:

| Topic | Scenes of the laboratory | Page |
|---|---|---|
| Light, picture and lens | `licht`, `umlicht`, `bild` | [Lights](lights.md), [picture](picture.md) |
| Sky, clouds, weather | `himmel`, `himmel_dach`, `himmel_flug` | [Weather](weather.md) |
| Surfaces, wear, paint, cloth | `stoffe`, `stoffe_abrieb`, `stoffe_lack`, `stoffe_lager`, `stoffe_tuch` | [Materials](materials.md) |
| Glass, liquids, rain on panes | `glas`, `glas_bruch`, `glas_fahrt`, `glas_regen` | [Transparency](transparency.md) |
| Hair and faces | `haar`, `gesichter` | [Hair](hair.md), [faces](faces.md) |
| Water and sea | `wasser`, `wasser_kueste`, `meer`, `meer_strand` | [Scene format](scene-format.md) |
| Particles and effects | `effekte`, `effekte_schau`, `zauber` | [Effects](effects.md) |
| Shaders of the game | `shader`, `shader_wasser` | [Shaders](shaders.md) |
| Landscapes and digging | `gelaende`, `graben`, `wandern` | [Landscapes](land.md) |
| Things that break, burn, fall | `physik`, `einsturz`, `brand` | [Physics](physics.md) |
| Movement of figures | `animation`, `bewegung`, `bewegung_wahl`, `bewegung_sturz`, `bewegung_menge` | [Animation](animation.md), [motion](motion.md) |
| Climbing and swimming | `klettern` | [Traversal](traversal.md) |
| Fighting | `kampf` | [Moves](moves.md) |
| Animals and riding | `vierbeiner`, `reiten` | [Beasts](beasts.md), [riding](riding.md) |
| Guards, squads, bosses, companions | `ki`, `koepfe`, `koepfe_trupp`, `koepfe_boss`, `koepfe_begleiter` | [AI](ai.md), [squads](squads.md), [bosses](bosses.md), [companions](companions.md) |
| Villages and crowds | `koepfe_dorf`, `koepfe_leben`, `menge` | [Residents](residents.md), [villages](villages.md) |
| Simulation of masses | `simulation` | [Simulation](simulation.md) |
| Conversation, tasks, films | `story`, `erzaehlung` | [Dialogue](dialogue.md), [quests](quests.md), [cutscenes](cutscenes.md) |
| Sound and music | `klang` | [Sound](sound.md) |
| Cars, tracks, traffic | `fahrzeug`, `fahrzeug_pass`, `fahrzeug_werkstatt`, `fahrzeug_zwei`, `fahrzeug_verkehr` | [Cars](cars.md), [racing](racing.md), [traffic](traffic.md) |
| Playing together | `netz`, `modi`, `pvp`, `pvp_beute`, `pvp_dorf` | [Networking](networking.md), [matches](matches.md) |
| 2D | `flach_pixel`, `flach_knochen`, `flach_wasser`, `flach_welt`, `flach_netz`, `flach_netz_oben` | [2D](2d.md) |
| Upscaling and settings | `hochrechnen`, `einstellungen` | [Upscaling](upscaling.md), [settings](settings.md) |
| One scene into the next | `uebergang`, `uebergang_hoehle` | [Scripting](scripting.md) |
| Models without a download | `modelle` | [Models](models.md) |
| Finding mistakes | `augen`, `spieltest` | [Seeing](seeing.md), [playtest](playtest.md) |
| Measuring | `karte`, `takt`, `geometrie` | [Performance](performance.md) |

Two of them are wrong on purpose. Every exhibit in `augen` whose name starts with `bad_` has one fault that `skald inspect` must find, and `spieltest` has three mistakes that `skald playtest` must find. Do not copy from them.

## Take something along

The files of the demos are ordinary text files, and copying from them is what they are there for. Three things have to come along with a part of a scene:

1. **The materials.** A name in `material = …` has to stand in `materials.toml` or in a file in `materials/` of your game.
2. **The models and textures** those lines name. Copy them into `models/` and `textures/` of your game. The engine also looks in `cache/art`, so inside the repository a missing copy is not noticed until you build the game somewhere else.
3. **The modules** a script requires. `require("skald/…")` is part of the engine, every other name is a file in `scripts/`.

Then let the engine say what is still missing:

```sh
skald check
```

The [Apache License 2.0](../../LICENSE) covers the engine, the demo games and everything their scripts generate. What was not generated keeps its own terms: the scans of Klamm are in the public domain (CC0), some of its sounds and pieces of music are under CC BY and need the name of their author in your credits, and its titles use a font under the SIL Open Font License. The files in `games/klamm/lizenzen` name each of them.
