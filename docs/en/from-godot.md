# Coming from Godot

What is called what, how a day of work differs, and what is missing. For the engine as a whole read [Known limitations](limitations.md) as well. For a flat game there is a [table of its own](2d.md#coming-from-godot) with `Sprite2D`, `TileMapLayer` and the rest.

Read it once from top to bottom and keep the table for later. To see the engine first, do the twenty minutes of [Getting started](getting-started.md#your-first-game), or [Your first 2D game](2d.md#your-first-2d-game). If your players sit at old computers, phones or in a browser, stay with Godot, the reasons are [below](#what-is-missing).

## The three big differences

1. **The tree has only one kind of node.** A scene is a list of [objects](objects.md) in a TOML file. An object below another one is called `player/camera`. What it is, a mesh, a lamp, a body, says a component, not the class of the node. What belongs together and appears more than once is a [prefab](objects.md#prefabs).
2. **An object has as many scripts as you like.** What it can do by itself is a [component](building-blocks.md#parts), a line in the scene: one of the engine or [your own](objects.md#your-own-components). The rules of the whole scene are in one [Luau](scripting.md) script. Luau is as light as GDScript, but blocks end with `end`, a list begins at 1 and `~=` means "not equal".
3. **You can ask the engine.** `skald describe` says in words what stands where, `skald inspect` names what floats or flickers, `skald test` lets bots play the game to its end without a graphics card. There is an [editor](editor.md), but nothing needs it: a saved file is in the running game about a tenth of a second later.

What feels like home: text files that git can show, metres, y up, forward −z, and an engine that starts in seconds.

## What is called what

| Godot | Skald |
|---|---|
| `project.godot` | A folder with a `game.toml`, begun with [`skald new --kind`](kinds-of-games.md) |
| Scene that is a level | `scenes/<name>.toml` and its script `scripts/<name>.luau` |
| Scene that is a thing, instanced scene | `prefabs/<name>.toml` |
| `Node3D`, `MeshInstance3D` | `[[object]]` in a scene, `world:spawn{ … }` in a script |
| A script on a node, `@export` | [A component of your own](objects.md#your-own-components) and its `keys` |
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
| `AnimatableBody3D` | [`mover`](building-blocks.md#mover), [`door`](building-blocks.md#door) |
| `HingeJoint3D`, `Generic6DOFJoint3D`, `VehicleBody3D` | [Joints](physics.md#joints), [vehicles](physics.md#vehicles), and [cars](cars.md) for racing |
| `Area3D`, `body_entered` | [`trigger`](building-blocks.md#trigger), events `entered` and `left` |
| `PhysicalBone3D` | Nothing to set up: [ragdolls](physics.md#ragdolls) take the skeleton |
| `SoftBody3D` | [Cloth](physics.md#cloth) and [soft bodies](physics.md#soft-all-the-way-through) |
| Collision layers and masks | None. `solid`, `hurtable` and `team` of an entity decide, and rays take `ignore` |
| `Path3D`, `PathFollow3D` | [`mover`](building-blocks.md#mover) for things, `route` for [guards](ai.md#behaviour-as-a-text-file) |
| `RayCast3D`, `intersect_ray` | `world:ray(from, dir, max)` |
| `Camera3D`, `SpringArm3D`, Phantom Camera | [`skald/view`](building-blocks.md#skaldview), [cutscenes](cutscenes.md) for shots |
| `NavigationRegion3D`, `NavigationAgent3D` | `e:go_to(pos)`, see [Characters that think](ai.md). Nothing is baked by hand |
| `AnimationPlayer` | `e:play(clip)` for characters, [`clip`](building-blocks.md#clip) for things, [`cutscenes/<name>.toml`](cutscenes.md) for scenes with a camera |
| `AnimationTree` | [`moves`](moves.md) |
| `SkeletonIK3D`, `LookAtModifier3D` | Feet do it by themselves, hands with `e:reach("hand_r", pos)` |
| `StandardMaterial3D` | [`materials.toml`](materials.md): layers, wear, wetness, snow |
| `ShaderMaterial`, `.gdshader`, VisualShader | [Shaders of your own](shaders.md) in Slang, as text, surfaces also [with nodes](editor.md#nodes). [What is called what in a shader](first-shader.md#coming-from-another-engine) |
| `GPUParticles3D` | [`effects/<name>.toml`](effects.md) and [`fx`](scripting.md#fx) in scripts |
| `CompositorEffect`, shader over the whole screen | [`[[screen]]`](shaders.md#the-whole-picture) |
| `RenderingDevice`, compute shaders | [`[[compute]]`](shaders.md#memory): a grid that all shaders can read |
| `WorldEnvironment`, `CameraAttributes` | [`[env]`](scene-format.md#env-light-weather-look), [`[sky]`, `[weather]`](weather.md), [moods](picture.md#moods) |
| `OmniLight3D`, `SpotLight3D` | [`light = { … }`](lights.md) on an object |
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
| Visible collision shapes | `world.show_physics = true` |
| `Engine.time_scale`, `Engine.max_fps` | `time.scale`, and the player's setting `display.fps_limit` |
| `randf_range`, `RandomNumberGenerator` | `rand(a, b)`. It belongs to the world, so a recording gives the same numbers again |
| `lerp`, `move_toward`, `clamp`, `smoothstep` | `lerp`, `damp` (independent of the frame rate), `clamp`, `smooth` |
| `Timer` | `wait(1)` in a loop inside `go(…)`, or a number you count down in `tick` |
| `RichTextLabel`, BBCode | [Styled text](ui.md) with icons and keys |
| `AnimatedSprite2D`, `TileMapLayer`, `Light2D` | [The 2D page has its own table](2d.md#coming-from-godot) |
| Project settings | `game.toml`, [`ui.toml`](ui.md), [`input.toml`](settings.md#keys-inputtoml), [`settings.toml`](settings.md) |
| `gdlint`, warnings while typing | `skald check` |
| MovieWriter | [`skald film`](cli.md#skald-film---to-secs) |
| Profiler | the panel [Profiler](editor.md#where-the-time-goes), [`skald perf`](performance.md) |
| Export templates | [`skald build`](shipping.md) |

## A day of work

| In Godot | In Skald |
|---|---|
| Open the project in the editor | `skald dev` in the folder of the game beside your text editor, or `skald edit` for the editor |
| Put a `.glb` into the project | `skald import chair.glb`, or drop the file onto the editor. `--watch` imports again on every save |
| Add a node, attach a script | An `[[object]]` in the scene file. A [component of your own](objects.md#your-own-components) only if none of [the engine](building-blocks.md#parts) does it already |
| F6, look, F8, change, F6 | The game never stops. A saved file is in it, at the same moment |
| Set a value in the remote inspector | `skald set stone.scale 2`, or `skald variants env.fog 0.002,0.01` for a picture of several |
| Breakpoints | There are none. `skald eval` asks the running game, `skald rewind 3` shows the last three seconds again |
| Bake a `LightmapGI` or a navigation region | Nothing to bake |
| Export with a template | `skald build`, the player is part of the engine |

What takes a week to get used to:

- **No scene per thing.** In Godot a coin is a scene with a root node, a mesh, a shape and a script. Here it is five lines, and only what appears in several scenes becomes a [prefab](scene-format.md#prefab-a-group-of-things-as-one).
- **No node path from here to there.** Whoever needs a thing asks for its name, wherever it stands. Scenes, scripts, materials and prefabs can be renamed in the editor, which finds every place that uses the old [name](editor.md#names).
- **Signals without a sender.** `on("picked", f)` hears every coin of the scene, and `ev.who` says which one it was. There is nothing to connect and nothing to forget to disconnect.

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
[[object]]
name = "coin"
model = "coin"
pos = [0, 1, -4]
pickup = { score = "coins", worth = 1, spin = 90 }
```

What happens beyond that is in the script:

```lua
on("picked", function(ev)
    if ev.who.name == "coin" then audio:play("coin") end
end)
```

And if the engine had no such component, `scripts/components/coin.luau` would be:

```lua
local Coin = component({
    worth = 1,
    reach = 0.9,
})

function Coin:tick(dt)
    if dist(world:find("hero").pos, self.object.pos) < self.reach then
        store.coins = (store.coins or 0) + self.worth
        self.object:remove()
    end
end

return Coin
```

The keys at the top are what `@export` is, and `coin = { worth = 5 }` in the scene gives an object this component.

### A character that walks and jumps

The template script of a `CharacterBody3D` with gravity, `move_and_slide()` and a `SpringArm3D` becomes:

```lua
-- scripts/start.luau
local player = require("skald/player")
player.new(world:find("hero"), {
    kind = "third",
    move = { speed = 5, jump = 6.4 },
    view = { dist = 4.2 },
})
```

Coyote time, a buffered jump, a lower jump when the key is let go, stairs and moving platforms are in there. If you want to write it yourself, `e.vel`, `e.jump` and `e.grounded` of a [character](scripting.md#characters) are what `velocity` and `is_on_floor()` are:

```lua
local hero = world:find("hero")
function tick(dt)
    local way = dir_of(0) * input.y + dir_of(-90) * input.x     -- as seen by a camera that looks to -z
    hero.vel = way * 5
    if hero.grounded and input:pressed("jump") then hero.jump = 6.4 end
    if vector.magnitude(way) > 0.1 then turn(hero, yaw_to(v3(), way), 720, dt) end
end
```

### A tween and a timer

```gdscript
func flash() -> void:
    var t := create_tween()
    t.tween_property($Lamp, "light_energy", 0.0, 0.3)
    await t.finished
    await get_tree().create_timer(1.0).timeout
    $Lamp.light_energy = 8.0
```

```lua
local lamp = world:find("lamp")
local function flash()
    go(function()
        tween(0.3, function(k) lamp.power = 8 * (1 - k) end)
        wait(1)
        lamp.power = 8
    end)
end
```

`tween` waits for its own end, so what follows it needs no `await`. Inside `tick` nothing may wait, that is what `go` is for.

### Something that remembers

An autoload with a dictionary and a `ConfigFile` in `user://` is one table here:

```lua
store.visits = (store.visits or 0) + 1        -- outlives the change of a scene and the end of the program
```

With [`skald/save`](saving.md) it goes into slots together with the place of every thing.

## Taking a scene along

A `.tscn` file is text, and Skald reads it without Godot. Leave it in its project, then

```sh
skald import ~/godot/mygame/levels/town.tscn --scene town --turn 0
```

makes a scene of it, with its models, materials, lamps, cameras and the shapes things collide with. Scenes inside scenes are put together as Godot does it. What stays behind is everything that lives in a script, a shader or a file only Godot can read, and the import says so by name. The table of what becomes what is under [From a Godot project](importing.md#from-a-godot-project).

It is a way to begin, not a way to go back and forth: change the scene here afterwards. What you have changed by hand is not overwritten when you import again.

## Units and axes

The same as in Godot: metres, seconds, y up, forward −z, right +x, right-handed. A position can be copied as it is, as long as you import with `--turn 0`: without it `skald import` assumes that a model looks to +z, as most programs export it, and turns it around.

| | Godot | Skald |
|---|---|---|
| A place | `Vector3(3, 0, 5)` | `[3, 0, 5]` in a file, `v3(3, 0, 5)` in a script |
| Turned to its left | `rotation.y = PI / 2` | `yaw = 90` |
| Forward | `-basis.z` | `e.forward` |
| Speed of a body | `linear_velocity` | `e.speed`, for characters `e.vel` |
| Gravity | `-9.8` | 9.81 for loose bodies, 19 for figures of `skald/move` |
| Light | `light_energy` | candela, see [strength](lights.md#strength) |

Angles are **degrees** in the files and in scripts, not radians. `yaw = 90` looks to −x, as `rotation_degrees.y = 90` does. In 2D y points up and not down, and a thing stands on its position: [Units and axes in 2D](2d.md#units-and-axes).

## What is missing

Know this before you begin:

- **Platforms.** Windows, and 3D is made for graphics cards with ray tracing and mesh shaders. Older cards draw it in a [simpler way](graphics-cards.md#optional-features) that nobody has reported from a real one yet. In a browser only 2D games run, as [a trial](browser.md). No apps for phones, no Mac, no consoles, no VR. There is a [package for Linux](getting-started.md#on-linux), but nobody has run it with a real graphics card. If your game has to run in a browser or on a phone, stay with Godot.
- **An editor for everything.** The [editor](editor.md) has panels for scenes, landscapes, materials, [shaders](editor.md#shaders), effects, animations and cutscenes. Small changes to scripts are made in [its panel for them](editor.md#scripts), without completion or breakpoints. For more, and for user interfaces, take the text editor of your choice: there is no visual one. `@tool` scripts do not exist.
- **C# and GDExtension.** Rules are Luau. What is too slow for it belongs into the engine, in Rust.
- **The Asset Library.** Models and sounds come from anywhere glTF, FBX and WAV come from, [packages](packages.md) are folders you copy. There is no list of them to browse.
- **CSG.** The [blocks of the editor](editor.md#building-by-hand) are there for a first rough version of a place, walls with a door or a window among them. Shapes that cut something out of each other do not exist: model them, or export them from Godot as glTF.
- **User interface with containers and themes.** [`skald/ui`](ui.md) has blocks, rows and layers written in a script. It is enough for menus and displays, not for a program with forty windows.
- **Tools instead of games.** Many people build applications with Godot. Skald only makes games.
- **Years of answers in forums.** `skald docs <words>` searches this handbook, and there is not much more.
- **Stability and proof.** Before version 1.0 names still change, and nobody has shipped a big game with it. Godot has both behind it.

What you get for it: pictures with traced light without baking, landscapes, weather and characters that are ready to use, games that can be played again exactly from a recording, a test player for every level, and a project that a coding agent can read, change and check from end to end.
