# Coming from Godot

What is called what, how a day of work differs, and what is missing. For the engine as a whole read [Known limitations](limitations.md) as well. For a flat game there is a [table of its own](2d.md#coming-from-godot) with `Sprite2D`, `TileMapLayer` and the rest.

## The three big differences

1. **There is no tree of nodes.** A scene is a list of things in a TOML file. They have names and tags, and nobody asks for `$Player/Camera3D` or `get_parent()`. What belongs together is a [prefab](scene-format.md#prefab-a-group-of-things-as-one), what hangs on something else is attached with `e:attach(other)`.
2. **Scripts do not sit on things.** One [Luau](scripting.md) script runs the scene. What a thing can do by itself is a [part](building-blocks.md#parts), a line in the scene, and you can write your own. Luau is as light as GDScript, but blocks end with `end`, a list begins at 1 and `~=` means "not equal".
3. **You can ask the engine.** `skald describe` says in words what stands where, `skald inspect` names what floats or flickers, `skald test` lets bots play the game to its end without a graphics card. There is an [editor](editor.md), but nothing needs it: a saved file is in the running game about a tenth of a second later.

What feels like home: text files that git can show, metres, y up, forward −z, and an engine that starts in seconds.

## What is called what

| Godot | Skald |
|---|---|
| `project.godot` | A folder with a `game.toml`, begun with [`skald new --kind`](kinds-of-games.md) |
| Scene that is a level | `scenes/<name>.toml` and its script `scripts/<name>.luau` |
| Scene that is a thing, instanced scene | `prefabs/<name>.toml` |
| `Node3D`, `MeshInstance3D` | `[[entity]]` in a scene, `world:spawn{ … }` in a script |
| A script on a node, `@export` | [A part of your own](building-blocks.md#a-part-of-your-own) and its `keys` |
| `_ready`, `_process`, drawing on a `CanvasLayer` | `start()`, `tick(dt)`, `draw()` |
| `_physics_process` | Not needed: `tick` runs once per simulation step |
| `$Door`, `%Door`, `get_nodes_in_group("doors")` | `world:find("door")`, `world:all("doors")` |
| `instantiate()`, `queue_free()` | `world:spawn{ prefab = "coin", pos = p }`, `e:remove()` |
| Signals, `connect`, `emit_signal` | `on("died", f)`, `emit("won", { … })` |
| `await get_tree().create_timer(1).timeout` | `wait(1)` inside `go(function() … end)` |
| `create_tween()` | `tween(0.8, function(k) … end)` |
| Autoload | `store`, which outlives a change of scene, and modules with `require` |
| Custom `Resource`, `.tres` | A TOML file and `data("balance")` |
| `change_scene_to_file` | `change_scene("cave")`, or `world:load("cave")` without the fade |
| `CharacterBody3D`, `move_and_slide()` | [`skald/move`](building-blocks.md#skaldmove), with keys and camera [`skald/player`](building-blocks.md#skaldplayer) |
| `RigidBody3D` | `mass = 12` at an [entity](scene-format.md#entity-a-thing) |
| `StaticBody3D`, `CollisionShape3D` | `collider` of an [entity](scene-format.md#entity-a-thing) |
| `AnimatableBody3D` | [`parts.mover`](building-blocks.md#mover), [`parts.door`](building-blocks.md#door) |
| `HingeJoint3D`, `Generic6DOFJoint3D`, `VehicleBody3D` | [Joints](physics.md#joints), [vehicles](physics.md#vehicles), and [cars](cars.md) for racing |
| `Area3D`, `body_entered` | [`parts.trigger`](building-blocks.md#trigger), events `entered` and `left` |
| `RayCast3D`, `intersect_ray` | `world:ray(from, dir, max)` |
| `Camera3D`, `SpringArm3D`, Phantom Camera | [`skald/view`](building-blocks.md#skaldview), [cutscenes](cutscenes.md) for shots |
| `NavigationRegion3D`, `NavigationAgent3D` | `e:go_to(pos)`, see [Characters that think](ai.md). Nothing is baked by hand |
| `AnimationPlayer` | `e:play(clip)` for characters, [`parts.clip`](building-blocks.md#clip) for things, [`cutscenes/<name>.toml`](cutscenes.md) for scenes with a camera |
| `AnimationTree` | [`moves`](moves.md) |
| `SkeletonIK3D`, `LookAtModifier3D` | Feet do it by themselves, hands with `e:reach("hand_r", pos)` |
| `StandardMaterial3D` | [`materials.toml`](materials.md): layers, wear, wetness, snow |
| `ShaderMaterial`, `.gdshader`, VisualShader | [Shaders of your own](shaders.md) in Slang, as text. [What is called what in a shader](first-shader.md#coming-from-another-engine) |
| `GPUParticles3D` | [`effects/<name>.toml`](effects.md) and [`fx`](scripting.md#fx) in scripts |
| `CompositorEffect`, shader over the whole screen | [`[[screen]]`](shaders.md#the-whole-picture) |
| `RenderingDevice`, compute shaders | [`[[compute]]`](shaders.md#memory): a grid that all shaders can read |
| `WorldEnvironment`, `CameraAttributes` | [`[env]`](scene-format.md#env-light-weather-look), [`[sky]`, `[weather]`](weather.md), [moods](picture.md#moods) |
| `OmniLight3D`, `SpotLight3D` | [`[[light]]`](lights.md) |
| `LightmapGI`, `VoxelGI`, SDFGI, `ReflectionProbe` | Nothing to set up: all light is traced |
| `FogVolume` | [`[[mist]]`](scene-format.md#mist-spray-and-haze) |
| `Decal` | [`[[decal]]`](scene-format.md#decal-blood-moss-cracks-runes) |
| `MultiMeshInstance3D`, `GridMap` | [`[[place]]`](scene-format.md#place-many-things-one-line-each), [`[[scatter]]`](scene-format.md#scatter-many-copies) |
| LOD of meshes, occluders | Nothing to set up |
| Terrain3D and other add-ons for landscapes | A [landscape](land.md) from a text file, a sentence or the brush of the [editor](editor.md) |
| `Control` nodes, themes | [`skald/ui`](ui.md) in scripts, [`skald/board`](building-blocks.md#skaldboard) for finished displays |
| `AudioStreamPlayer3D`, audio buses | `audio:play(name, { pos = … })`, [`sound.toml`](sound.md#soundtoml). Rooms and obstacles are computed |
| Input Map | [`input.toml`](settings.md#keys-inputtoml), players can change their keys without your doing anything |
| `SubViewport` for a split screen | [`skald/players`](building-blocks.md#skaldplayers) |
| `MultiplayerSynchronizer`, `@rpc` | [`net.toml`](networking.md), `net.send`, `net.on` |
| `ConfigFile`, `FileAccess` in `user://` | `store` within a run, [`skald/save`](saving.md) for saved games, [`settings.toml`](settings.md) for options |
| `tr()`, translations | [`texts/`](texts.md) |
| Add-ons | [`packages/`](packages.md): a folder and one line |
| GUT, gdUnit4 | [`bots/<name>.luau`](testing.md) |
| Remote scene tree, `print` | `skald state`, `skald query boss`, `skald eval "return store"` |
| Profiler | [`skald perf`](performance.md) |
| Export templates | [`skald build`](shipping.md) |

## The same thing twice

A coin that turns, is collected and counted. In Godot it is an `Area3D` with a mesh, a shape and a script, and an autoload that keeps the number:

```gdscript
extends Area3D
@export var worth := 1

func _ready():
    body_entered.connect(_on_body_entered)

func _process(delta):
    rotate_y(delta * PI / 2)

func _on_body_entered(body):
    if body.is_in_group("player"):
        Score.coins += worth
        queue_free()
```

In Skald it is a line of the scene, and as many places as you like:

```toml
[[entity]]
name = "coin"
model = "coin"
pos = [0, 1, -4]
parts.pickup = { score = "coins", worth = 1, spin = 90 }
```

What happens beyond that is in the script:

```lua
on("picked", function(ev)
    if ev.who.name == "coin" then audio:play("coin") end
end)
```

And if the engine had no such part, `scripts/parts/coin.luau` would be:

```lua
local Coin = { keys = { worth = 1, reach = 0.9 } }
function Coin:tick(dt)
    if dist(world:find("hero").pos, self.e.pos) < self.o.reach then
        store.coins = (store.coins or 0) + self.o.worth
        self.e:remove()
    end
end
return Coin
```

## Taking a scene along

A `.tscn` file is text, and Skald reads it without Godot. Leave it in its project, then

```sh
skald import ~/godot/mygame/levels/town.tscn --scene town --turn 0
```

makes a scene of it, with its models, materials, lamps, cameras and the shapes things collide with. Scenes inside scenes are put together as Godot does it. What stays behind is everything that lives in a script, a shader or a file only Godot can read, and the import says so by name. The table of what becomes what is under [From a Godot project](importing.md#from-a-godot-project).

It is a way to begin, not a way to go back and forth: change the scene here afterwards. What you have changed by hand is not overwritten when you import again.

## Units and axes

The same as in Godot: metres, seconds, y up, forward −z, right +x, right-handed. A position can be copied as it is, as long as you import with `--turn 0`: without it `skald import` assumes that a model looks to +z, as most programs export it, and turns it around.

Angles are **degrees** in the files and in scripts, not radians. `yaw = 90` looks to −x, as `rotation_degrees.y = 90` does. In 2D y points up and not down, and a thing stands on its position: [Units and axes in 2D](2d.md#units-and-axes).

## What is missing

Know this before you begin:

- **Platforms.** Windows, and in 3D only on a graphics card with ray tracing and mesh shaders. There is nothing like the Compatibility renderer for old computers. No phones, no web, no Mac, no consoles, no VR. Linux compiles but is untested. If your game has to run in a browser or on a phone, stay with Godot.
- **An editor for everything.** The [editor](editor.md) has panels for scenes, landscapes, materials, effects, animations and cutscenes. Small changes to scripts are made in [its panel for them](editor.md#scripts), without completion or breakpoints. For more, and for user interfaces and shaders, take the text editor of your choice: there is no visual one. `@tool` scripts do not exist.
- **C# and GDExtension.** Rules are Luau. What is too slow for it belongs into the engine, in Rust.
- **The Asset Library.** Models and sounds come from anywhere glTF, FBX and WAV come from, [packages](packages.md) are folders you copy. There is no list of them to browse.
- **CSG.** The [blocks of the editor](editor.md#building-by-hand) are there for a first rough version of a place, walls with a door or a window among them. Shapes that cut something out of each other do not exist: model them, or export them from Godot as glTF.
- **User interface with containers and themes.** [`skald/ui`](ui.md) has blocks, rows and layers written in a script. It is enough for menus and displays, not for a program with forty windows.
- **Tools instead of games.** Many people build applications with Godot. Skald only makes games.
- **Years of answers in forums.** `skald docs <words>` searches this handbook, and there is not much more.
- **Stability and proof.** Before version 1.0 names still change, and nobody has shipped a big game with it. Godot has both behind it.

What you get for it: pictures with traced light without baking, landscapes, weather and characters that are ready to use, games that can be played again exactly from a recording, a test player for every level, and a project that a coding agent can read, change and check from end to end.
