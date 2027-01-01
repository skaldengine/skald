# Coming from Unreal

What is called what, how a day of work differs, and what is missing. For the engine as a whole read [Known limitations](limitations.md) as well.

Read it once from top to bottom and keep the table for later. To see the engine first, do the twenty minutes of [Getting started](getting-started.md#your-first-game). For a team with artists who live in the Unreal editor, or a game that has to reach consoles, stay where you are. Skald suits a game that a few people, or one person and an agent, want to hold in their heads completely.

## The three big differences

1. **There are no assets that only the editor can open.** No `.uasset`, no Blueprints. A level is TOML, rules are [Luau](scripting.md) text, and git shows what changed. The [editor](editor.md) writes the same files you would write by hand.
2. **There is no framework to inherit from.** No GameMode, PlayerController, Pawn, Character with their duties. A scene has one script with `start`, `tick` and `draw`, and it takes [building blocks](building-blocks.md) where it wants.
3. **You can ask the engine.** `skald describe`, `skald inspect`, `skald perf` answer in text, `skald test` lets bots play without a graphics card, and a saved file is in the running game about a tenth of a second later.

## What is called what

| Unreal | Skald |
|---|---|
| `.uproject`, template | A folder with a `game.toml`, begun with [`skald new --kind`](kinds-of-games.md) |
| Level | `scenes/<name>.toml` |
| Level Blueprint | `scripts/<name>.luau` |
| Actor | [`[[object]]`](objects.md), `world:spawn{ … }` |
| Actor Component | [Component](building-blocks.md#parts): `health = { hp = 50 }`, [own ones](objects.md#your-own-components) in `scripts/components/` |
| Blueprint class with components | [Prefab](scene-format.md#prefab-a-group-of-things-as-one) |
| `BeginPlay`, `Tick`, HUD `DrawHUD` | `start()`, `tick(dt)`, `draw()` |
| GameMode, GameState | [`skald/phase`](building-blocks.md#skaldphase), [`skald/score`](building-blocks.md#skaldscore) |
| PlayerController and Pawn | [`skald/player`](building-blocks.md#skaldplayer) |
| CharacterMovementComponent | [`skald/move`](building-blocks.md#skaldmove) |
| Spring arm, camera component, camera manager | [`skald/view`](building-blocks.md#skaldview) |
| Local Multiplayer, split screen | [`skald/players`](building-blocks.md#skaldplayers) |
| Replication, RPC, `Has Authority` | [`net.toml`](networking.md), `net.send`, `net.on` |
| Enhanced Input | [`input.toml`](settings.md#keys-inputtoml) |
| PlayerStart | [`spawn`](building-blocks.md#checkpoint-and-spawn) |
| GameInstance | [`store`](scripting.md#store), which outlives a change of scene |
| `UPROPERTY(EditAnywhere)`, exposed variables | the keys of a [component](objects.md#your-own-components), with their defaults |
| Gameplay Tags | `tags` of an entity and `world:all("rock")` |
| Construction Script | None. What repeats is a [`[[place]]`](scene-format.md#place-many-things-one-line-each) or a loop in `start()` |
| Event Dispatcher, interfaces | `on(name, f)`, `emit(name, data)` |
| Delay, Timeline node | `wait(1)`, `tween(0.8, function(k) … end)` in `go(…)` |
| Data Table, Data Asset | A TOML file and `data("balance")` |
| Line trace | `world:ray(from, dir, max)` |
| Sweep, overlap | [`world:sweep{ … }`, `world:overlap{ … }`](physics.md#in-scripts) |
| Collision channels and presets | None. `solid`, `hurtable` and `team` of an entity decide, and rays take `ignore` |
| Physics constraint | [`[[joint]]`](physics.md#joints) |
| Chaos destruction, Geometry Collection | [Things that break](physics.md#things-that-break) and [buildings](physics.md#buildings) that know their load |
| Chaos Vehicles | [Cars](cars.md), and [vehicles](physics.md#vehicles) for carts |
| Physics Asset | Nothing to set up: [ragdolls](physics.md#ragdolls) take the skeleton |
| Trigger volume | [`trigger`](building-blocks.md#trigger) |
| `ApplyDamage` | [`health.hurt(e, 20, { by = me })`](building-blocks.md#health) |
| Behavior Tree, EQS, AI Perception | [`skald/ai`](ai.md), `e:senses({ … })` |
| NavMesh volume | Nothing to place: the mesh belongs to the scene |
| Sequencer | [`cutscenes/<name>.toml`](cutscenes.md) |
| Movie Render Queue | [`skald film`](cli.md#skald-film---to-secs) |
| Anim Montage, notifies | `e:play(clip)`, and [markers](animation.md#events) that arrive as the event `anim` |
| Anim Blueprint, Motion Matching | [`moves`](moves.md) |
| Control Rig, IK | Feet do it by themselves, `e:reach("hand_r", pos)` |
| Chaos cloth | [Bones named as a grid](scene-format.md#humanoid-skeleton) swing as cloth |
| MetaHuman | None. [Faces](faces.md) move and speak, but you bring the head |
| Nanite | How every model is drawn, see [Geometry](architecture.md#geometry). Characters and leaves too |
| Lumen | Light is traced in hardware, always. There is no software way |
| Virtual Shadow Maps | None needed, shadows are traced |
| Material Editor | [`materials.toml`](materials.md), and [shaders of your own](shaders.md) as text. A surface can also be drawn [with nodes](editor.md#nodes). [What is called what in a shader](first-shader.md#coming-from-another-engine) |
| Material Instance, dynamic parameters | Another section in `materials.toml` with the same shader, and `e:shade{ … }` in a script |
| Niagara | [`effects/<name>.toml`](effects.md) and [`fx`](scripting.md#fx) in scripts, with [a shader of your own](shaders.md#particles) where the looks are not enough |
| Render targets, simulation in materials | [`[[compute]]`](shaders.md#memory): a grid that all shaders can read |
| Post Process Volume | [`[env]`](scene-format.md#env-light-weather-look), [moods](picture.md#moods) |
| Post Process Material | [`[[screen]]`](shaders.md#the-whole-picture) |
| Sky Atmosphere, Volumetric Clouds | [`[sky]`, `[weather]`](weather.md) |
| TSR | [Built in](upscaling.md), also FSR |
| World Partition | [Zones](scene-format.md#zone-parts-of-a-large-world) |
| Landscape, its layers and splines, Foliage | A [landscape](land.md): a text file, a sentence or the brush of the [editor](editor.md) |
| Water plugin | [`[[water]]`](scene-format.md#water-rivers-lakes-waterfalls), also with waves and a level that rises |
| HISM, Foliage instances | [`[[place]]`](scene-format.md#place-many-things-one-line-each) and [`[[scatter]]`](scene-format.md#scatter-many-copies) |
| Mass Entity, crowds | [Simulations](simulation.md) and [`skald/crowd`](scripting.md#skaldcrowd) |
| MetaSounds, Sound Cues, attenuation | [Sound](sound.md): spaces and obstacles are computed |
| UMG | [`skald/ui`](ui.md), [`skald/board`](building-blocks.md#skaldboard) |
| SaveGame | [`skald/save`](saving.md) |
| Plugins | [`packages/`](packages.md) for content and scripts. C++ plugins do not exist, engine code is Rust |
| Functional Tests, Gauntlet | [`bots/<name>.luau`](testing.md) |
| Unreal Insights, `stat gpu` | [`skald perf`](performance.md) |
| View modes: Unlit, World Normal, Lighting Only | `skald look --debug N`, see [views](cli.md#views) |
| Output Log, `PrintString` | `print(…)`, seen in `skald state` and in the terminal of `skald dev` |
| Console variables | [`skald settings`](settings.md) for quality, `skald set env.fog 0.01` for the scene |
| `.ini` files | [`settings.toml`](settings.md#a-games-own-options-settingstoml), [`input.toml`](settings.md#keys-inputtoml), `game.toml` |
| Cook, Pak, Project Launcher | [`skald build`](shipping.md) |

## A day of work

| In Unreal | In Skald |
|---|---|
| Open the project, compile shaders | `skald dev` in the folder of the game, or `skald edit` for the editor. After the first start there is nothing to compile |
| Import an FBX with its dialogue | `skald import chair.fbx`, or drop the file onto the editor. `--watch` imports again on every save |
| Place it in the viewport | Drag it from the panel *Files*, or five lines in the scene file, or `skald place chair --beside table:left` |
| Connect nodes in a Blueprint, compile, play in editor | Write a few lines of Luau, save. The game that runs goes on with them |
| Simulate, eject, look for the actor in the outliner | `skald query gate` prints everything about it, `skald describe` what stands around |
| Follow the wires while the game is paused | `skald eval "return store"`, `skald rewind 3` to see the same moment again |
| Build lighting, build paths | Nothing to build |
| Submit binary assets with a lock | Commit text files with git, two people can change the same scene |
| Cook and package | `skald check`, `skald build` |

What helps in the first week:

- **Think in scripts of scenes, not in classes.** A level has one script. What in Unreal is a Blueprint class with three variables is usually a [prefab](scene-format.md#prefab-a-group-of-things-as-one) with a ready component, or [one of your own](objects.md#your-own-components).
- **There is no possession.** `player.new(hero, …)` gives a figure its controls, `me.active = false` takes them away.
- **Text is the interface to everything.** Whatever you can click in the editor is a line in a file, and whatever is a line in a file can be searched, copied and written by a program.

## The same thing twice

A pressure plate that opens a gate. In Unreal it is two Blueprints: one with a box collision whose `OnComponentBeginOverlap` and `OnComponentEndOverlap` call an interface on a referenced actor, one with a Timeline that moves the mesh. In Skald:

```toml
[[object]]
name = "plate"
model = "plate"
pos = [0, 0, 4]
switch = { by = "weight" }

[[object]]
name = "gate"
model = "door"
collider = { shape = "mesh" }
door = { move = [0, 3, 0], secs = 1.2, needs = ["plate"] }
```

What happens beyond that is in the script:

```lua
on("switched", function(ev)
    if ev.who.name == "plate" and ev.on then audio:play("alarm") end
end)
```

### A timeline on a gate

The Timeline node with a float track, a Lerp and *Set Actor Location*, driven from a script instead of a component:

```lua
-- scripts/start.luau
local gate = world:find("gate")
local shut = gate.pos

local function open()
    go(function()
        audio:play("gate", { pos = shut })
        tween(1.2, function(k) gate.pos = shut + UP * 3 * k end)
        cam:shake(0.1)
        emit("gate_open", { by = "lever" })
    end)
end
on("lever", open)
```

`tween` runs from 0 to 1 with a soft beginning and end, and its collider moves along. `go` is what a latent action is: the script does not stand still while it runs.

### An enemy that patrols, sees you and fights

In Unreal: a Character, an AI Controller, a Behavior Tree with a Blackboard, AI Perception, an attribute for health. In Skald a file, and an entity that names it:

```toml
# minds/watch.toml
like = "guard"
team = "fort"
hp = 80
[[attacks]]
clip = "slash"
damage = 12
reach = [0.8, 1.9]
```

```toml
# scenes/start.toml
[nav]

[[object]]
name = "watchman"
character = "soldier"
pos = [2, 0, 5]
mind = { is = "watch", route = [[2, 0, 5], [8, 0, 5], [8, 0, -3]] }
```

The figure `soldier` needs a clip called `slash`. All archetypes and keys are under [behaviour as a text file](ai.md#behaviour-as-a-text-file), and `skald ai why watchman` answers why it does what it does.

### Damage

```lua
local health = require("skald/health")
health.before(function(hit)
    if hit.kind == "fire" and hit.who.name == "golem" then hit.amount *= 0.2 end
end)
health.near(barrel.pos, 4, 60, { by = barrel, kind = "fire", push = 8 })
```

`health.before` is the place for what in Unreal is a damage type or a gameplay effect: armour, weak points, difficulty. `health.near` is *Apply Radial Damage with Falloff*, and walls protect.

## Units and axes

**Metres, not centimetres**, and **y is up**, not z. Forward is −z, right is +x, right-handed. A position from Unreal becomes `[y / 100, z / 100, -x / 100]`. Angles are degrees, `yaw = 0` looks to −z and grows to the left. `skald import` converts the units and axes of exported glTF and FBX files by itself.

| | Unreal | Skald |
|---|---|---|
| A place | `(X=500, Y=300, Z=120)` | `[3, 1.2, -5]` |
| Turned to its right | `Yaw = 90` | `yaw = -90` |
| Up | `FVector::UpVector` | `UP` |
| Forward of a thing | `GetActorForwardVector()` | `e.forward` |
| Walking speed | `MaxWalkSpeed = 600` | `speed = 6` |
| Gravity | `-980` | `gravity = 19` for figures of `skald/move`, loose bodies fall with 9.81 |

## Bringing a project over

1. Make the new game with the [kind](kinds-of-games.md) that comes closest and play it.
2. In Unreal, export what you may take along: static meshes and skeletal meshes as FBX or glTF, textures as PNG, sounds as WAV. `.uasset` files cannot be read by anything else.
3. `skald import downloads/export` takes a whole folder at once. A figure with a human skeleton becomes a [character](own-characters.md) that walks at once. What arrives how is under [what becomes of it](importing.md#what-becomes-of-it).
4. Place things anew, or export the level as one glTF file and import it with `skald import level.glb --scene level`.
5. Turn Data Tables into TOML files.
6. Write the rules anew, one system after the other, and begin with those that are [building blocks](building-blocks.md) here.
7. Write a [bot](testing.md) as soon as something can be played.

## What is missing

Know this before you begin:

- **Platforms.** Windows, and 3D is made for graphics cards with ray tracing and mesh shaders. Older cards draw it in a [simpler way](graphics-cards.md#optional-features) that nobody has reported from a real one yet. In a browser only 2D games run, as [a trial](browser.md). No consoles, no apps for phones, no Mac, no VR. There is a [package for Linux](getting-started.md#on-linux), but nobody has run it with a real graphics card.
- **Networking at the size of Unreal.** [Playing together](networking.md) is built for up to 64 players and has only been tried on one computer. There is no replication graph, and no server that has proved itself with real players.
- **Material and particle graphs.** Artists who live in the Material Editor or in Niagara will miss them. The editor has [nodes](editor.md#nodes) for surfaces, about a dozen kinds of them, and an [effects panel](editor.md#effects) with curves. Everything beyond that is keys in TOML, [shaders](shaders.md) written as text and calls in a script.
- **A debugger for rules.** No breakpoints and no wires that light up. What takes their place is asking the running game, recordings that play again exactly, and `skald rewind`.
- **Fab, Megascans, MetaHuman.** Assets come as glTF, FBX, PNG and WAV from wherever you may take them. `.uasset` files cannot be read, export them from Unreal first.
- **Sculpting.** [Landscapes](land.md) are made from a text file with erosion, rivers and plants. There are fewer brushes and layers than in Landscape Mode.
- **Gameplay Ability System, Geometry Script, PCG graphs.** No counterpart of that size. What PCG does for woods and roads is done by the rules of a landscape. For crowds and herds there are [simulations](simulation.md).
- **Blueprints.** People who do not write text at all have the editor for scenes, but not for rules.
- **C++ speed for rules.** Luau is quick for a script, but thousands of thinking units per frame belong into Rust.
- **Proof.** Nobody has shipped a big game with it. Before version 1.0 names still change.

What you get for it: a start in seconds instead of minutes, no shader compilation while playing, games that can be played again exactly from a recording, a test player for every level, and a project that a coding agent can read, change and check from end to end.
