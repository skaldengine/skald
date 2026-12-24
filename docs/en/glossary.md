# Glossary

Every word that Skald or its documentation uses in a sense of its own, in one or two sentences, with the page that explains it in full. Words that mean the same here as everywhere, such as *texture* or *frame rate*, are only listed where Skald does something special with them.

A few names in the files are German. They have [a table of their own](#german-names) at the end. If you come from another engine, look into [Coming from Unity](from-unity.md), [from Unreal](from-unreal.md) or [from Godot](from-godot.md): those pages begin with your word and give the one used here.

`skald docs WORD` searches all pages from the terminal.

## A

| Word | Meaning |
|---|---|
| **Ability** | Something a character can do besides walking and striking, written in `abilities/<name>.toml`: what it costs, how long it takes, what it does. See [Abilities](abilities.md) |
| **Accept** | `[[accept]]` in a scene marks a finding of `skald inspect` as intended, so that it is not reported again. The playtest has [the same](playtest.md#accepted-findings). See [scene format](scene-format.md#accept-a-finding-that-is-meant-to-be) |
| **Action** | A name for what the player wants, such as `jump`. Keys and buttons belong to actions, scripts and bots only know the action. See [`input.toml`](settings.md#keys-inputtoml) |
| **Agent** | 1. A coding agent, a program that writes the game with you: [Working with an agent](agents.md). 2. `[[nav.agent]]`, a size of body for which ways are computed: [AI](ai.md#navagent-sizes) |
| **Archetype** | A ready kind of mind, such as archer or boss, that a file in `minds/` takes as its base with `like`. See [Archetypes](ai.md#archetypes) |
| **Ambience** | What a place sounds like while nothing happens, given as a volume in the scene. See [Sound](sound.md#soundambience-what-a-place-sounds-like) |

## B

| Word | Meaning |
|---|---|
| **Base pose** | The pose a character rests in when no clip plays, set with `e:base`. See [Playing clips](animation.md#playing-clips) |
| **Beast** | A character that walks on legs of its own number and length: wolf, horse, spider. `[beast]` in its file switches it on. See [Beasts](beasts.md) |
| **Beat** | The pulse of a piece of music, to which a game can bind events. See [`skald/beat`](building-blocks.md#skaldbeat) |
| **Behaviour** | What a mind does when: a list of blocks that are tried in order. See [Behaviour as a text file](ai.md#behaviour-as-a-text-file) |
| **Biome** | A file that says what grows and lies on the ground of a land, and where. See [Biomes](land.md#biomes) |
| **Blend space** | Several recordings at points along an axis, such as speed. The nearest are mixed. See [States](moves.md#states) |
| **Body** | 1. The shape and mass of a loose thing in the physics: [Loose bodies](physics.md#loose-bodies). 2. `body` in a character file, for creatures without a skeleton of a human: [Free-body creatures](scene-format.md#free-body-creatures) |
| **Bot** | A script that plays the game by pressing actions, to prove that it can be won. See [Bots](testing.md#bots) |
| **Breakable** | A model that falls into pieces where it is hit, described in `breakables.toml` with a `[[break]]`. See [Things that break](physics.md#things-that-break) |
| **Budget** | What a frame may cost. `gpu_budget_ms` in `game.toml` is the target of the graphics card, `budget.toml` the limits that a test watches. See [Limits for a scene](performance.md#limits-for-a-scene) |
| **Building block** | A part or a module that comes with the engine and does one thing many games need. See [Building blocks](building-blocks.md) |
| **Bus** | A channel of the mixer through which sounds of one kind run. See [the mixer](sound.md#busname-the-mixer) |

## C

| Word | Meaning |
|---|---|
| **Cache** | The folder `cache/`: everything that Skald works out and could work out again, pictures, converted files, reports. It does not belong into version control. See [Where things go](cli.md#where-things-go) |
| **Canvas** | `[canvas]` in a scene makes it flat. `canvas` in scripts is its counterpart. See [2D](2d.md#canvas) |
| **Change** | `skald change`: wait until a saved file is loaded, then compare the picture with the one before. See [Working with an agent](agents.md) |
| **Channel** | A number from 1 to 8 that decides which lamps light which things. See [Channels](lights.md#channels) |
| **Character** | An entity with a skeleton and a file in `characters/`. Only characters walk, play clips and take hits. See [Characters](scene-format.md#characters) |
| **Clip** | A movement of a character. Either a list of poses in `anims/`, see [Animation](animation.md), or a recording, see [Recorded motion](motion.md) |
| **Cluster** | A piece of a model of at most 124 triangles. The graphics card decides for every cluster whether it is drawn and how fine. See [Clusters](architecture.md#clusters-and-levels-of-detail) |
| **Collider** | The shape with which a thing carries, blocks and collides. It is separate from the model, and a thing without one is air. See [What characters walk on](scene-format.md#what-characters-walk-on) |
| **Command** | 1. What follows `skald` in the terminal. *Live commands* ask the running game. See [Commands](cli.md). 2. In a simulation, a wish of a player such as building a house: [Several players](simulation.md#several-players) |
| **Companion** | A mind that follows the player and fights beside them. See [Companions](companions.md) |
| **Compute** | `[[compute]]`, a shader of the game that calculates a grid of cells in every step, for waves, tracks or heat. See [Memory](shaders.md#memory) |
| **Cook** | To convert a file into the form the graphics card reads: `.skraw` becomes `.skm`, pictures become `.skt`. It happens by itself at the first start and in `skald build`. See [Assets and formats](architecture.md#assets-and-formats) |
| **Cover** | A place behind which a character is safe from another one. See [Cover](ai.md#cover) |
| **Cutout** | A texture whose empty parts are holes, for leaves and fences. See [Materials](scene-format.md#materials) |
| **Cutscene** | A film within the game: a list of shots and tracks in `cutscenes/`. See [Cutscenes](cutscenes.md) |

## D

| Word | Meaning |
|---|---|
| **Decal** | A picture that lies on whatever is there: blood, moss, a crack. See [Decals](transparency.md#decal) |
| **Dev mode** | The game in a state in which it reads changed files at once and answers commands: `skald dev`, with a window or `--headless` without one. See [`skald dev`](cli.md) |
| **Directory** | A server that lists open games, so that `net.find` can show them. See [Hosting and finding games](networking.md#hosting-and-finding-games) |

## E

| Word | Meaning |
|---|---|
| **Easing** | How a movement between two keys begins and ends: `weich`, `rein`, `raus`, `linear`, `halt`. See [Pose keys](animation.md#pose-keys) |
| **Effect** | 1. Particles, light and sound together in `effects/<name>.toml`: [Effects](effects.md). 2. One thing that an ability does: [Abilities](abilities.md#effects) |
| **Emitter** | 1. One source of particles in an effect: [Write one](effects.md#write-one). 2. `[[sound.emitter]]`, a place that sounds: [Sound](sound.md#soundemitter-things-that-sound) |
| **Entity** | A thing in the scene: a stone, a lamp, a hero. `[[entity]]` writes one, `world:find` gets it in a script. See [`[[entity]]`](scene-format.md#entity-a-thing) |
| **Env** | `[env]`: light, fog, wind, snow and the look of the picture for one scene. See [`[env]`](scene-format.md#env-light-weather-look) |
| **Event** | A name with values that one part of the game sends and others receive with `on`. See [Events](scripting.md#events) |

## F

| Word | Meaning |
|---|---|
| **Fact** | Something the story remembers, such as `facts.gate.open`. Facts are listed in `facts.toml` and can be asked for in conversations, quests and scripts. See [Facts](quests.md#facts) |
| **Far** | The distance beyond which a thing is not drawn. See [`[[entity]]`](scene-format.md#entity-a-thing) |
| **Finding** | Something a tool noticed and explains: [`skald inspect`](seeing.md#skald-inspect), [`skald playtest`](playtest.md#what-it-reports) |
| **Flicker** | Unrest in the moving picture, measured by `skald calm`. See [A calm picture](calm.md) |
| **FLIP** | A measure for how different two pictures look to an eye, used by `skald compare` and `skald change`. 0 is equal. See [Comparing pictures as the eye does](seeing.md#comparing-pictures-as-the-eye-does) |

## G

| Word | Meaning |
|---|---|
| **Gait** | The order in which an animal moves its legs: walk, trot, gallop. See [Gaits](beasts.md#gaits) |
| **Glow** | How brightly a thing or a material shines by itself. It only lights others if it is a lamp, too. See [Kinds](lights.md#kinds) |
| **Glyph** | The picture of a key or a button in a text. It changes with the device in the player's hand. See [Key symbols](settings.md#key-symbols) |
| **Groom** | The table in a material that makes hair or fur grow from it. See [Hair](hair.md) |

## H

| Word | Meaning |
|---|---|
| **Hand** | A helper thread of the engine that takes over part of a frame. `SKALD_HANDS` sets how many there are. See [Processor](performance.md#which-core-does-what) |
| **Headless** | Without a window. Pictures go to files, sound can be recorded but not heard. See [`skald dev`](cli.md) |
| **Height map** | The ground of a scene as a grid of heights, `terrain.hgt`. A large world uses a *land* instead. See [Height map](architecture.md#height-map) |
| **Hitch** | A single frame that took much longer than the others. Skald keeps the seconds before it. See [Stutters](performance.md#stutters) |
| **Host** | The program that decides in an online game while somebody plays in it. A server does the same without a player. See [Hosting](networking.md#hosting-and-finding-games) |

## I, J, K

| Word | Meaning |
|---|---|
| **IK** (inverse kinematics) | To work out the arm from the place of the hand. Skald does that for all clips written as poses. See [Animation](animation.md) |
| **Indoor** | `[[indoor]]`, a box in which light of the sky only arrives where a ray really finds the sky. See [`[[indoor]]`](scene-format.md#indoor-houses-and-caves) |
| **Inspector** | The panel of the editor with the keys of the chosen thing. See [The editor](editor.md) |
| **Joint** | A connection between two bodies: hinge, rope, spring. See [Joints](physics.md#joints) |
| **Key** | 1. A name on the left of `=` in a TOML file. 2. A moment in a clip or a cutscene with the values that hold there. 3. On the keyboard, always together with an *action* |
| **Kind** | What `skald new --kind` starts from: one of 22 small finished games. See [Which kind of game](kinds-of-games.md) |

## L

| Word | Meaning |
|---|---|
| **Land** | A landscape described by rules in `lands/<name>.toml`, up to 16 × 16 km. See [Landscapes](land.md) |
| **Layer** | 1. Textures `a`, `b`, `c` of a material: [Layers](scene-format.md#layers). 2. One step in the shape of a land: [Layers](land.md#layers). 3. A plane of a 2D scene: [`[[layer]]`](2d.md#layer). 4. A field of values on the ground of a simulation: [`[layer.<name>]`](simulation.md#layername) |
| **Level of detail** | A coarser form of a model for the distance. Skald makes and chooses them by itself. See [Clusters](architecture.md#clusters-and-levels-of-detail) |
| **Loose** | A thing that physics moves: an entity with a `collider` and a `mass` above 0. See [Loose bodies](physics.md#loose-bodies) |
| **Luau** | The language of the scripts, a faster Lua with types. See [Scripting](scripting.md) |

## M

| Word | Meaning |
|---|---|
| **Marker** | A named moment in a clip at which something happens, such as `an` for "the blow begins to hurt". See [Events](animation.md#events) |
| **Match** | Teams, rounds and score, in `matches/<name>.toml`. Not to be confused with `skald match`, which adjusts the picture to a photo. See [Matches](matches.md) and [`skald match`](picture.md#skald-match-like-this-picture) |
| **Material** | What a surface is: textures, roughness, metal, wear. All of a game are in `materials.toml`. See [Materials](scene-format.md#materials) |
| **MCP** | A protocol over which coding agents call tools. `skald mcp` offers the commands that way. See [Working with an agent](agents.md) |
| **Mind** | What a character that thinks consists of: senses, tactics and behaviour, in `minds/<name>.toml`. See [`minds/<name>.toml`](ai.md#mindsnametoml) |
| **Module** | A script that others load with `require`. Those of the engine begin with `skald/`. See [Modules at a glance](scripting.md#modules-at-a-glance) |
| **Mood** | A set of values for `[env]` that is blended in by place, by script or by a cutscene. See [Moods](picture.md#moods) |
| **Motion** | A recorded movement, from motion capture or another program. See [Recorded motion](motion.md) |
| **Motion matching** | To look ten times a second for the moment in all recordings that fits best to what the character does and wants. See [Motion matching](moves.md#motion-matching) |
| **Moves** | A file that says which recordings a character uses for getting around and when it changes between them. See [Moves](moves.md) |

## N, O

| Word | Meaning |
|---|---|
| **Navigation mesh** | The ground on which characters can walk, worked out from terrain and colliders. `[nav]` in a scene switches it on. See [`[nav]`](ai.md#nav-in-the-scene-file) |
| **Own shader** | A shader that belongs to the game and not to the engine, a file in its `shaders/`. See [Shaders of your own](shaders.md) |

## P

| Word | Meaning |
|---|---|
| **Pack** | 1. One of the files that hold a finished game: [Pack files](shipping.md#pack-files). 2. Animals that hunt together: [`skald/pack`](beasts.md#skaldpack) |
| **Package** | A folder with things that several games use. See [Packages](packages.md) |
| **Page** | A piece of the fine geometry, up to 128 KB, that is loaded when it can be seen. See [Pages](architecture.md#pages) |
| **Part** | 1. A small behaviour that hangs on a thing in the scene without a script, such as `parts.door`: [Parts](building-blocks.md#parts). 2. A machine or belt of a [factory](factories.md) |
| **Place** | `[[place]]`: many copies of a thing, one line for each. See [`[[place]]`](scene-format.md#place-many-things-one-line-each) |
| **Playtest** | Made-up players that play as people do and report what goes wrong. See [Playtest](playtest.md) |
| **Portal** | `[[sound.portal]]`: a door or window through which sound comes. See [Sound](sound.md#soundportal-doors-and-windows) |
| **Prediction** | Your own figure answers at once in an online game, before the server has agreed. See [Moving the own figure](networking.md#moving-the-own-figure) |
| **Prefab** | A group of things in a file of its own that can stand in many places. See [`[[prefab]]`](scene-format.md#prefab-a-group-of-things-as-one) |
| **Preload** | The list of models that only a script creates. Without it nobody knows that they will be needed. See [`game.toml`](scene-format.md#gametoml) |
| **Preset** | A name for a whole set of values, for example a lens of a camera or a quality. See [Quality](settings.md#quality) |

## Q, R

| Word | Meaning |
|---|---|
| **Quest** | A task with steps and conditions, in `quests/<id>.toml`. See [Quests](quests.md#quests) |
| **Ragdoll** | A character whose limbs are moved by physics instead of a clip. See [Ragdolls](physics.md#ragdolls) |
| **Recipe** | A small finished example of one feature that `skald recipe` prints, photographs or saves. See [`skald recipe`](seeing.md#skald-recipe) |
| **Recording** | Everything that was pressed, in a `.replay` file. The same game plays it again exactly. See [Rewind and replay](testing.md#rewind-and-replay) |
| **Relay** | A small server that passes packets on between players who cannot reach each other directly. See [Rooms](networking.md#rooms) |
| **Relief** | Real depth from a height texture: stones that stand out of the wall. See [Relief](architecture.md#relief) and [Layers](scene-format.md#layers) |
| **Reservoir** | A few lamps picked at random that stand for all, so that a pixel need not ask every one. See [Light](architecture.md#light) |
| **Rewind** | To go back in time in the running game. See [Rewind and replay](testing.md#rewind-and-replay) |
| **Rig** | The skeleton of a model with its names. [`characters/<name>.toml`](scene-format.md#characters) and the [import](own-characters.md) tie it to that of the engine |
| **Rollback** | An online model in which everybody computes everything and corrects wrong guesses about the others. See [Rollback](networking.md#rollback) |
| **Room** | An online game at a relay that is joined with a code instead of an address. See [Rooms](networking.md#rooms) |
| **Root motion** | The way that a recording itself covers, as opposed to one that walks on the spot. See [What it sets up](motion.md#what-it-sets-up) |

## S

| Word | Meaning |
|---|---|
| **Scatter** | `[[scatter]]`: thousands of copies spread by chance over an area. See [`[[scatter]]`](scene-format.md#scatter-many-copies) |
| **Scene** | One place of the game: a file in `scenes/` and a script of the same name. See [Scenes](scene-format.md#scenes) |
| **Screen** | `[[screen]]`, a shader of the game over the whole picture. See [The whole picture](shaders.md#the-whole-picture) |
| **Sense** | How a character notices others: sight, hearing, memory. See [Senses](ai.md#senses) |
| **Set** | A group of pictures that belong together as one surface: `rock_base.png`, `rock_normal.png` and so on. `set = "rock"` names them all. See [Layers](scene-format.md#layers) |
| **Shot** | 1. One setting of the camera in a cutscene: [Cutscenes](cutscenes.md). 2. `skald shot`, a picture without a running game: [Commands](cli.md) |
| **Simulation** | Thousands of people, animals or goods that act by rules, as rows in tables instead of entities. See [Simulation](simulation.md) |
| **Slang** | The language of the shaders. See [Shaders of your own](shaders.md) |
| **Slot** | A place for one saved game. See [Slots](saving.md#slots) |
| **Snapshot** | 1. A position of the mixer, such as "under water": [Sound](sound.md#snapshotname-positions-of-the-mixer). 2. The state that a server sends to everybody: [Networking](networking.md) |
| **Spline** | A curve through points on which a road, a fence or a camera runs. See [Splines](land.md#splines) |
| **Spot** | `[[nav.spot]]`, a place where a character can do something: a bench, a forge. See [Spots](ai.md#navspot) |
| **Squad** | Characters that share what they know and divide the work. See [Squads](squads.md) |
| **Store** | `store`, a table in scripts whose content is saved with the game. See [`store`](scripting.md#store) |
| **Strip** | Several moments of a movement beside each other in one picture. See [`skald strip`](cli.md) |

## T

| Word | Meaning |
|---|---|
| **Tag** | A word at an entity by which many are found at once: `world:all("rock")`. See [`[[entity]]`](scene-format.md#entity-a-thing) |
| **Tape** | The recording of a match that can be watched later, and `tape` in scripts. See [Watching a match](matches.md#watching-a-match) |
| **Tell** | The sign that an enemy gives before a blow. See [`[tell]`](bosses.md#tell) |
| **Terrain** | The ground of a scene, from a height map or a land |
| **Tick** | One step of the game. `tick(dt)` in a script runs in each. In a server the number of steps per second. See [Scripting](scripting.md) |
| **TOML** | The format of all files except scripts and conversations: `key = value`, with tables in brackets. See [Scene and data formats](scene-format.md) |
| **Trigger** | A place that reports who enters. See [trigger](building-blocks.md#trigger) |

## U, V

| Word | Meaning |
|---|---|
| **Upscaling** | To draw fewer pixels than the window has and work out the others from the frames before. See [Upscaling](upscaling.md) |
| **Variant** | 1. One of several values tried side by side with `skald variants`. 2. One of several forms of a shader file, with some words of it switched on: [Variants of one shader](shaders.md#variants-of-one-shader) |
| **Veil** | A material that light passes through straight: ghosts, energy shields, thin cloth. See [`veil`](transparency.md#veil) |
| **View** | The camera of the live commands, set with `skald look` and remembered. It is not the camera of the game |
| **Voice** | A sound that is playing at this moment. Also what a character says: [Speech](faces.md#speech) |
| **Volume** | 1. A space in which something holds, such as wind or water: [Volumes](physics.md#volumes). 2. Smoke or fire with a body, a `.vol` file: [Smoke and fire with a volume](effects.md#smoke-and-fire-with-a-volume) |

## W to Z

| Word | Meaning |
|---|---|
| **Weapon** | A file in `weapons/` with magazine, spread, recoil and damage. See [Weapons](weapons.md) |
| **Workspace** | The folder with `game.toml`, or the folder above several games. Everything Skald writes stays inside of it |
| **World** | 1. `world` in scripts: the running scene. 2. A world that a server keeps for weeks: [Worlds that stay](worlds.md) |
| **Zone** | 1. `[[zone]]`, a part of a large world that comes and goes with the camera: [`[[zone]]`](scene-format.md#zone-parts-of-a-large-world). 2. `[[nav.zone]]`, ground that costs more or is forbidden: [AI](ai.md#navzone-navlink-navspot-navair). 3. A part of a town where houses of one kind grow: [Zones and growth](simulation.md#zones-and-growth). 4. The part of a body that was hit: [Zones](weapons.md#zones) |

## Endings of files

| Ending | Meaning |
|---|---|
| `.toml` | Data: scenes, materials, characters and nearly everything else |
| `.luau` | A script or a bot |
| `.talk` | A [conversation](dialogue.md) |
| `.slang` | A [shader](shaders.md) |
| `.replay` | A [recording](testing.md#rewind-and-replay) of what was pressed |
| `.skraw` | A model as the import writes it, see [source mesh](architecture.md#skraw-source-mesh) |
| `.skm`, `.skt` | A model and a texture [ready for the graphics card](architecture.md#assets-and-formats), in `cache/cooked` |
| `.skmo` | A library of [recorded motion](motion.md) |
| `.hgt` | A [height map](architecture.md#height-map) |
| `.vol` | Smoke or fire [with a volume](effects.md#smoke-and-fire-with-a-volume) |

## German names

The engine began in German, and a few names in files and scripts stayed that way. The same list with all places where they occur is in [Getting started](getting-started.md#german-words-you-will-meet).

| Word | Meaning | Where |
|---|---|---|
| `weich` | smooth | `ease` of a key, begins and ends gently |
| `rein` | in | `ease`, begins gently |
| `raus` | out | `ease`, ends gently |
| `halt` | hold | `ease`, stays until the next key. In `skald/crowd`: the stops of a path |
| `an` | on | Marker of a clip: from here the blow hurts |
| `aus` | off | Marker: from here it does not hurt any more |
| `frei` | free | Marker: the next action may begin. Also the `state` of a fighter who does nothing |
| `drehen_aus` | turning off | Marker: the attacker stops turning towards the target |
| `angriff`, `tot`, `taumeln`, `szene` | attack, dead, staggering, scene | `state` of a fighter in [`skald/combat`](scripting.md#skaldcombat) |
| `hieb` | blow | The sound that `skald/combat` plays when a script names no other |
| `held` | hero | Name of the player's figure in the demo games |
| `<name>_waffe` | weapon | Name of the thing in a character's hand |
| `hand_links` | left hand | [`entity:attach`](scripting.md#entities) |
| `staub`, `glut`, `brocken`, `funke`, `flamme`, `gischt` | dust, embers, chunks, sparks, flame, spray | Kinds of particles for [`fx:burst`](scripting.md#fx) |
| `drei` | three | `--side` of `skald look`: seen from three quarters |
| `punkte`, `blick`, `ende`, `linse` | points, look, end, lens | Options of [`skald/crowd`](scripting.md#skaldcrowd) |
