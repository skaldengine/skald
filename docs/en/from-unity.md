# Coming from Unity

What is called what, how a day of work differs, and what is missing. For the engine as a whole read [Known limitations](limitations.md) as well.

Read it once from top to bottom and keep the table for later. To see the engine first, do the twenty minutes of [Getting started](getting-started.md#your-first-game). If your project already exists and runs well in Unity, nothing here is a reason to move it: what comes over is models, materials and whole scenes, the C# has to be written anew.

## The three big differences

1. **Everything is a text file.** There is no scene in a binary form, no `.meta`, no Library folder that has to be right. A game is a folder with a `game.toml`, and every change of a file is in the running game about a tenth of a second later, also in the middle of a jump.
2. **There is no C# and no compile step.** Rules are [Luau](scripting.md), a typed relative of Lua with vectors built in. A list begins at 1, `~=` means "not equal", and a table is both `List` and `Dictionary`.
3. **You can ask the engine.** `skald describe` says in words what stands where, `skald inspect` names what floats or flickers, `skald test` lets bots play the game to its end without a graphics card. There is an [editor](editor.md), but nothing needs it.

## What is called what

| Unity | Skald |
|---|---|
| Project | A folder with a `game.toml`, begun with [`skald new --kind`](kinds-of-games.md) |
| Scene | `scenes/<name>.toml` and its script `scripts/<name>.luau` |
| GameObject | [`[[object]]`](objects.md) in a scene, `world:spawn{ … }` in a script |
| Empty with children | A [prefab](scene-format.md#prefab-a-group-of-things-as-one), or `e:attach(other)`. There is no tree of things in a scene |
| Prefab, prefab variant | `prefabs/<name>.toml`. A variant is another prefab that contains the first one |
| Component from the Asset Store or your own | [Component](building-blocks.md#parts): `door = { … }`, [own ones](objects.md#your-own-components) in `scripts/components/` |
| `MonoBehaviour` that runs a level | The script of the scene |
| `Awake`, `Start`, `Update`, `OnGUI` | `Part.new`, `start()`, `tick(dt)`, `draw()` |
| `FixedUpdate` | Not needed: `tick` runs once per simulation step |
| `[SerializeField]` | `keys` of a part. Numbers of the game stand in a TOML file, read with `data("balance")` |
| Coroutine, `yield return new WaitForSeconds(1)` | `go(function() wait(1) … end)` |
| `UnityEvent`, C# events | `on("died", f)`, `emit("won", { … })` |
| `Find`, `FindGameObjectsWithTag` | `world:find(name)`, `world:all(tag)` |
| `Instantiate`, `Destroy` | `world:spawn{ … }`, `e:remove()` |
| `Physics.Raycast` | `world:ray(from, dir, max)` |
| `RaycastCommand` | `world:rays(from, dirs, max)` |
| `OnTriggerEnter` | [`trigger`](building-blocks.md#trigger), events `entered` and `left` |
| CharacterController | [`skald/move`](building-blocks.md#skaldmove) |
| Netcode for GameObjects, Mirror, Photon | [`net.toml`](networking.md) and `net.on`, `net.send` |
| Rigidbody | `mass = 12` at an [entity](scene-format.md#entity-a-thing) |
| HingeJoint, ConfigurableJoint, SpringJoint | [`[[joint]]`](physics.md#joints) with `kind = "hinge"`, `"slider"`, `"ball"`, `"fixed"`, `"spring"` or `"rope"` |
| Ragdoll Wizard | Nothing to set up: `e:fall{ … }`, see [ragdolls](physics.md#ragdolls) |
| Cloth, WheelCollider | [Cloth](physics.md#cloth), [vehicles](physics.md#vehicles) and [cars](cars.md) |
| Layer Collision Matrix | None. `solid`, `hurtable` and `team` of an entity decide, and rays take `ignore` |
| Cinemachine | [`skald/view`](building-blocks.md#skaldview), [cutscenes](cutscenes.md) for shots |
| Timeline | [`cutscenes/<name>.toml`](cutscenes.md) |
| Animator Controller | [`moves`](moves.md) for recorded motion, `e:play(clip)` for single clips |
| Animation Rigging, IK | Feet do it by themselves, hands with `e:reach("hand_r", pos)` |
| Input System | [`input.toml`](settings.md#keys-inputtoml), players can change their keys without your doing anything |
| PlayerInputManager | [`skald/players`](building-blocks.md#skaldplayers) |
| NavMeshAgent | `e:go_to(pos)`, see [Characters that think](ai.md). Nothing is baked by hand |
| Behavior packages, state machines for enemies | [`minds/<name>.toml`](ai.md#behaviour-as-a-text-file) |
| AudioSource, Audio Mixer | `audio:play(name, { pos = … })`, [`sound.toml`](sound.md#soundtoml). Echo and muffling come from the walls |
| Light, light layers | [`light = { … }`](lights.md) with candela, and [`channels`](lights.md#channels) |
| Decal Projector | [`[[decal]]`](scene-format.md#decal-blood-moss-cracks-runes) |
| `Time.timeScale` | `time.scale`, for a blow `time:hitstop(0.06)` |
| `Random.Range` | `rand(a, b)`. It belongs to the world, so a recording gives the same numbers again |
| Material, Shader Graph | [`materials.toml`](materials.md): layers, wear, wetness, snow. [Shaders of your own](shaders.md) are text in Slang, a surface can also be drawn [with nodes](editor.md#nodes) in the editor. [What is called what in a shader](first-shader.md#coming-from-another-engine) |
| VFX Graph, particle shaders | [`effects/<name>.toml`](effects.md), with [a shader](shaders.md#particles) where its looks are not enough |
| Compute shaders | [`[[compute]]`](shaders.md#memory): a grid that all shaders can read |
| Full Screen Pass, custom post-processing | [`[[screen]]`](shaders.md#the-whole-picture) |
| Lightmaps, probes, HDRP volumes | Nothing to set up: all light is traced. The look is [`[env]`](scene-format.md#env-light-weather-look) and [moods](picture.md#moods) |
| LOD Group, occlusion culling | Nothing to set up |
| Sprites, Tilemap, Rigidbody2D, 2D lights | A scene with a [`[canvas]`](2d.md): sprites, `[[map]]`, `body`, `light`. One [from nothing](2d.md#your-first-2d-game) in twenty minutes |
| Terrain, Terrain Layers, trees and detail | A [landscape](land.md) from a text file, a sentence or the brush of the [editor](editor.md), or a model with a height map |
| uGUI, UI Toolkit | [`skald/ui`](ui.md) in scripts, [`skald/board`](building-blocks.md#skaldboard) for finished displays |
| `PlayerPrefs` | `store` within a run, [`skald/save`](saving.md) for saved games |
| ScriptableObject | A TOML file and `data(…)` |
| Localization package | [`texts/`](texts.md) |
| Package Manager | [`packages/`](packages.md): a folder and one line. No registry |
| Addressables, scene streaming | [Zones](scene-format.md#zone-parts-of-a-large-world), `world:prepare(scene)` |
| Test Framework, Play Mode tests | [`bots/<name>.luau`](testing.md) |
| Profiler, Frame Debugger | the panel [Profiler](editor.md#where-the-time-goes), [`skald perf`](performance.md), `skald look --debug N` with the [views](cli.md#views) of normals, light, depth and movement |
| Gizmos, `Debug.DrawRay` | `world.show_physics = true` draws colliders and joints, `skald ai show paths,senses` what characters see and where they go |
| Console, `Debug.Log` | `print(…)`, seen in `skald state` and in the terminal of `skald dev` |
| Play Mode changes that are lost | `skald set` is lost as well. What you write into the file stays, and the running game takes it over |
| Build Settings | [`skald build`](shipping.md) |

## A day of work

| In Unity | In Skald |
|---|---|
| Open the project, wait for the import | `skald dev` in the folder of the game, or `skald edit` for the editor |
| Drag a model into *Assets* | `skald import chair.glb`, or drop the file onto the editor. `--watch` imports again on every save |
| Place it in the Scene view | Drag it from the panel *Files*, or `skald place chair --beside table:left`, or five lines in the scene file |
| Write a component, wait for the compiler | Write Luau, save. The game goes on with the new script |
| Press Play, walk to the place, look | The game never stopped. `skald look --at chair` photographs it, `skald change` compares with before |
| Set a value in the Inspector during Play, note it down, stop, type it again | Write it into the file once |
| Step through with breakpoints | There are none. `skald eval "return store"` asks the running game, `skald rewind 3` goes back three seconds to see it again |
| Bake light and navigation | Nothing to bake |
| Build, wait, find out what is missing | `skald check` finds it before, `skald build` packs only what is used |
| Merge a scene in git | Lines of text, as in any source file |

Three habits to leave behind:

- **Do not write a manager.** What concerns the whole scene, such as score, winning and losing, fits into its script, thirty lines that one can read from top to bottom. A [component of your own](objects.md#your-own-components) is for what one thing does.
- **Do not write what is there.** Doors, switches, pickups, health and triggers are [components of the engine](building-blocks.md#parts).
- **Do not collect garbage by hand.** Object pools for bullets and sparks are not needed: [`world:shoot`](weapons.md#worldshoot) and `fx:burst` make no entities.

## The same thing twice

A door that opens when somebody comes near, in Unity:

```csharp
public class Door : MonoBehaviour {
    [SerializeField] float reach = 3f, height = 3f, secs = 1f;
    [SerializeField] Transform player;
    Vector3 shut; float k;
    void Start() { shut = transform.position; }
    void Update() {
        bool open = Vector3.Distance(player.position, shut) < reach;
        k = Mathf.MoveTowards(k, open ? 1 : 0, Time.deltaTime / secs);
        transform.position = shut + Vector3.up * height * Mathf.SmoothStep(0, 1, k);
    }
}
```

In Skald it is a line of the scene:

```toml
[[object]]
name = "gate"
model = "door"
collider = { shape = "mesh" }
door = { near = 3, move = [0, 3, 0], secs = 1 }
```

And if the engine had no doors, `scripts/components/gate.luau` would be:

```lua
local Gate = component({
    reach = 3,
    height = 3,
    secs = 1,
    player = object("hero"),
})

function Gate:start()
    self.shut, self.k = self.object.pos, 0
end

function Gate:tick(dt)
    local open = dist(self.player.pos, self.shut) < self.reach
    self.k = clamp(self.k + (if open then dt else -dt) / self.secs, 0, 1)
    self.object.pos = self.shut + UP * self.height * smooth(self.k)
end

return Gate
```

The keys at the top are the fields of the inspector, and `gate = { height = 4 }` in the scene gives an object this component.

### A player, a camera and a jump

In Unity: a CharacterController with a script, a Cinemachine camera with a target, an Input Actions asset. In Skald the whole of it is a script for a scene that holds a figure called `hero`:

```lua
-- scripts/start.luau
local player = require("skald/player")
local me = player.new(world:find("hero"), {
    kind = "third",
    move = { speed = 4, sprint = 1.6, jump = 6, jumps = 2 },
    view = { dist = 4.5, pitch = 15 },
})
```

Coyote time, buffered jumps, lower jumps when the key is let go, stairs, slopes and moving platforms are in there. All numbers with their defaults are under [`skald/move`](building-blocks.md#skaldmove) and [`skald/view`](building-blocks.md#skaldview).

### Damage, a health bar and coming back

What in Unity is an interface `IDamageable`, a Canvas with a slider and a respawn manager:

```toml
# scenes/start.toml
[[object]]
name = "hero"
character = "wanderer"
pos = [0, 0, 4]
health = { hp = 100, safe = 0.5 }

[[object]]
name = "coals"
pos = [0, 0, -4]
hurt = { amount = 30, steady = true, size = [1, 0.3, 1] }
```

```lua
-- scripts/start.luau, below the lines above
local health, spawn = require("skald/health"), require("skald/spawn")
local board = require("skald/board")
local hero = world:find("hero")

spawn.home(hero, hero.pos, hero.yaw)
on("died", function(ev) spawn.back(ev.who, 1.5) end)
function draw()
    board.bar(health.of(hero).k, { at = "bottom left", text = "Health", low = 0.3 })
end
```

### Something every two seconds

```csharp
IEnumerator Start() {
    while (true) {
        Instantiate(crate, new Vector3(Random.Range(-3f, 3f), 8, 0), Quaternion.identity);
        yield return new WaitForSeconds(2);
    }
}
```

```lua
go(function()
    while true do
        world:spawn{ prefab = "crate", pos = { rand(-3, 3), 8, 0 } }
        wait(2)
    end
end)
```

## Units and axes

Metres and seconds as in Unity. y is up. **Forward is −z**, not +z, and the system is right-handed: a model or a position brought over from Unity has to be mirrored in z. Angles are degrees, `yaw = 90` looks to −x. `skald import` turns models by itself, glTF as well as FBX, so they need nothing.

| | Unity | Skald |
|---|---|---|
| A place | `(3, 0, 5)` | `[3, 0, -5]` |
| Looks to its right | `rotation.y = 90` | `yaw = -90` |
| Up | `Vector3.up` | `UP` |
| Forward of a thing | `transform.forward` | `e.forward` |
| Strength of a lamp | intensity in the unit of the pipeline | candela, `power = 80`, see [strength](lights.md#strength) |
| Smoothness | 0.8 | `rough = 0.2` |

## Bringing a project over

1. Make the new game with the [kind](kinds-of-games.md) that comes closest and play it. Everything you bring along then has a place to go to.
2. Import one scene: `skald import path/to/Assets/Levels/Town.unity --scene town`. The project has to save its assets as text. What comes along and what does not is under [From a Unity project](importing.md#from-a-unity-project), and the import lists everything it left out.
3. Look at it: `skald dev --scene town`, and in a second terminal `skald inspect`, which names what floats or has no ground.
4. Bring the figure over as FBX: `skald import hero.fbx`. A humanoid skeleton becomes a [character](own-characters.md) that walks at once, Mixamo's included.
5. Turn each ScriptableObject into a TOML file of its own and read it with `data("folder/name")`.
6. Write the rules anew, one system after the other, and begin with the ones that are [building blocks](building-blocks.md) here: movement, camera, doors, health, pickups, waves, menus, saves. Most of what remains is what makes your game different.
7. Write a [bot](testing.md) as soon as something can be played, so that the next change does not break it unnoticed.

## What is missing

Know this before you begin:

- **Platforms.** Windows, and 3D is made for graphics cards with ray tracing and mesh shaders. In a browser only 2D games run, as [a trial](browser.md). No consoles, no apps for phones, no Mac. There is a [package for Linux](getting-started.md#on-linux), but nobody has run it with a real graphics card. VR does not exist. If your game has to run on weak computers, stay with Unity.
- **Shader graphs for everything.** The editor has [nodes](editor.md#nodes) for surfaces, about a dozen kinds of them. Decals, water, particles, light and steps over the picture are written [as text](shaders.md).
- **A debugger.** No breakpoints and no stepping through a script. What takes their place is asking the running game, recordings that play again exactly, and `skald rewind`.
- **The Asset Store.** Models and sounds come from anywhere glTF, FBX and WAV come from. A scene or prefab of a Unity project can be [imported as it is](importing.md#from-a-unity-project), with its models, materials, lamps and colliders, but without its scripts and shaders. Ready-made game systems you write, or let write.
- **`.blend` and PSD.** Export a `.glb` and save a PNG. [What the import reads](importing.md#what-it-can-read).
- **Physics.** Fixed colliders, loose bodies and water that carries them. Joints, ragdolls and vehicles are not on the level of PhysX.
- **Years of answers in forums.** `skald docs <words>` searches this handbook, and there is not much more.
- **Stability.** Before version 1.0 names still change between versions.

What you get for it: pictures with traced light without baking, games that can be played again exactly from a recording, a test player for every level, and a project that a coding agent can read, change and check from end to end.
