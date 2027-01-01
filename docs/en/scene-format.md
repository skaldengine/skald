# Scene and data formats

Everything in a game folder is TOML, except scripts. Every key has a default, so a file only lists what differs. Unknown keys are errors and are reported with file and line, which catches typing mistakes.

Units are metres, seconds and degrees. y points up, forward is −z, right is +x. Colours are linear RGB and may exceed 1.

A new game is made of [objects](objects.md): one form for things, lamps, copies and cars, with the same keys below other names. This page describes the older form, `[[entity]]`, `[[light]]` and `[[prefab]]`, which keeps running. `[env]`, `[camera]`, `[[place]]` and everything outside the scenes is the same in both.

This page is for looking things up. To build a scene step by step, begin with [Your first 3D game](first-3d-game.md) or [Your first place](first-place.md). To place things with the mouse, use the [editor](editor.md): it writes the same files and keeps your comments.

Animation clips, recorded motion and cutscenes have their own pages: [Animation](animation.md), [Recorded motion](motion.md), [Cutscenes](cutscenes.md).

## The smallest scene

Three files are a game. This one works in a folder that `skald new mygame --kind empty` made, because the models `plain` and `cube` and their materials are there already:

```toml
# game.toml
title = "Cube"
start = "start"             # scenes/start.toml
format = 2                  # the scenes are made of objects
height = ""                 # flat ground at height 0
```

```toml
# scenes/start.toml
[env]
sun_height = 40
sun_strength = 8
moon = false
aurora = 0
exposure = 1
snowfall = 0
snow_cover = 0
[camera]
pos = [3, 2, 4]
target = [0, 0.5, 0]
[[object]]
model = "plain"             # what one sees of the ground
[[object]]
name = "cube"
model = "cube"
collider = { shape = "box", size = [0.5, 0.5, 0.5], offset = [0, 0.5, 0] }
```

```lua
-- scripts/start.luau
world:find("cube").yaw = 30
```

You see a cube on a plain under a clear sky. The defaults of `[env]` are a cold night with a moon, snow and northern lights, so a scene by day sets at least the values above, or it takes [`[sky]`](weather.md), which works them out from the time of day.

## `game.toml`

