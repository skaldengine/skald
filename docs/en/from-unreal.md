# Coming from Unreal

What is called what, how a day of work differs, and what is missing. For the engine as a whole read [Known limitations](limitations.md) as well.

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
| Actor | `[[entity]]`, `world:spawn{ … }` |
| Actor Component | [Part](building-blocks.md#parts): `parts.health = { hp = 50 }`, own ones in `scripts/parts/` |
| Blueprint class with components | [Prefab](scene-format.md#prefab-a-group-of-things-as-one) |
| `BeginPlay`, `Tick`, HUD `DrawHUD` | `start()`, `tick(dt)`, `draw()` |
| GameMode, GameState | [`skald/phase`](building-blocks.md#skaldphase), [`skald/score`](building-blocks.md#skaldscore) |
| PlayerController and Pawn | [`skald/player`](building-blocks.md#skaldplayer) |
| CharacterMovementComponent | [`skald/move`](building-blocks.md#skaldmove) |
| Spring arm, camera component, camera manager | [`skald/view`](building-blocks.md#skaldview) |
| Local Multiplayer, split screen | [`skald/players`](building-blocks.md#skaldplayers) |
| Replication, RPC, `Has Authority` | [`net.toml`](networking.md), `net.send`, `net.on` |
| Enhanced Input | [`input.toml`](settings.md#keys-inputtoml) |
| PlayerStart | [`parts.spawn`](building-blocks.md#checkpoint-and-spawn) |
| Event Dispatcher, interfaces | `on(name, f)`, `emit(name, data)` |
| Delay, Timeline node | `wait(1)`, `tween(0.8, function(k) … end)` in `go(…)` |
| Data Table, Data Asset | A TOML file and `data("balance")` |
| Line trace | `world:ray(from, dir, max)` |
| Trigger volume | [`parts.trigger`](building-blocks.md#trigger) |
| `ApplyDamage` | [`health.hurt(e, 20, { by = me })`](building-blocks.md#health) |
| Behavior Tree, EQS, AI Perception | [`skald/ai`](ai.md), `e:senses({ … })` |
| NavMesh volume | Nothing to place: the mesh belongs to the scene |
| Sequencer | [`cutscenes/<name>.toml`](cutscenes.md) |
| Anim Blueprint, Motion Matching | [`moves`](moves.md) |
| Control Rig, IK | Feet do it by themselves, `e:reach("hand_r", pos)` |
| Chaos cloth | [Bones named as a grid](scene-format.md#humanoid-skeleton) swing as cloth |
| MetaHuman | None. [Faces](faces.md) move and speak, but you bring the head |
| Nanite | How every model is drawn, see [Geometry](architecture.md#geometry). Characters and leaves too |
| Lumen | Light is traced in hardware, always. There is no software way |
| Virtual Shadow Maps | None needed, shadows are traced |
| Material Editor | [`materials.toml`](materials.md), and [shaders of your own](shaders.md) as text. No graph. [What is called what in a shader](first-shader.md#coming-from-another-engine) |
| Niagara | [`effects/<name>.toml`](effects.md) and [`fx`](scripting.md#fx) in scripts, with [a shader of your own](shaders.md#particles) where the looks are not enough |
| Render targets, simulation in materials | [`[[compute]]`](shaders.md#memory): a grid that all shaders can read |
| Post Process Volume | [`[env]`](scene-format.md#env-light-weather-look), [moods](picture.md#moods) |
| Post Process Material | [`[[screen]]`](shaders.md#the-whole-picture) |
| Sky Atmosphere, Volumetric Clouds | [`[sky]`, `[weather]`](weather.md) |
| TSR | [Built in](upscaling.md), also FSR |
| World Partition | [Zones](scene-format.md#zone-parts-of-a-large-world) |
| Landscape, its layers and splines, Foliage | A [landscape](land.md): a text file, a sentence or the brush of the [editor](editor.md) |
| MetaSounds, Sound Cues, attenuation | [Sound](sound.md): spaces and obstacles are computed |
| UMG | [`skald/ui`](ui.md), [`skald/board`](building-blocks.md#skaldboard) |
| SaveGame | [`skald/save`](saving.md) |
| Plugins | [`packages/`](packages.md) for content and scripts. C++ plugins do not exist, engine code is Rust |
| Functional Tests, Gauntlet | [`bots/<name>.luau`](testing.md) |
| Unreal Insights, `stat gpu` | [`skald perf`](performance.md) |
| Cook, Pak, Project Launcher | [`skald build`](shipping.md) |

## The same thing twice

A pressure plate that opens a gate. In Unreal it is two Blueprints: one with a box collision whose `OnComponentBeginOverlap` and `OnComponentEndOverlap` call an interface on a referenced actor, one with a Timeline that moves the mesh. In Skald:

```toml
[[entity]]
name = "plate"
model = "plate"
pos = [0, 0, 4]
parts.switch = { by = "weight" }

[[entity]]
name = "gate"
model = "door"
collider = { shape = "mesh" }
parts.door = { move = [0, 3, 0], secs = 1.2, needs = ["plate"] }
```

What happens beyond that is in the script:

```lua
on("switched", function(ev)
    if ev.who.name == "plate" and ev.on then audio:play("alarm") end
end)
```

## Units and axes

**Metres, not centimetres**, and **y is up**, not z. Forward is −z, right is +x, right-handed. A position from Unreal becomes `[y / 100, z / 100, -x / 100]`. Angles are degrees, `yaw = 0` looks to −z and grows to the left. `skald import` converts the units and axes of exported glTF and FBX files by itself.

## What is missing

Know this before you begin:

- **Platforms.** Windows, on a graphics card with ray tracing and mesh shaders. No consoles, no phones, no Mac, no VR. Linux compiles but is untested. There are no scalability levels down to old cards.
- **Networking at the size of Unreal.** [Playing together](networking.md) is built for up to 64 players and has only been tried on one computer. There is no replication graph, and no server that has proved itself with real players.
- **Material and particle graphs.** Artists who live in the Material Editor or in Niagara will miss them. Materials are keys in TOML or [shaders](shaders.md) written as text, particles are files and calls in a script.
- **Fab, Megascans, MetaHuman.** Assets come as glTF, FBX, PNG and WAV from wherever you may take them. `.uasset` files cannot be read, export them from Unreal first.
- **Sculpting.** [Landscapes](land.md) are made from a text file with erosion, rivers and plants. There are fewer brushes and layers than in Landscape Mode.
- **Gameplay Ability System, Geometry Script, PCG graphs.** No counterpart of that size. What PCG does for woods and roads is done by the rules of a landscape. For crowds and herds there are [simulations](simulation.md).
- **Blueprints.** People who do not write text at all have the editor for scenes, but not for rules.
- **C++ speed for rules.** Luau is quick for a script, but thousands of thinking units per frame belong into Rust.
- **Proof.** Nobody has shipped a big game with it. Before version 1.0 names still change.

What you get for it: a start in seconds instead of minutes, no shader compilation while playing, games that can be played again exactly from a recording, a test player for every level, and a project that a coding agent can read, change and check from end to end.