| Key | Type | Default | Meaning |
|---|---|---|---|
| `title` | string | required | Window title and name of the shipped executable |
| `version` | string | `""` | Version of the game as the player sees it, any text: `"1.4.2"`. It stands in the [properties of the program](shipping.md#name-version-and-icon), in [every save](saving.md#slots) and, if the game wants it, [below the settings](settings.md#skaldmenu). Nothing depends on it. |
| `id` | string | name of the folder | The folder in which a [finished game](shipping.md#what-the-folder-contains) keeps the saved games and settings of a player. `skald new` writes one that no other game has. Never change it once people play your game, they would begin anew. A game without `id` uses the name of its own folder, which another game may have too. Letters, digits, `_` and `-` |
| `engine` | string | `""` | The version of Skald the game was made with or last upgraded to: `skald new` and [`skald upgrade`](cli.md#skald-upgrade---objects---packages---dry---undo) write it at the top. A nightly writes `"nightly"`, because its number belongs to a version that is not finished yet. Without it the game counts as an old one, and a game of a newer Skald gives a warning. |
| `format` | integer | 1 | The form of its files. 2 means that everything is written as [objects](objects.md): `skald new` writes it for some kinds, `skald upgrade --objects` for a game that exists. Commands that write files, such as `skald import`, go by it. |
| `start` | string | required | First scene |
| `fps` | integer | 60 | Frame rate the engine aims for |
| `gpu_budget_ms` | number | 0 | GPU time per frame that the automatic resolution aims for. 0 means 90 % of a frame at `fps`. |
| `preload` | list of strings | `[]` | Models that only scripts spawn. Models named in scenes and characters load by themselves. `"weapons/*"` stands for all models and characters that the files of this folder name. |
| `load` | string | `"all"` | `"all"` keeps the models and textures of every scene in graphics memory, scene changes are immediate. `"scene"` keeps only what the current scene needs, for games whose scenes do not fit together. A scene change then loads what is missing while the picture is black, usually one or two seconds, or without any break if the script [prepared it](scripting.md#scene-changes). |
| `height` | string | `"terrain.hgt"` | [Height map](architecture.md#height-map), used by every scene that does not name its own. `""` means flat ground at height 0 that carries characters, cars and loose things and stops shots. Where a collider or a track lies below 0, shots and cars go down to it, so a pit works, but characters stay at 0. `"none"` means no ground at all: only colliders carry, everything else falls. |
| `language` | string | `"en"` | The language the game is written in. See [Texts](texts.md) |
| `languages` | list of strings | `[]` | Languages the player can choose, each with a file `texts/<language>.toml` |
| `[packages]` | table | `{}` | [Packages](packages.md) and the version the game wants: `fishing = "1.2"` |
| `[replaces]` | table | `{}` | What a package may replace of the engine: `"effects/bullet" = "fishing"`, see [Names of the engine](packages.md#names-of-the-engine) |
| `[save]` | table | | `version`, `slots`, `autos` and `remember`, see [Saving](saving.md#slots) |
| `[build]` | table | | How `skald build` makes the finished game: `split` and `max_size` spread it over [files](shipping.md#ways-to-split), `textures` and `leave_out` make it [smaller](shipping.md#a-smaller-game), `icon` is its [picture](shipping.md#name-version-and-icon), `[build.web]` describes its page [in the browser](browser.md) |

## Where files are found

Models, texture sets, sounds and the height map are looked up in the game folder first, then in `cache/art`, which all games of a project share:

| Named in a file | Looked up as |
|---|---|
| `model = "stone"` | `models/stone.skraw` |
| `set = "rock"` | `textures/rock_base.png` and the other pictures of the set |
| `name = "wind"` for a sound | `sounds/wind.wav`, `.opus`, `.ogg`, `.flac` or `.mp3` |
| `e:say("intro")` in a script | `speech/intro.wav` or `speech/intro.ogg`, only in the game folder |
| `height = "terrain.hgt"` | `terrain.hgt` |

Files that are missing in both places are named by `skald check`.

## Scenes

`scenes/<name>.toml` describes one place. With a table `[canvas]` it is a [2D scene](2d.md). Every scene needs a script, even if the file is empty. It is `scripts/<name>.luau` unless `script = "scripts/other.luau"` says otherwise. That key has to stand above the first `[table]`.

A scene with ground of its own, a cave for instance, names it the same way: `height = "cave.hgt"`. `""` means flat ground at height 0, `"none"` no ground at all.

A race track is named the same way: `track = "ring"` lays `tracks/ring.toml` into the scene, and `assist = "simulation"`, `"sport"` or `"arcade"` says how much the [cars](cars.md#help-for-the-driver) help their driver. See [Racing](racing.md). `[traffic]` lets cars drive along the roads of a scene, see [Traffic](traffic.md).

Instead of a height map a scene can stand on a whole landscape from `lands/`: `land = "valley"`, above the first table. It brings its ground, roads, rivers, lakes and plants, see [Landscapes](land.md). A scene has either `land` or `height`. Everything with `ground = true` stands on it. A scene that is used as a [zone](#zone-parts-of-a-large-world) cannot have a land.

With [`load = "scene"`](#gametoml) a scene also names what only its script uses, above the first table: `preload = ["hero", "lantern", "cloth_red"]`. Each entry is a model, a character, a [prefab](#prefab-a-group-of-things-as-one) or a material. Without it, `world:spawn` reports what is missing, and `skald check` finds it before you do.

### Keys above the first table

They stand at the top of `scenes/<name>.toml`, before the first `[table]`. Below one they would belong to that table.

| Key | Default | Meaning |
|---|---|---|
| `script` | `"scripts/<name>.luau"` | The script of this scene |
| `height` | from `game.toml` | Height map of this scene, `""` = flat ground at 0, `"none"` = no ground |
| `land` | – | A [landscape](land.md) from `lands/` instead of a height map |
| `preload` | `[]` | Models, characters, prefabs and materials that only the script uses. Counts with `load = "scene"` |
| `remember` | from [`[save]`](saving.md#slots) | true: what happened here is kept when the player leaves, false: it begins anew |
| `signals` | `[]` | Signals that exist from the start and are off: switches that only a [script turns](building-blocks.md#in-scripts). `signals = ["paid"]` lets a door need `paid`, `signal("paid", true)` gives it |
| `track` | – | A [race track](racing.md) from `tracks/` |
| `assist` | `"sport"` | `"simulation"`, `"sport"` or `"arcade"`: help for the drivers of [cars](cars.md#help-for-the-driver) |
| `sim` | – | A [simulation](simulation.md) from `sims/<name>.toml` that runs in this scene: a town, a swarm, an ecosystem |

### All tables

Tables in single brackets exist once, tables in double brackets as often as you like. All keys are on the page in the last column.

| Table | What it is | |
|---|---|---|
| `[env]` | Light, fog, look of the picture | [Below](#env-light-weather-look) |
| `[sky]`, `[weather]` | Time of day, clouds, rain, snow | [Sky and weather](weather.md) |
| `[camera]` | The view at the start | [Below](#camera) |
| `[fire]` | A fire | [Below](#fire) |
| `[key_light]` | What the light that follows the figures does differently here | [Exposure, colour, lens](picture.md#key_light-light-that-follows-a-figure) |
| `[presets.high]` and the other qualities | What a quality means in this scene | [Below](#presets-what-a-quality-means-here) |
| `[physics]` | Gravity, layers, rubble | [Physics](physics.md#loose-bodies) |
| `[nav]` | Ways for characters | [Characters that think](ai.md#nav-in-the-scene-file) |
| `[sound]` | Reverberation, sources, ambience | [Sound](sound.md#sound-in-a-scene) |
| `[traffic]` | Cars on the roads | [Traffic](traffic.md) |
| `[[entity]]`, `[[place]]`, `[[prefab]]`, `[[scatter]]` | Things: one, many by a list, a group, many at random | Below |
| `[[light]]` | Lamps | [Lights](lights.md#keys) |
| `[[water]]`, `[[mist]]` | Rivers, lakes, seas; spray and haze | Below |
| `[[decal]]` | Blood, cracks, runes on what is there | [Glass, veils and decals](transparency.md#decal) |
| `[[indoor]]` | Houses and caves | [Below](#indoor-houses-and-caves) |
| `[[mood]]` | Boxes with a look of their own | [Moods](picture.md#moods) |
| `[[zone]]` | Parts of a large world | [Below](#zone-parts-of-a-large-world) |
| `[[joint]]`, `[[rope]]` | Hinges, springs; ropes, chains, hanging bridges | [Joints](physics.md#joints) |
| `[[cloth]]` | Flags, curtains, tents | [Cloth](physics.md#cloth) |
| `[[vehicle]]` | Something on sprung wheels | [Vehicles](physics.md#vehicles) |
| `[[volume]]` | A room that reports who enters, with wind or gravity of its own | [Volumes](physics.md#volumes) |
| `[[compute]]`, `[[screen]]` | Shaders of the game | [Shaders](shaders.md) |
| `[[accept]]` | Findings that are meant to be | [Below](#accept-a-finding-that-is-meant-to-be) |
| `[canvas]`, `[[layer]]`, `[[map]]`, `[[link]]`, `[[pool]]`, `[[air]]` | Only in 2D | [2D games](2d.md#canvas) |

### Scenes in folders

The name of a scene is its path below `scenes/`: `scenes/regions/north.toml` is the scene `regions/north`, with the script `scripts/regions/north.luau`. So a world of many regions does not need them all in one folder:

```toml
[[zone]]
scene = "regions/north"         # scenes/regions/north.toml
size = [240, 240]
```

- Models work the same way: `models/houses/barn.skraw` is `model = "houses/barn"`. The folder `models/outlook/` belongs to the engine.
- Two files of the same name in different folders are two different things, `old/north` and `regions/north`. None of them hides the other. A name without its folder, `scene = "north"` or `model = "barn"`, is an error that lists the names it could mean.
- `skald build` and `skald check` treat such a scene like any other. `leave_out` takes the whole name, `"regions/north"`.
- If a scene has the name of the folder, `scenes/regions.toml`, then everything in the folder is [a part of that scene](#a-scene-in-several-files) and no scene of its own. A zone that names such a part is an error.
- Names that begin with a [package](packages.md#which-file-counts) of the game mean its scenes, `lamps/demo`. A file `scenes/lamps/demo.toml` of the game counts before them.

### A scene in several files

A long scene is easier to work with in parts. Next to `scenes/<name>.toml` a folder `scenes/<name>/` may hold any number of further files, also in subfolders. All of them together are one scene:

```console
scenes/gorge.toml              env, camera, script, height, preload, fire
scenes/gorge/rocks.toml        things
scenes/gorge/camp/tents.toml   things
```

- The main file comes first, then the folder in the order of the paths. A file in a folder is part of the scene, it needs no entry anywhere.
- Things may stand in any of the files: `[[entity]]`, `[[place]]`, `[[prefab]]`, `[[scatter]]`, `[[light]]`, `[[decal]]`, `[[water]]`, `[[mist]]`, `[[indoor]]`, `[[zone]]`, `[[joint]]`, `[[rope]]`, `[[cloth]]`, `[[volume]]`, `[[vehicle]]`, and in a [2D scene](2d.md#tiles) `[[map]]`, `[[link]]`, `[[pool]]`, `[[air]]`. Everything else belongs into the main file.
- Names are unique in the whole scene. An error names the file and the line.
- [`skald scene split`](cli.md#skald-scene) divides a long file for you. `skald check` gives a hint above 500 lines. The rows of a `[[place]]` do not count.

Every thing may have two more keys that only bring order and change nothing in the world: `group = "camp/east"` is its folder in the scene tree, and things without a `name` of their own, like `[[light]]`, take one so that you can find them.

### `[env]`: light, weather, look

Every value can also be read and written at runtime as `world.env.<key>` or `skald set env.<key>`.

| Key | Default | Meaning |
|---|---|---|
| `sun_angle` | 215 | Compass direction of sun or moon |
| `sun_height` | 24 | Height above the horizon |
| `sun_color` | `[0.62, 0.76, 1.0]` | |
| `sun_strength` | 1.5 | 0 turns it off |
| `sun_size` | 1.2 | Apparent diameter in degrees. Larger gives softer shadows. |
| `moon` | true | Draw a moon instead of a sun disc |
| `sun_disc` | 1 | Brightness of that disc in the sky. 0 = none, for a `sky_image` whose sun is already painted. The light stays. The disc is far brighter than white, so it only looks dimmer at values below about 0.02. Under [`[sky]`](weather.md) it applies to the sun, not to the moon. Clouds in front of the sun dim the disc and turn its edge into a soft glow, the more the thicker they are. |
| `zenith` | `[0.030, 0.060, 0.135]` | Sky colour overhead |
| `horizon` | `[0.16, 0.24, 0.36]` | Sky colour at the horizon, also tints the fog unless it has a `fog_color` of its own |
| `sky` | 1.0 | Brightness of the sky and its light |
| `sky_look` | 1.0 | How bright the sky and the haze in front of it look, compared to the light they give. `sky = 2` with `sky_look = 0.5` lights the ground twice as much under the same sky: a dark evening sky over bright snow, as painters like it. |
| `sky_image` | `""` | Photographed sky, `skies/<name>.hdr` (equirectangular Radiance HDR). It replaces the calculated sky and also supplies the ambient light. The sun still comes from `sun_angle` and `sun_height`, so turn the picture until its sun stands there. |
| `sky_turn` | 0 | Turns the sky picture around the vertical axis, in degrees |
| `indoor` | 0 | 1 = the whole scene lies inside: light of the sky arrives only where a ray really finds the sky. Without it caves and rooms look milky. In a zone it applies to the area of the zone. For a house or a cave in an open scene use [`[[indoor]]`](#indoor-houses-and-caves). |
| `clouds` | 0.45 | Cloud cover |
| `aurora` | 1.0 | Strength of the northern lights, 0 = none. A bright `zenith`, as by day, hides them |
| `fog` | 0.010 | Density |
| `fog_height` | 5.0 | Height in metres over which fog thins out, at least 0.1 |
| `fog_color`, `fog_own` | `[0.16, 0.24, 0.36]`, 0 | A colour for the fog that does not depend on the sky, and how much it counts: 0 = the fog takes its colour from the sky and what it lights, 1 = only from `fog_color`. Sun and lamps shine into it either way. |
| `fog_sky` | 1 | How much the fog also lies in front of the sky. 0 for a `sky_image` that shows its haze already, or for a clear sky above misty ground. |
| `fog_fade` | 0 | From this many metres on the fog has the colour of the sky behind it, and gradually so before that, so distant mountains sink into the sky they stand in front of instead of turning into one flat colour. Beyond `fog_far` it also thins out over `fog_height`, so the foot of a mountain is lost in mist and its peak stays clear. Lamps and shafts of light in the fog fade with it. 0 = never |
| `fog_back` | 1 | How much sunlight the fog also throws sideways and back. With 0 it glows only toward the sun and keeps its own colour (`fog_color`) where the sun is behind you, as the cold haze of a winter evening does |
| `fog_far` | 70 | Reach of the fog volume with visible shafts of light, in metres, at least 5. Farther away the fog is calculated without shadows and without lamps. |
| `snowfall` | 0.5 | Falling snow. Also sets how fast tracks fill up. |
| `dust` | 0 | Motes in the air that light up where light falls, 1 = many |
| `wind` | 1.0 | Moves plants, cloth, fog and particles |
| `exposure` | 1.6 | Brightness of the image |
| `saturation` | 1.05 | |
| `contrast` | 1.0 | Steepness of the tone curve |
| `lift` | `[0.004, 0.006, 0.012]` | Colour added to the darkest tones |
| `vignette` | 0.55 | Darkening towards the corners |
| `snow_cover` | 0.6 | How much snow lies on things that do not set their own `snow` |
| `meter`, `regions`, `grade`, `glare` | | Tables for automatic exposure, local exposure, colours and glare, see [Exposure, colour, lens](picture.md) |

`[env.contact]` joins things to the ground they stand on, see [Surfaces with history](materials.md#contact-with-the-ground).

### `[sky]` and `[weather]`

A sky calculated from the time of day, clouds, rain, snow, storms: see [Sky and weather](weather.md).

### `[camera]`

The view at the start. After that the camera belongs to the script.

| Key | Default | Meaning |
|---|---|---|
| `pos` | `[0, 2, 6]` | |
| `target` | `[0, 1, 0]` | Point the camera looks at |
| `fov` | 50 | Vertical field of view |
| `focus` | 0 | Distance in focus, 0 = distance to `target` |
| `aperture` | 0 | Depth of field, 0 = everything sharp |
| `focus_on` | `""` | Keep this thing in focus: `"entity"` or `"entity:bone"` |
| `lens` | | Shape of the blur, see [Exposure, colour, lens](picture.md#cameralens-blur) |

### `[presets]`: what a quality means here

```toml
[presets.high]
"graphics.reflections" = "medium"
"graphics.fog" = "low"
[presets.ultra]
"graphics.reflections" = "high"
```

One table for each [quality](settings.md#quality) that means something else in this scene than in the rest of the game, from `low` to `cinematic`. The keys are the options of the player that belong to a quality. They count as long as the scene is there, stronger than the `settings.toml` of the game and weaker than what the player chose. What cannot stand here and how to see what counts is under [A quality for one scene](settings.md#a-quality-for-one-scene).

### `[[compute]]`

A shader of the game that computes a grid of cells again and again, for waves, heat, tracks, growth or a swarm of particles, see [Memory](shaders.md#memory).

### `[[screen]]`

A shader of the game over the whole picture, see [The whole picture](shaders.md#the-whole-picture).

### `[[mood]]`

A box with values of its own for `[env]`, see [Moods](picture.md#moods).

| Key | Default | Meaning |
|---|---|---|
| `mood` | required | A file in `moods/` |
| `pos` | `[0, 0, 0]` | Middle of the box |
| `size` | required | Full edge lengths `[x, y, z]`. Inside, the mood holds completely |
| `soft` | 4 | Metres around the box until it has faded out |

### `[[entity]]`: a thing

An entity needs at least one of `model`, `character`, `car`, `collider`, `light`, `fire`, `effect`, `ladder` or `parts`, in 2D also `sprite` or `body`. With only a `name` or `tags` it marks a place that scripts ask for.

| Key | Default | Meaning |
|---|---|---|
| `name` | `""` | Name for scripts and commands, unique in the scene |
| `model` | `""` | `models/<model>.skraw` |
| `character` | – | `characters/<name>.toml` instead of a model |
| `car` | – | `cars/<name>.toml` or a [preset](cars.md): a car that can be driven. Its models come from that file |
| `pos` | `[0, 0, 0]` | |
| `rot` | `[0, 0, 0]` | Yaw, pitch, roll |
| `scale` | 1.0 | One number or `[x, y, z]` |
| `ground` | false | Count `pos.y` from the terrain |
| `snow` | −1 | Snow cover, −1 = `env.snow_cover` |
| `glow` | 0 | Multiplies all emissive parts of the material |
| `tint` | `[1, 1, 1, 0]` | Colour, and how strongly it applies. Three numbers apply fully |
| `dirt` | 0 | 0–1: [mud and dust](materials.md#dirt), 1 = caked |
| `dirt_color` | `[0.20, 0.135, 0.08]` | |
| `paint` | `{}` | Swap materials for this entity only: `{ w_cloak = "cloak_red" }`. A material the model does not have is an error that names those it has |
| `shade` | `{}` | Values for a [shader of the game](shaders.md), for this entity only: `{ melt = 0.4 }` |
| `visible` | true | |
| `wind` | false | Bend with the wind, for plants. They also give way to the feet of characters and to the downwash of flying creatures. The alpha of the vertex colours says how far a point moves: 1 = about a metre, a blade of grass wants 0.1 at the tip and 0 at the root. |
| `rt` | true | Visible to rays: casts shadows and appears in reflections. Turn it off for small things nobody would miss there. |
| `rt_detail` | 1 | 0.01–1: how fine the mesh is that its shadows, bounced light and reflections are made with. 1 = as fine as the distance needs, 0.05 = off by up to twenty times as much: 5 cm from close up, 15 cm at 7 m. Trees with modelled needles cost rays the most and move in the wind anyway, 0.05 to 0.1 is enough for them. Not for walls, which would let light through at their edges. Glass ignores it |
| `shelter` | true | What lies below it stays dry and free of snow, see [What gets wet and white](weather.md#what-gets-wet-and-white). Turn it off for something that is no roof in the world of the game, such as a dome that only reflections show |
| `far` | 0 | Not drawn beyond this distance in metres, 0 = always drawn. It shrinks before it disappears: over the last fifth of the way with `rt = false`, otherwise over the last sixteenth. Characters and cloth fade over the last tenth, with their shadow and with what they carry |
| `collider` | – | See below |
| `mass` | 0 | Above 0 the entity becomes a loose body of that many kilograms, see [Physics](physics.md) |
| `falls` | 0 | Above 0 the entity stands fixed until [nothing carries it any more](physics.md#what-loses-its-support), then it falls as a body of that many kilograms |
| `breaks` | true | May break if its model is listed in [`breakables.toml`](physics.md#things-that-break) |
| `boat` | – | Makes the entity a [boat](#boats-and-things-that-float) |
| `plane` | – | Gives a loose entity or a boat wings and an engine, see [Planes](planes.md) |
| `tags` | `[]` | Groups for `world:all(tag)` |
| `light` | – | A [lamp](lights.md) attached to the entity, `pos` relative to it |
| `channels` | `[1]` | [Light channels](lights.md#channels) it listens to |
| `mark` | 0 | 0–255: a number for a [shader over the whole picture](shaders.md#what-is-seen-there), for outlines or the colours of a team |
| `fire` | – | A fire attached to the entity, `pos` relative to it |
| `effect` | – | Particles attached to the entity: `"torch"` or `{ name = "torch", pos = [0, 1.7, 0], scale = 1 }`, see [Effects](effects.md) |
| `parts` | `{}` | [Building blocks](building-blocks.md#parts) with their keys: `parts.door = { move = [0, 3, 0] }`. The thing then opens, can be collected or hurts without a script |
| `sprite` | – | A picture instead of a model, a name or a table, see [Sprites](2d.md#sprites). Also works [in a 3D scene](2d.md#sprites-in-a-3d-scene) |
| `body` | – | Only in 2D: what it collides with, see [Bodies](2d.md#bodies) |
| `climb` | – | true: characters with [traversal](traversal.md) climb freely on it. false: they never hold on to it |
| `ladder` | – | `{ height, width, step, first, round }`, see [ladders](traversal.md#ladders) |
| `rope` | – | `{ length, end, climb, radius }`, needs a `character` with `body`, see [ropes](traversal.md#ropes) |
| `save` | false | For `world:spawn` in scripts: the thing belongs to a [saved game](saving.md). What stands in a scene file is remembered anyway. |

`collider = { shape = "box", size = [0.5, 0.4, 0.5], offset = [0, 0.4, 0] }`

| `shape` | `size` |
|---|---|
| `box` | Half extents `[x, y, z]` |
| `sphere` | `[radius]` |
| `capsule`, `cylinder` | `[radius, half height]` |
| `hull` | – The convex hull of the model, for loose stones, barrels and fragments |
| `mesh` | – The triangles of the model itself, for cliffs, caves and buildings. Only for fixed entities in the scene file. |
| `none` | – |

### What characters walk on

Ground is the highest surface under the feet that a step can reach: the terrain or the top of any fixed collider. So stairs, bridges, floors, rocks and roofs need nothing but a `collider`. Someone below a bridge stays below it, and low ceilings stop the head.

- Use `mesh` for things whose shape matters, like stairs and rocks, and `box` for flat ones. The feet stand on the collider, not on the picture. A box that is larger than its model makes characters float.
- Steps up to `step` are walked up and down without hopping, higher ones are walls. The body rises evenly, and each foot stands on its own step.
- Faces steeper than `slope` cannot be climbed, also not by many small ledges. A character that jumps onto one slides down.
- Gaps narrower than the feet, as between planks, carry.
- A fixed collider that a script moves or turns is a platform: it carries whoever stands on it, and pushes aside whoever is in its way. Move it a little every frame. More than 2 m in one frame count as a jump that nobody follows.
- Someone who falls into a hole between rocks without a way out pulls themselves out after half a second, as long as the edge is below 60 % of their height.
- Characters with `solid = false` ignore colliders and stay on the terrain.
- Snow tracks and dust appear on the terrain only.

`offset` moves the collider relative to the entity and defaults to `[0, 0, 0]`. Without an offset it is centred on the entity's origin. `size` and `offset` grow with the `scale` of the entity.

The other keys of `collider`. [Physics](physics.md#loose-bodies) explains them:

| Key | Default | Meaning |
|---|---|---|
| `material` | `""` | What it is made of, for sounds and dust |
| `layer` | `""` | A layer of `[physics]` that says what it collides with |
| `friction`, `bounce` | 0.8, 0.18 | |
| `fast` | false | Never passes through anything, for arrows and balls |
| `carries` | false | Carries characters although it is lighter than 25 kg |
| `gravity` | 1 | Share of the gravity, 0 = floats |
| `drag`, `spin_drag` | 0.15, 0.4 | How much the air slows flight and spin, per second |
| `lock` | `[]` | Axes along which it does not move: `x`, `y`, `z`, `turn`, `turn_x`, `turn_y`, `turn_z` |
| `center` | middle of the shape | Centre of mass |
| `belt` | – | The surface of a fixed thing runs, m/s in its own axes |

Keys of `effect` when it is a table: `name`, `pos` `[0, 0, 0]`, `rot` `[0, 0, 0]`, `scale` 1, `rate` 1 (factor for the number of particles, 0 = pause), `color` `[1, 1, 1, 1]`, `light` 1 (factor for its light) and `values` for a [shader of the game](shaders.md).

### `[[place]]`: many things, one line each

For anything that stands around more than twice. The table says what the things have in common, with the keys of `[[entity]]`, and every row places one of them:

```toml
[[place]]
model = "rock"
collider = { shape = "mesh" }
tags = ["rock"]
rows = """
-9.2 0 48.7  108
-7.6 0 13.3  96 0 4 1.2
 3.1 0.4 20  12          # beside the bridge
"""
```

| Key | Default | Meaning |
|---|---|---|
| `rows` | `""` | One thing per line, values separated by spaces. `#` starts a comment. |
| `columns` | `"x y z yaw pitch roll scale variation"` | What the values mean. `x y z` are required, with `ground = true` only `x z`. A row may leave out values at its end. |

Further columns are `model`, `scale_x`, `scale_y`, `scale_z`, `snow` and `glow`. With `model` one table holds different models: `columns = "model x y z yaw"` and `rock2 4 0 1 90`. What a row does not say comes from the table. In 2D, when the table has a `sprite` or a `body`, the columns are `"x y roll scale"` and only `x y` are required. `variation` is between 0 and 1, moves the colour a little and is 0.5 without it.

A row has no name and no character, use `[[entity]]` for those. Rows read more than ten times faster than entities: a hundred thousand of them take 0.05 s, and as long again to place.

### `[[prefab]]`: a group of things as one

`prefabs/<name>.toml` holds things around its own origin, written exactly as in a scene: entities with lights, fires and colliders, `[[place]]`, `[[light]]`, `[[decal]]`, `[[scatter]]`, `[[water]]`, `[[mist]]`, `[[indoor]]`, `[[joint]]`, `[[rope]]`, `[[cloth]]`, `[[volume]]`, `[[vehicle]]` and other prefabs. No `[[zone]]` and no table in single brackets: light and weather belong to the scene.

```toml
# prefabs/camp.toml
[[entity]]
name = "tent"
model = "tent"
collider = { shape = "mesh" }
[[entity]]
name = "lamp"
model = "lamp"
pos = [2, 0, 1]
light = { pos = [0, 1.4, 0], power = 8 }
```

```toml
# in a scene
[[prefab]]
prefab = "camp"
name = "east"
pos = [12, 0, -4]
rot = [90, 0, 0]
set.lamp.light.power = 3
without = ["tent"]
```

| Key | Default | Meaning |
|---|---|---|
| `prefab` | required | File in `prefabs/` |
| `name` | `""` | Name of this instance. Its things are then called `east/tent`, `east/lamp`. Without it they keep their names, which then need not be unique. |
| `pos`, `rot` | 0 | As for an entity |
| `scale` | 1.0 | One number, also scales lights' positions, water and scatter |
| `ground` | false | Count `pos.y` from the terrain below the origin, for everything in it together |
| `set.<thing>.<key>` | | Change a value of one thing in this instance only. Everything else follows the prefab. |
| `without` | `[]` | Leave out these things |
| `rows`, `columns` | | Instead of `pos`: one instance per line, as in [`[[place]]`](#place-many-things-one-line-each). With a `name` they are called `east1`, `east2`, … |

Things in nested prefabs are reached the same way: `set.house.set.oven.glow = 2`. Scripts place prefabs with [`world:spawn`](scripting.md#world). A prefab that only a script uses has to be listed under `preload`.

### `[[light]]`

A lamp with ray-traced shadows: ball, spot light, projector, glowing surface or rod. [Lights](lights.md) describes all kinds and keys. The most common ones:

| Key | Default | Meaning |
|---|---|---|
| `kind` | `"point"` | `"point"`, `"spot"`, `"rect"`, `"disc"` or `"tube"`, on entities also `"mesh"` |
| `pos` | `[0, 1, 0]` | |
| `dir` or `target` | down | Where it shines |
| `color` or `kelvin` | `[1, 0.45, 0.14]` | |
| `power` | 10 | |
| `radius` | 0.15 | Size of the light source in metres. Larger gives softer shadows. |
| `range` | 18 | Beyond this distance the light has no effect |
| `curve` | – | `"candle"`, `"torch"`, `"broken"`, `"pulse"`, `"beacon"` or points of your own |

### `[fire]`

A burning volume with its own light. A scene can have one `[fire]`. For more, give entities a `fire`.

| Key | Default | Meaning |
|---|---|---|
| `pos` | `[0, 0, 0]` | |
| `scale` | 1 | Size of the flame. At 1 it is about a metre high. |
| `wide`, `tall` | 1, 1 | Stretch it in breadth and height, on top of `scale` |
| `taper` | 0 | Shape: 1 = it runs into a point at the top |
| `lean` | `[0, 0]` | How far wind blows it to the side, in metres per metre of height, along x and z of the world. It keeps its length, so it gets lower, and its light goes along. In scripts `e.fire_lean` and `world.fire_lean` |
| `volume` | `""` | A recorded flame of your own, `volumes/<name>.vol`, see [below](#a-flame-of-your-own) |
| `tint` | `[1, 1, 1]` | White means natural flame colours. Anything else gives ghost fire in that colour. |
| `bright` | by `power` | Brightness of the flame itself. 0 = only light, which flickers in step with the `[fire]` of the scene. Without it a flame below `power = 6` burns dimmer. With it a bright flame can throw little light. |
| `power` | 14 | Light output, 0 = off, flame and all |
| `color` | by `tint` | Colour of the light |
| `light_at` | 0.42 | Height of the light above `pos`, times `scale` and `tall` |
| `range` | 24 | The light ends here, in metres |
| `fog` | 1 | How much the light shows in fog, 0 = not at all |
| `channels` | `[]` | Which things it lights, empty = everything, see [Channels](lights.md#channels) |

#### A flame of your own

The flame of the engine is a column. A fire that licks around logs, a wide bed of coals or a jet needs a recording of its own: a sequence of volumes from a fluid simulation, saved as `volumes/<name>.vol`. The file starts with `SKVL`, the length of a JSON text as a 32 bit number and that text, then the frames one after the other, plain or packed with zstd:

```json
{"size": [64, 120, 60], "frames": 64, "min": [-0.2, 0, -0.2], "max": [0.2, 0.77, 0.2], "fps": 30, "rise": 1.7, "kind": "gas"}
```

`size` counts the points in x, y and z, x runs fastest. `min` and `max` are the box in metres, measured from `pos`. `fps` is 24 if missing. `rise` is the mean speed of the hot parts in m/s: between two frames they move on instead of fading over, which keeps thin tongues sharp. The last frame has to lead into the first.

Every point has two bytes. With `kind = "smoke"`, the default, they are heat and soot. With `kind = "gas"` they are the square root of the unburnt gas and the heat. Such a flame glows only in the thin skin where gas meets air: seen from the side it is bright, seen from the front it is transparent, as real flames are. It suits fires near the camera. The example above takes 28 MB of graphics memory, one byte per point.

### `[[water]]`: rivers, lakes, waterfalls

```toml
[[water]]                      # a river: points on the surface in flow direction, [x, y, z, width]
name = "river"
path = [[0, 6, -40, 5], [1, 5.9, -20, 5], [1, 0.2, -18.5, 5], [3, 0, 0, 8], [6, -0.3, 40, 9]]
flow = 1.3

[[water]]                      # a lake: a level rectangle, the terrain cuts out the shore
pos = [0, 0, 60]
size = [46, 37]
```

| Key | Default | Meaning |
|---|---|---|
| `name` | `""` | |
| `path` | `[]` | River. Make it wider than the bed, the terrain cuts out the shore. Steep stretches turn into rapids and waterfalls by themselves. |
| `pos`, `size` | – | Lake: centre of the surface and full lengths in x and z. Used when there is no `path`. With `sea`, `size` may be missing: the water then reaches the horizon. |
| `flow` | 1.0 | Speed in m/s, faster where it is steep |
| `waves` | 0.4 | 0 = mirror, 0.4 = pond, 1 = wind on a lake, 2 = storm |
| `clear` | 4.0 | How far one can see into the water, in metres |
| `color` | `[0.035, 0.12, 0.10]` | Colour of deep water |
| `foam` | 1.0 | Foam at shores, in rapids, in falls and on breaking waves |
| `shader`, `values` | – | A [shader of the game](shaders.md#water) with a function `water` changes colour, foam and waves: lava, slime, cartoon water |
| `rain` | 0 | Rings of raindrops, 1 = cloudburst. Rain from the [weather](weather.md) makes rings by itself wherever no roof is above. |
| `sim` | – | The water level is computed, see [below](#water-that-rises-and-runs) |
| `swell` | – | Long waves, see [below](#swell-and-the-open-sea) |
| `sea` | – | Waves up to the horizon, made by the wind, see [below](#a-sea-made-by-the-wind) |
| `fill`, `springs` | `[]` | Only with `sim`, see below |
| `volume` | 0 | For a river: m³/s it takes from computed water at its first point and pours into computed water at its last |
| `far` | 0 | Further away from the camera than this many metres the water is not drawn, a river stretch by stretch. 0 = drawn at any distance. Choose a distance that fog or hills hide. |
| `top`, `bottom` | – | The water only exists between these heights. For waters above each other and under roofs. Things above `top` or below `bottom` are not in it. |

Water reflects and refracts with traced rays, throws moving light on its bed, and wets the ground at its edge. A river finds its own way around whatever stands in it. Within about 20 m of the view the engine computes the current on a grid of 8 cm cells: rays find stones, logs, statues and wading characters, water dams up in front of them, speeds up in the gaps, swirls behind them, and foam and droplets appear where it hits. Moving an entity is enough, there is nothing to bake.

Where a `path` drops by more than 1.5 m, the water becomes a waterfall. It is drawn as a volume that thins out and tears into strands on the way down. Rocks inside the fall split the curtain, spray flies off them, and the rock around it is wet. Put two or three stones at the lip and on ledges of the fall, and a [`[[mist]]`](#mist-spray-and-haze) of density 0.1 to 0.2 at its foot.

A river may be as long as the map: things swim and float on its whole length. How it wets its banks and flows around stones is only drawn in a square of 1200 m around the middle of all `[[water]]` of the scene, so split a large map into [zones](scene-format.md#zone-parts-of-a-large-world) or let a [landscape](land.md) carry the rivers, which moves that square along with the camera.

Characters who wade, footsteps and loose bodies make waves, and loose bodies float and drift with the current. Scripts use [`world:water` and `world:ripple`](scripting.md).

The waves of a river that ends in a lake look calmest if both have the same height where they meet. A row of stones on each step of a river hides the straight edge.

#### Water that rises and runs

```toml
[[water]]
name = "harbour"
pos = [0, 0, -3]               # y is the level the water starts at
size = [38, 90]
sim = { cell = 0.25 }
fill = [[0, 2.6, -30]]         # the canal behind the gate starts at 2.6
springs = [{ name = "canal", pos = [0, 1.6, -44], radius = 2.5, rate = 0 }]
```

With `sim`, the level is no longer a fixed height. The water runs over the terrain and around colliders, fills rooms through their openings, runs off and leaves the ground wet, and piles up into a wave when a gate opens. Nothing has to be marked: every fixed `collider` is a wall, a floor or a roof for it. Lift the collider of a gate from a script and water shoots out below it.

| Key of `sim` | Default | Meaning |
|---|---|---|
| `cell` | 0.25 | Edge of a cell in metres. Walls thinner than a cell still hold, openings should be three cells wide. |
| `size`, `center` | all of it | Compute only this part of the water. The rest is a calm level with its swell. |
| `edge` | `"wall"`, with `size` `"sea"` | `"wall"`: nothing leaves. `"open"`: water runs off over the edge. `"sea"`: the water outside continues, its level and swell come in and waves go out. |
| `rough` | 1.0 | Friction of the ground: 0 = glass, 1 = gravel, 3 = undergrowth |
| `reach` | 160 | Further away from the camera the water stands still |

`fill` lists points on the surface of rooms that start at another level than `pos`. Water spreads from each point as far as walls let it.

| Key of `springs` | Default | Meaning |
|---|---|---|
| `name` | `""` | For [`pool:spring`](scripting.md#water) |
| `pos`, `radius` | `[0, 0, 0]`, 0.5 | |
| `rate` | 0 | m³/s, negative = drain |
| `vel` | `[0, 0, 0]` | Velocity it comes in with |

The amount of water is exact: what is not poured in or drained stays. The result only depends on the scene and its scripts, so recordings and bots see the same water every time. A basin in which nothing moves costs no computing time. The time grows with the number of wet cells and with depth: 40 × 90 m at 0.25 m are 58,000 cells. Take 0.5 m for a coast.

Several waters can lie above each other. Give each a `top` or `bottom`, for example a flooded cellar with `top = -0.5` below a pond. Put `bottom` inside the floor that carries the water, not into the room below it. A cave under a lake needs its own `[[water]]`.

#### Swell and the open sea

```toml
[[water]]
name = "sea"
pos = [0, 0, 0]
size = [8000, 8000]
waves = 1.6
swell = { height = 1.8, length = 42, dir = 90, spread = 0.3 }
sim = { cell = 0.5, size = [140, 130], center = [0, 10] }
```

| Key of `swell` | Default | Meaning |
|---|---|---|
| `height` | 0 | From trough to crest in metres, mean of the higher waves. 0 = no swell |
| `length` | 40 | Length of the strongest waves in metres |
| `dir` | 0 | Where they run to, in degrees like `sun_angle`: 0 = +x, 90 = +z |
| `spread` | 0.35 | 0 = all in the same direction, 1 = criss-cross |

The swell never repeats and moves boats exactly as it looks. Where `sim` covers the shore, the waves become steeper in shallow water, break, run up the beach and flow back, and throw spray where they hit a rock. `waves` stays responsible for the small waves on top. A storm needs both: `waves = 2` and a swell of 3 m or more.

`swell` is a wave train of your choice, always the same. For a sea that grows with the wind and foams, take `sea`.

#### A sea made by the wind

```toml
height = "none"                # deep everywhere. Or a height map that lies below the water

[weather]
state = "windy"

[[water]]
name = "sea"
waves = 1
sea = {}
```

The wind of the [weather](weather.md) makes the waves, from hundreds of metres in length down to a few centimetres. 3 m/s make ripples and waves of a hand's breadth, 9 m/s almost 2 m with white crests, 20 m/s a storm of 6 m with foam all over. When the weather changes, the sea follows slowly. Without weather the `wind` of `[env]` counts, or the one written here:

| Key of `sea` | Default | Meaning |
|---|---|---|
| `wind` | from the weather | Wind in m/s that makes the waves |
| `dir` | from the weather | Where it blows to, in degrees like `sun_angle`: 0 = +x, 90 = +z |
| `fetch` | 200 | Kilometres of open water the wind has crossed: 5 = a bay with short, low waves, 200 = open sea |
| `delay` | 60 | Seconds until the sea has mostly followed a new wind |
| `sharp` | 0.85 | 0 = round hills, 1 = crests as pointed as they can be |

Boats, swimmers and loose bodies ride on exactly the waves you see: picture and game take them from the same list and the same clock. So does every player of a [network game](networking.md), as long as all of them have the same wind. Region weather begins with the camera, so write `wind` and `dir` where the sea has to be equal for everyone.

- Whitecaps appear where crests break, drift with the water and dissolve into lace. In more than 9 m/s the wind tears spray off them.
- Over shallow ground the waves lose height, break and foam, push water up the beach and leave it wet. For waves that also turn into bores and flow around rocks, put a [`sim`](#water-that-rises-and-runs) with `edge = "sea"` over the shore: the waves of the sea run into it.
- Boats leave a wake that lies on the sea for half a minute: churned water in the middle and the wedge of waves behind it.
- Low sun shines through the crests when you look against it.
- `waves` scales the fine ripples, `foam` the foam, `swell` adds a swell from a storm far away. [`pool:sea`](scripting.md#water) calls a storm from a script.

A scene has one sea state. Several waters may have `sea`, they all show the first one. Beyond the edge of a height map it is deep. The ground counts within 500 m of the camera, further out the sea is drawn as if it were deep. The cost does not depend on how far you see, see [performance](performance.md). `skald recipe sea` is a boat in rising wind, `skald recipe sea_beach` a beach.

#### Boats and things that float

A loose body (`mass`) floats by the shape of its collider: a flat box lies flat, a heavy one lies deeper, and one with more mass than the water it pushes aside sinks. Current and waves take it along.

`boat = { size = [5.2, 1.75, 0.8], mass = 380 }` turns an entity into a boat. It has a hull of its own, keeps water out, carries whoever stands on its `collider`, leaves a wake and is steered with [`e:sail`](scripting.md#water). The bow points to −z like everything else.

| Key | Default | Meaning |
|---|---|---|
| `size` | `[4, 1.4, 0.7]` | Length, width and height of the hull |
| `offset` | `[0, 0, 0]` | Middle of the hull from the origin of the model |
| `mass` | 250 | |
| `ballast` | 0.25 | How far the centre of mass is below the middle of the hull. Deeper lies calmer |
| `bow` | 2.2 | Shape of the ends: 1 = diamond, 2 = rowing boat, 6 = barge |
| `speed`, `accel` | 3.5, 1.2 | Top speed in m/s and acceleration in m/s² |
| `turn` | 40 | Degrees per second at full speed |
| `skim` | 0 | 0 = pushes through the water, 1 = a speedboat: with speed it lifts itself out, meets less drag and leans into bends. Without it a fast boat never gets near its `speed` |
| `wind` | 1 | How much the wind drives it, 0 = not at all, more for one with high walls or a cabin. From about 2 m/s on, so a breeze leaves it where it is and a storm carries off whatever is not [tied up](scripting.md#water) |

The `collider` of a boat is its deck, not its hull: a flat box or a `mesh` where people stand.

### `[[mist]]`: spray and haze

A body of fog, lit by the sun and every lamp, with shadows. A picture shows up to 32 at once. If there are more, these are the 32 nearest to the camera: the nearest 24 at full strength, the others the thinner the further away they are, so that none appears or vanishes at once while the camera moves.

| Key | Default | Meaning |
|---|---|---|
| `shape` | `"ellipsoid"` | `"ellipsoid"`, `"box"`, `"cylinder"` (upright) or `"cone"` (tip at the top) |
| `pos` | `[0, 0, 0]` | Its centre |
| `rot` | `[0, 0, 0]` | Yaw, pitch, roll |
| `size` | `[5, 5, 5]` | Half extents |
| `density` | 0.15 | In the middle. 0.01 = haze over a river or in a hall, 0.1 = veil, 0.3 = spray of a waterfall |
| `soft` | 0.35 | Width of the soft edge, 1 = up to the middle. An ellipsoid always fades up to the middle. |
| `clumps` | 1 | 0 = even, 1 = drifting wisps |
| `rise` | 0.2 | Speed at which it drifts upwards, in m/s |
| `color` | `[1, 1, 1]` | |
| `dust` | 0 | Motes that light up in beams, 1 = many |

#### Mist from a script

An entity can carry a mist, with the same keys. `pos` and `rot` are measured from the entity, `size` stays in metres whatever its `scale` is. It moves, turns, hides and goes with the entity:

```lua
local puff = world:spawn{ pos = v3(0, 1, 0), mist = { size = v3(3, 1, 3), density = 0.2 } }
go(function()
    for k = 1, 40 do
        wait(0.1)
        puff.pos += v3(0, 0.05, 0)
        puff:mist{ density = 0.2 * (1 - k / 40) }
    end
    puff:remove()
end)
```

`e:mist{ … }` changes some keys, or gives a mist to an entity without one. `e:mist()` returns all keys, `e:mist(false)` takes it away. With `density` and `dust` at 0 it costs nothing and takes none of the 32 places. Let a new one begin thin: with more than 32 in the scene it takes the place of another at once.

- In the file of a scene or a prefab, mist is always a row `[[mist]]` of its own.
- A saved game keeps the mist of an entity that it keeps. In a [network game](networking.md) guests see the mist an entity was spawned with. What `e:mist` changes later stays on the computer that called it, so call it on each of them.
- Many small things such as sparks, smoke and spray that fly on their own belong into an [effect](effects.md).

### `[[decal]]`: blood, moss, cracks, runes

Lays a material onto whatever is at a place. All keys are on the page [Glass, veils and decals](transparency.md#decal).

### `[[indoor]]`: houses and caves

A box the light of the sky does not enter by itself. Inside it only counts what rays find through doors, windows and holes, for surfaces, fog, water and particles. Put one around every house you can enter and around every cave, so that its walls lie inside the box.

| Key | Default | Meaning |
|---|---|---|
| `pos` | `[0, 0, 0]` | Centre |
| `size` | `[10, 10, 10]` | Full edge lengths |
| `turn` | 0 | Turned around the vertical axis, in degrees |
| `amount` | 1 | 0 = as if outdoors |
| `fade` | 0.2 | The box begins softly over this many metres, measured inwards. Several metres suit the mouth of a cave. |

```toml
[[indoor]]                  # a tunnel that starts behind a waterfall
pos = [-18, 4, -80]
size = [50, 24, 62]
fade = 4
```

### `[sound]`: what is heard

Reverberation from the geometry, sources, ambience and doors: see [Sound](sound.md#sound-in-a-scene).

### `[[scatter]]`: many copies

Places models at random on the terrain or on other things. The same seed always gives the same result.

Without `collide` the copies are not entities: they cost no time on the processor, a scene can have a million of them, and `world:all` does not find them (`world:copies` counts them). With `collide` every copy is an entity with a body, and a tree never becomes a [picture](land.md#distant-trees) in the distance.

| Key | Default | Meaning |
|---|---|---|
| `models` | `[]` | One is picked per copy |
| `count` | 0 | Target number. After 30 tries per copy the engine stops, so tight rules can give fewer. |
| `seed` | 1 | |
| `center` | `[0, 0]` | x, z |
| `radius` | `[0, 10]` | Inner and outer radius of the ring that is filled. With `along`: smallest and largest distance from the line. |
| `along` | `[]` | Spread along a line instead of around `center`: `[[x, z], …]`, such as the course of a river |
| `areas` | `[]` | Outlines that are filled instead: `[[[x, z], [x, z], [x, z]], …]`, such as fields, vineyards and beds. `center` and `radius` then do not count. With `along`, `on`, `road` or `verge`: only what lies inside them grows. |
| `row` | 0 | In `areas`: plant in rows this many metres apart, along the longest side of each outline. `spacing` is then the distance within a row. 0 = at random |
| `margin` | 0 | In `areas`: only this close to the edge, in metres, for hedges and the last stalks around a field. 0 = everywhere |
| `road` | `[0, 0]` | Spread beside the [track](racing.md) of the scene: smallest and largest distance in metres from the edge of its verge and run-off. Nothing that is scattered ever stands on a track, with or without this key. A track knows its surroundings as far as its `blend` reaches, 20 m, and up to about 20 m more in places: a larger second number finds nothing there and only costs time. For fields farther away write `areas` and `road = [11, 0]`, which spreads in the areas and still keeps 11 m from the track. |
| `verge` | `[0, 0]` | Spread on the verge of the track: smallest and largest distance in metres from the asphalt, for grass that grows up to the road. Kerbs and run-off stay free. |
| `on` | `[]` | Grow on the surface of these entities instead of the terrain: names, tags or models. `radius` then only counts if `center` is set. `max_slope` and `align` refer to that surface. |
| `scale` | `[0.8, 1.2]` | Range. Small copies are more frequent than large ones. |
| `sink` | 0 | How far copies sink into the ground, in metres at scale 1 |
| `align` | 0.5 | 0 = upright, 1 = perpendicular to the slope |
| `tilt` | 5 | Random lean in degrees |
| `avoid` | `[]` | Circles to keep free: `[[x, z, radius], …]` |
| `path` | `[]` | A route to keep free: `[[x, z], …]` |
| `paths` | `[]` | Several such routes |
| `path_width` | 0 | Distance kept from `path` and `paths` on each side |
| `height` | `[-1e9, 1e9]` | Only where the terrain lies between these heights |
| `spacing` | 0 | Minimum distance between copies at scale 1 |
| `clump` | 0 | 0 = even, 1 = only in groups |
| `max_slope` | 90 | Steepest slope in degrees |
| `snow` | −1 | As for entities. A value of 0 or more varies from copy to copy, between 0.55 and 1.15 times the value. |
| `wind` | false | |
| `collide` | 0 | Collision radius at scale 1, 0 = none. The collider is an upright capsule. |
| `rt` | true | Visible to rays. Turn it off for grass and small debris. |
| `rt_detail` | 1 | How fine the mesh for rays is, as for [entities](#entity-a-thing). 0.05 to 0.1 is enough for trees. |
| `far` | 0 | The copies thin out up to this distance in metres, beyond it there are none. 0 = no limit |

```toml
[[scatter]]
models = ["pine0", "pine1"]
count = 300
radius = [20, 74]
spacing = 2.2
clump = 0.4
avoid = [[0, 0, 15]]
path = [[0, 12], [3, 30]]
path_width = 2.5
max_slope = 48
sink = 0.1
align = 0.3
wind = true
collide = 0.3

[[scatter]]              # a vineyard: rows 1.8 m apart, a vine every 1.2 m
models = ["vine"]
count = 5000
areas = [[[20, 10], [80, 14], [78, 50], [18, 44]]]
row = 1.8
spacing = 1.2
scale = [0.9, 1.1]
```

### `[nav]`: ways for characters

Gives the scene a navigation mesh, so that characters find their way with `e:go_to`. An empty table is enough, in a large landscape take [`around`](ai.md#a-mesh-that-travels). Sizes, doors, costs, ladders and places to sit are in [Characters that think](ai.md#nav-in-the-scene-file).

### `[[accept]]`: a finding that is meant to be

[`skald inspect`](seeing.md#skald-inspect) no longer reports what is listed here. The game itself ignores it.

| Key | Default | Meaning |
|---|---|---|
| `kind` | required | Kind of finding, for example `floats`. `skald inspect --only list` shows all |
| `thing` | `""` | Name or model, `*` at the end stands for any rest. Empty: the picture as a whole |
| `reason` | required | Why it is right |

### `[[zone]]`: parts of a large world

A world that is too large for one scene is a main scene with zones. Each zone is a scene file of its own. It is built in the background when the camera comes near, and it leaves again when the camera is far away. Nothing stops for it.

```toml
height = ""                     # the ground comes from the zones

[[zone]]
scene = "village"               # scenes/village.toml
pos = [480, 0, -240]            # its origin goes here
size = [240, 240]               # edges in x and z, around pos
near = 200
stand_in = "village_far"        # coarse model for the distance
```

| Key | Default | Meaning |
|---|---|---|
| `scene` | required | A file in `scenes/`, also [in a folder](#scenes-in-folders). The same file may be used by several zones if nothing in it has a name. |
| `pos` | `[0, 0, 0]` | |
| `size` | required | |
| `near` | 150 | The zone comes when the camera is closer to its edge than this, in metres. It goes at 1.2 times the distance plus 20 m. |
| `stand_in` | `""` | A model that stands at `pos` while the zone is away, without shadow. Include it in the rough shape of the ground. `"auto"`: the engine makes it from the zone itself, see below |

A zone brings its entities, scatter, lights, fire, water, mist and height map. Of its `env` only `indoor` applies. The rest of it, `camera` and `script` count only when it is started as a scene of its own, for example with `skald dev --headless --scene village` while you build it. It does not need a script. A zone without `height` stands on the ground of the main scene. Where height maps overlap, the one of the later zone counts. Names have to be unique in the whole world, and a zone cannot contain zones.

A zone comes back as its file describes it. With [`remember = "zones"`](saving.md) it comes back the way it was left. Without it, what the player changed there belongs in [`store`](scripting.md#store): react to the event [`zone`](scripting.md#events) and put it in order.

`stand_in = "auto"` saves you the model for the distance. The engine takes the zone with its models and materials, makes a mesh of at most 30,000 triangles out of it that differs by about one pixel at the distance `near`, and shows it while the zone is away. The first start with it takes longer. After that dev mode makes a new one beside the running game when the zone has changed, and shows the old one until the next start. `skald build` puts it into the finished game. It works in 3D only.

- A zone needs two and a half seconds to appear. Choose `near` larger than the way a character can run in that time.
- On a [landscape](land.md) plants make room for the houses of a zone when it comes, and are back when it has gone.
- After a cut, or when the camera jumps more than 25 m, everything near is there at once. The picture waits if it has to.
- Zones around the camera of the scene file exist before the script starts, so `world:find` works at the top of the script. All others only after their event.
- Use [`load = "scene"`](#gametoml). With `"all"`, models and textures of every zone are in memory from the start.
- Keep the world within about 4 km of the origin. Beyond that, positions get coarse.

## Materials

`materials.toml` has one table per material name. A game with many materials can spread them over more files in the folder `materials/`, for example `materials/cave.toml`. All of them count as one list, so every name may exist only once. Meshes refer to materials by name. Changes appear in dev mode without a restart.

```toml
[gold]
a = { set = "gold", size = 0.09 }
b = { set = "enamel", size = 0.06 }
blend = 8.0
snow = 0.0
```

| Key | Default | Meaning |
|---|---|---|
| `a` | rock | Base layer |
| `b` | – | Second layer, where the mesh's alpha colour asks for it. On terrain: the ground under the snow, controlled by green. |
| `c` | – | On terrain: rock that appears by itself on steep slopes, with snow on its ledges. On anything else: fine structure that is added closer than 38 m and a second time, much finer, closer than 9 m, so that large scanned models stay sharp. Only its light and dark and its relief are used, the colour stays that of `a`. Choose a stone with cracks and pits. |
| `blend` | 3.0 | Sharpness of the edge between `a` and `b`. The edge follows the height of the textures. |
| `emissive` | `[0, 0, 0]` | Emitted light, multiplied by the entity's `glow` |
| `glow_mask` | 0 | 1 = glow only where the texture mask allows it, −1 = by the random value in the vertex colours |
| `sss` | 0 | How far light enters the surface: snow, ice, skin, wax. With `cutout` how much light [shines through the leaf](materials.md#light-through-leaves): 0 none, 0.6 an ordinary leaf, 1 a thin one |
| `sparkle` | 0 | Ice crystals that flash from single angles |
| `pane` | 0 | 0–1: a cloudy pane, for example frosted glass, oiled paper or thin cloth. You cannot see through it, but this share of the light on the other side arrives scattered. Such a window lights the room behind it like a large lamp. The pane may be up to 40 cm thick. |
| `snow` | 1 | How readily snow stays, 0 or less = never |
| `rain` | 1 | 0–1: how much rain and puddles change its look. 0 = it stays as it is, for a surface that is already painted wet. See [what gets wet](weather.md#what-gets-wet-and-white). Not on the ground of a [land](land.md) |
| `cracks` | 1 | 0–1: on a road, how clearly the tar over its cracks shows, lines of 5 to 8 cm. 0 = none. Only with `special = "road"` and a layer `b` |
| `evergreen` | false | Leaves that keep their colour in [autumn](weather.md#weather) |
| `two_sided` | false | For thin sheets such as leaves and flags |
| `cutout` | false | The picture `<set>_alpha.png` cuts out the shape, white stays and black is a hole: leaves, grass, ferns, wire mesh. With `sss` light shines through. `skald import` sets it. |
| `keep_normals` | false | For grass and other cards whose normals were made by hand, for example all pointing up: they are not turned on the side seen from behind, so both sides get the same light. With `cutout` or `two_sided`, see [Cards whose normals point up](materials.md#cards-whose-normals-point-up) |
| `sticker` | false | A thin part that lies close above another surface: a badge, a strip, a seam. It stays in front of what is behind it and does not get lost far away, see [Parts close above a surface](materials.md#parts-close-above-a-surface) |
| `mirror_reach` | 0 | How far a sharp mirror sees, in metres up to 20000, for example 1000 for the mirror of a car. 0 = as far as the setting for reflections says, 40 to 160 m, and with less detail. See [Mirrors that see far](materials.md#mirrors-that-see-far) |
| `cloth` | false | Soft sheen at grazing angles |
| `fabric` | – | Values of [fabric](materials.md#fabric): threads, fuzz, hanging folds. Includes `cloth`, needs no textures |
| `burns` | – | Values of [fire](materials.md#fire): it catches fire, passes it on and turns black. `burns = {}` = like wood |
| `fur` | false | Hair: highlights along the strands, light from behind, wind. See [Fur](beasts.md#fur). |
| `groom` | – | Lets single hairs grow on the skin of figures: coat, head, beard, stubble. See [Hair and fur](hair.md) |
| `skin` | – | Pores, fine lines, uneven blood and sweat, with `special = "skin"`. See [Skin](faces.md#skin) |
| `grain` | false | Wood grain runs along each beam. Needs a direction in the UVs, which `art/woodgrain.py` computes. |
| `metres` | false | The surface keeps its size in metres on a thing that is made longer, wider or higher with `scale`: a wall of ten metres has more bricks, not longer ones. New materials from stock, from [Poly Haven](free-assets.md) and of the [simple shapes](editor.md#simple-shapes) have it. It does nothing where the surface uses the UVs of the model, and for figures |
| `wear` | automatic | 0–1: dirt in corners, water streaks, rubbed edges, stains. On `terrain`, where it is 1 if not set: patches of old snow, ridges of hard crust and glazed ice, or old and fresh earth. 0 = everywhere the same |
| `folds` | automatic | Wrinkles in cloth, 0 = none |
| `moss` | 0 | 0–1: moss in joints and on ledges, and lichen on open stone. On terrain it grows on the rock. Its texture comes with the engine. Visible up to about 160 m. |
| `layers` | – | Up to eight further layers with conditions, see [Surfaces with history](materials.md#layers) |
| `vary` | 0.2 | 0–1: how much things made of this material differ in brightness, above 0.2 also in warmth |
| `contact` | automatic | 0–1: how much ground, dirt and damp climb up on it with [`[env.contact]`](materials.md#contact-with-the-ground) |
| `glass`, `veil`, `decal` | – | Glass and liquids, ghosts and smoke, blood and moss: [Glass, veils and decals](transparency.md) |
| `paint` | – | Values of [car paint](materials.md#car-paint), switches it on |
| `special` | `""` | `terrain`, `mountain`, `road`, `runes`, `gem`, `ember`, `skin`, `eye`, `hair`, `teeth` or `paint` |
| `shader`, `values`, `reach` | | A [shader of the game](shaders.md), its values, and how far it may move points |
| `shader_paints` | false | The shader [paints the whole surface](shaders.md#a-shader-that-paints-the-whole-surface) itself, `a` only gives the edge of `cutout` and the `relief`. For shaders that read their own pictures: colour, normal and roughness of `a` are then not read as well, and the smallest program draws the surface. Worth it if the material needs a shader anyway, [with numbers](shaders.md#a-shader-that-paints-the-whole-surface) |

If `wear` is not set, it is 0.6 for ordinary surfaces and 0 for materials that glow, use UVs or have `sss`, `pane` or a `shader`. Cloth, `fabric`, `cutout`, `fur`, `groom`, `paint` and materials with a `special` other than `terrain` never wear, whatever `wear` says. If `folds` is not set, it is 1 for `cloth = true` without `fabric` and 0 otherwise.

| `special` | Effect |
|---|---|
| `terrain` | Ground with fresh snow, packed snow, a ground layer and rock on steep slopes. For footprints that press the ground down, the first material of the mesh must also be called `terrain`. |
| `mountain` | Large rock faces. From less than 900 m the rock appears a second time at a smaller scale, with ribs and blocks that break through the snow, so a mountain keeps its detail when the camera comes close. |
| `runes` | Engraved blade. Layer `b` holds the engraving mask, `glow` lets light run along it. |
| `gem` | Refracting stone with inner light |
| `ember` | Glowing cracks that move slowly |
| `road` | A race track: layer `b` is the rubber that tyres leave on it while the game runs. With a `shader` it may be missing, [the shader gets the marks](shaders.md#on-a-race-track). `cracks` makes the tar over its cracks quieter. See [Racing](racing.md) |
| `skin`, `eye`, `hair`, `teeth` | See [Faces](faces.md#materials) |
| `paint` | Lacquered metal: soft base coat with flakes below a mirroring clear coat, see [Car paint](materials.md#car-paint) |

### Layers

| Key | Default | Meaning |
|---|---|---|
| `set` | `"rock"` | Texture set, `textures/<set>_*.png`. `""` = no textures: a smooth surface of `tint`, `rough` and `metal` alone, for mirrors, chrome and plain plastic |
| `size` | 1.0 | Edge length of one tile in metres |
| `tint` | `[1, 1, 1]` | Multiplies the colour |
| `rough` | 1 | Multiplies the roughness |
| `metal` | 1 | Multiplies the metalness of the texture. Stone, wood and cloth have none, so 1 does not turn them into metal: use a metal texture or `set = ""` |
| `bump` | 1 | Strength of the normal map |
| `bump_far` | 0 | Distance in metres at which `bump` has faded out completely; it begins to fade at a quarter of that. 0 = never. Snow and sand shape themselves in the mesh from afar: ripples of a texture on a distant slope look like combed streaks |
| `depth` | 0 | Visible depth in metres: joints and pits shift against the top as you pass (parallax). The outline stays flat. On terrain, with `uv` and without, not on figures without `uv`. Brick 0.02, rubble 0.05. Fades out between 5 and 14 m. Without `uv` the [larger pass](materials.md#layers) runs. |
| `relief` | 0 | Height in metres by which the surface stands out of the mesh, taken from `<set>_height.png`: real geometry near the camera, with real outlines. At most 0.5. Not for figures, for `cutout` or together with `grain`. Needs smooth normals: at hard edges and texture seams the surface stays where it is. Replaces `depth` where it is visible. Cards without mesh shaders show it as `depth`. |
| `uv` | false | Use the UVs of the mesh |
| `detail` | 1 | Fine structure close up and large blotches from afar. Only without `uv`. On the grounds of a land it is the fine structure up to 24 m away, and only on or off: 0 leaves it out, which saves time where a shader of the game draws the ground anyway |
| `hex` | automatic | [Pattern without repetition](materials.md#patterns-that-do-not-repeat): 1 turned and shifted, 0 only shifted, −1 off. Automatic: 1 on terrain and the grounds of a land, otherwise −1. Not with `uv` |

Without `uv` a layer is projected from the two axes that face the surface best. Models then need no UVs and show no seams. On walls the top of the picture points up, so bricks lie level on every side; on floors it points along −z.

Tone and contrast are not material properties. They belong to the scene: `env.contrast`, `env.saturation`, `env.lift`.

The sets `snow_fresh` and `snow_packed` are always loaded because the engine uses them for every snow surface. If neither the game nor `cache/art` has them, the engine generates them. The texture files are described in [Architecture](architecture.md#textures-png-to-skt).

## Characters

`characters/<name>.toml` turns a skinned model into something that walks, fights or flies. The smallest file has three lines. Walking and running are then worked out from the speed:

```toml
# characters/guard.toml
model = "wanderer"
radius = 0.3
height = 1.8
```

| Key | Default | Meaning |
|---|---|---|
| `model` | required | |
| `anims` | `""` | `anims/<name>.toml` |
| `idle` | `""` | Clip for the resting pose |
| `moves` | – | `moves/<name>.toml`: walk and run with [recorded motion](moves.md) instead of the built-in gait |
| `face` | – | `faces/<name>.toml`, see [Faces](faces.md#a-face-of-its-own). A model with morph targets has a face without it. |
| `scale` | 1 | |
| `radius` | required | Radius of the collision capsule |
| `height` | required | Height of the collision capsule |
| `weight` | 80 | Who pushes whom when two characters touch |
| `push` | 450 | How hard it leans against loose things, in newtons |
| `accel` | 16 | How fast the wanted velocity is reached, in m/s² |
| `gap` | 0.15 | Distance that lunges keep to the opponent |
| `step` | 0.35 | Highest step it walks up, in metres at scale 1. At most 40 % of `height`. See [What characters walk on](#what-characters-walk-on) |
| `slope` | 50 | Steepest ground it can stand on, in degrees (0 to 89). Steeper faces are walls, and it slides down on them. |
| `print` | `[0.15, 0.062, 0.05]` | Footprint in snow: length, width, depth. `[0, 0, 0]` means no footprints, for firm ground. A print shades itself: its walls keep off sky and low sun. |
| `hurt` | `[]` | Hittable capsules: `[["hips", "chest", 0.20], …]`, two bones and a radius. A name behind it is what a script gets as the part that was hit; without one, the second bone decides |
| `body` | – | Name of a bone chain. Makes the character a free-body creature, see below. |
| `hair` | `[]` | Bone chains that trail behind a creature or an animal by themselves |
| `breath` | 1 | How deeply it gasps after running, and bends over when it then stands still. 0 = does not breathe: machines, statues, the dead. `e.effort` reads and sets how much it is out of breath |
| `detail` | 1 | 2 = keeps its [full pose](moves.md#many-characters) twice as far from the camera |

`[key_light]` gives the character light like on a film set, which only it can see: [Light that follows a figure](picture.md#key_light-light-that-follows-a-figure).

`[cloth.<name>]` says how a cape, a skirt or hair made of bones falls: [Capes, coats and hair](moves.md#capes-coats-and-hair).

`[spring.<name>]`: bones that swing after the body, such as strands of hair, pouches, tails, ears and straps. Any skeleton can have them, see [Characters of your own](own-characters.md#hair-pouches-and-tails).

| Key | Default | Meaning |
|---|---|---|
| `bones` | required | Names of bones, with `*` for any characters: `["x_hair*"]`. Everything that hangs on these bones swings too |
| `stiff` | 0.5 | How strongly it wants back into its shape: 0 = a loose rope, 1 = a springy wire |
| `damping` | 0.35 | How soon it stops swinging |
| `gravity` | 1 | How much it hangs down when the body bends. At rest it hangs as it was modelled |
| `air` | 0.5 | How much wind and headwind it catches |
| `follow` | 0.3 | Share of the movement of the body that takes it along at once. 1 = swings only when the body turns |
| `thick` | 0.015 | Distance to the body in metres |
| `limit` | 70 | No bone bends further than this many degrees out of its shape |

`[life]` is what no recording knows about, for people with and without [`moves`](moves.md#weight-gaze-and-wounds). 1 is like a human being, 0 switches it off:

| Key | Default | Meaning |
|---|---|---|
| `weight` | 1 | Starting, braking and turning go into the knees and swing out in the trunk. Without `moves` also the legs and arms of a jump or a fall, and the landing |
| `lead` | 1 | Head and chest turn before the legs do |
| `worn` | 1 | How much of [`e:strain`](scripting.md#characters) and of being out of breath one sees |
| `uneven` | 1 | On rough ground: feet higher, eyes down, arms out, shorter steps |

`[smash]` with `blow` and `run` lets it [break things](physics.md#characters-that-break-things) with its attacks and its weight.

`[hit]` says how a person reacts to [`e:hit`](physics.md#hits), `[ragdoll]` how somebody [falls and gets up](physics.md#ragdolls).

`[act.<name>]` lists the clips from which [`e:act`](motion.md#which-recording-fits) chooses, with the keys `clips`, `mirror`, `swing` and `fade`.

`[beast]` makes it an animal that walks on two, four or more legs, `[beast.wings]` lets it fly, `[beast.seat]` lets somebody ride it. All keys: [Animals](beasts.md).

`[weapon]`

| Key | Default | Meaning |
|---|---|---|
| `model` | `""` | Empty means the character starts unarmed and a script attaches a weapon later |
| `offset`, `rot`, `scale` | 0, 0, 1 | Position in the hand |
| `second` | 0.115 | Where the left hand grips when a pose sets `two = 1`: metres along the weapon behind the right hand |
| `fist` | measured | How far the fingers close around the grip: 0.35 = loose, 1 = a fist. Without it they lie around the grip of the model, however thick it is. Only for hands with single finger bones |
| `sheath` | – | Bone of the figure that is the scabbard. [Recordings](motion.md#a-weapon-that-moves-in-the-hand) can move it |
| `sling` | – | Bone of the loops the scabbard hangs in. They follow it while it is on the body and stay behind when a hand takes it |
| `blade` | required | `[from, to, radius]`: the part that hits, along the weapon, in metres |

The weapon becomes its own entity called `<name>_weapon`.

### Humanoid skeleton

Without `body` and `[beast]` the engine expects a human skeleton with these bone names:

`hips`, `spine`, `chest`, `neck`, `head`, and on both sides (`_l`, `_r`) `clav`, `arm`, `fore`, `hand`, `leg`, `shin`, `foot`. Optional are `fingers_l/r` and `toe_l/r`. More bones may hang on them: single fingers, more vertebrae and twist bones [move by themselves](own-characters.md#more-bones-than-needed).

Cloth is a grid of bones called `<sheet>_<column>_<row>`, starting at `_0_0`. The sheet hangs from the parent of its first bone. A sheet whose name starts with `skirt` is closed to a ring.

### Free-body creatures

Dragons, snakes and fish set `body` to the name of their spine chain, from neck to tail. Chains are numbered `spine_0, spine_1, …` or `spine_00, spine_01, …`. The creature has no walking, no arms and no legs in the engine's sense. A script gives it a line to follow, and all bones of the chain are placed along it:

```toml
model = "serpent"
body = "spine"
hair = ["whisker_l", "whisker_r", "plume"]
radius = 1.5
height = 2.8
```

If the model has recorded motions, `anims` works here too. Its clips can only be recordings, `idle` names the one between the others, and `e:play("roar")` and `e:base("fly")` play them:

```toml
# anims/serpent.toml
[fly]
motion = "serpent/fly"
loop = true
```

Without a line the creature stays where its position is, and a clip that is not a loop takes it along. With a line the spine follows the line, and the recording moves everything else.

`e:body(points)` sets the line and `e:turn(bone, …)` moves single bones such as the jaw. The module [`skald/creature`](scripting.md#skaldcreature) does both for you along a flight path. An example with fins is `sky_flight` in the game `lab`, `skald recipe creature.fly` finds it.

`[seat]` lets somebody ride on it, with [`skald/mount`](riding.md#flying):

```toml
[seat]
bone = "spine_03"           # a bone of the chain, behind the head
at = [0, 0.9, 0]            # where the rider sits, from that bone, in metres at scale 1
stirrup = [0.36, 0.72]      # distance of the feet to the side, depth below the seat
```

## `pictures.toml`

Fixed views for `skald compare`. See [Testing](testing.md#comparing-pictures).

| Key | Default | Meaning |
|---|---|---|
| `name` | required | File name of the reference in `pictures/` |
| `scene` | required | |
| `at` | 0 | Seconds to simulate first |
| `eval` | `""` | Luau to run before the picture |
| `cam`, `target`, `fov` | – | View. Without them the game's own camera is used. |
| `limit` | 2.0 | On so many percent of the picture a difference may be visible |
| `flip` | 0.1 | Largest mean [FLIP](seeing.md#comparing-pictures-as-the-eye-does) value |
| `max_ms` | 0 | Allowed GPU time, 0 = not checked |
| `ui` | false | Include the interface |

## A place as a real game writes it

A camp that appears twice, trees around it, a gate that opens with a key, and a cave with its own light. The big file stays short because everything that repeats stands elsewhere.

```toml
# scenes/valley.toml
height = "terrain.hgt"
preload = ["wolf"]             # only the script brings it in
[env]
sun_height = 30
sun_strength = 7
moon = false
fog = 0.008
[camera]
pos = [0, 1.8, 12]
target = [0, 1.5, 0]
[nav]
around = 80

[[prefab]]
prefab = "camp"
name = "camp"
ground = true
rows = """
 14 0  -8   30
-22 0 -41  200
"""
[[scatter]]
models = ["tree0", "tree1"]
count = 400
radius = [18, 90]
spacing = 2.5
max_slope = 35
avoid = [[14, -8, 7], [-22, -41, 7]]
wind = true
collide = 0.3

[[entity]]
name = "gate"
model = "gate"
ground = true
pos = [0, 0, -30]
collider = { shape = "mesh" }
parts.door = { move = [0, 3, 0], use = "Open", key = "iron_key" }   # the item from items.toml

[[indoor]]                     # the cave behind the gate
pos = [0, 2, -52]
size = [16, 9, 40]
fade = 5
[[mood]]
mood = "cave"                  # moods/cave.toml
pos = [0, 2, -52]
size = [14, 9, 36]
```

The two camps are called `camp1` and `camp2`, so a script finds the lamp of the first one as `camp1/lamp`. The trees keep clear of both because `avoid` names the same places.

## How to check it

```sh
skald check                    # reads every file, runs every scene for 3 seconds, needs no graphics card
skald describe                 # what stands where, in words
skald inspect                  # what floats, is stuck or flickers, with a fix
skald scene list tag:rock      # things of the scene with file and line
```

## When something is wrong

| Message or symptom | Why | What to do |
|---|---|---|
| `'fogg' does not exist. Allowed: env, sky, …` with file and line | A table or a key at the top that the engine does not know | The message lists all of them |
| `'height' does not exist` in a file of the folder, or `belongs into scenes/x.toml` | Keys above the first table and tables in single brackets only count in the main file | Move it there |
| A key has no effect, or a table reports an unknown key you meant for the scene | It stands below a `[table]` and belongs to that table | Move it above the first one |
| `write [[light]] with two brackets, there can be several` | `[light]` | Two brackets |
| `an [[entity]] needs model, character, car, …` | An entity with only a position | Give it a `name` if it only marks a place |
| `the name 'gate' is used twice, the first time in …` | Names are unique in the scene with all its files and zones | Rename one, or leave the name out |
| `line 11: 'x' is not a number (column y)` | A row of a `[[place]]` | The line is that of the file. Rows are `x y z yaw …`, separated by spaces |
| `line 10: a row needs at least 3 values, this one has 2` | `y` is missing | Write it, or set `ground = true` |
| `'tent' does not exist in prefabs/camp.toml. Named there: …` | `set.tent` or `without` names a thing that has no such `name` | Take a name from the list |
| `the prefab contains itself` | Two prefabs place each other | Take one of them out |
| `[[water]] no. 1 is a sea on flat ground at height 0` | A `sea` needs depth | `height = "none"`, or a height map below the water |
| A character stands above the floor or sinks in | Its feet stand on the collider, not on the model | `shape = "mesh"`, or a box of the right size. `skald eval "world.show_physics = true"` draws the colliders |
| Someone walks through a wall | No `collider`, or `mass` above 0 and pushed aside | Give it one |
| Everything is dark blue | The defaults of `[env]` are a night | Set the sun as in [The smallest scene](#the-smallest-scene) |
| Fewer copies than `count` | `spacing`, `avoid` or `max_slope` leave no room | Widen `radius`, or ask for fewer |

## What it costs

| | |
|---|---|
| A thing that stands still | Memory and one entry for the rays. Use `[[place]]` or `[[scatter]]` for hundreds |
| `[[scatter]]` without `collide` | No time on the processor, however many |
| `[[light]]` | See [the cost of lights](lights.md#cost) |
| `[[water]]` with `sim` | Grows with the number of wet cells. Calm water costs nothing |
| `[nav]` | See [the cost of characters](ai.md#cost). Without the table there is no mesh |
| `[[zone]]` | Only what is near is in the world. Without zones everything is, all the time |

[Performance](performance.md) tells how to measure a scene and how to give it limits.
