# Coming from Unity

What is called what, how a day of work differs, and what is missing. For the engine as a whole read [Known limitations](limitations.md) as well.

## The three big differences

1. **Everything is a text file.** There is no scene in a binary form, no `.meta`, no Library folder that has to be right. A game is a folder with a `game.toml`, and every change of a file is in the running game about a tenth of a second later, also in the middle of a jump.
2. **There is no C# and no compile step.** Rules are [Luau](scripting.md), a typed relative of Lua with vectors built in. A list begins at 1, `~=` means "not equal", and a table is both `List` and `Dictionary`.
3. **You can ask the engine.** `skald describe` says in words what stands where, `skald inspect` names what floats or flickers, `skald test` lets bots play the game to its end without a graphics card. There is an [editor](editor.md), but nothing needs it.

## What is called what

| Unity | Skald |
|---|---|
| Project | A folder with a `game.toml`, begun with [`skald new --kind`](kinds-of-games.md) |
| Scene | `scenes/<name>.toml` and its script `scripts/<name>.luau` |
| GameObject | `[[entity]]` in a scene, `world:spawn{ … }` in a script |
| Empty with children | A [prefab](scene-format.md#prefab-a-group-of-things-as-one), or `e:attach(other)`. There is no tree of things in a scene |
| Prefab, prefab variant | `prefabs/<name>.toml`. A variant is another prefab that contains the first one |
| Component from the Asset Store or your own | [Part](building-blocks.md#parts): `parts.door = { … }`, own ones in `scripts/parts/` |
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
| `OnTriggerEnter` | [`parts.trigger`](building-blocks.md#trigger), events `entered` and `left` |
| CharacterController | [`skald/move`](building-blocks.md#skaldmove) |
| Netcode for GameObjects, Mirror, Photon | [`net.toml`](networking.md) and `net.on`, `net.send` |
| Rigidbody | `mass = 12` at an [entity](scene-format.md#entity-a-thing) |
| Cinemachine | [`skald/view`](building-blocks.md#skaldview), [cutscenes](cutscenes.md) for shots |
| Timeline | [`cutscenes/<name>.toml`](cutscenes.md) |
| Animator Controller | [`moves`](moves.md) for recorded motion, `e:play(clip)` for single clips |
| Animation Rigging, IK | Feet do it by themselves, hands with `e:reach("hand_r", pos)` |
| Input System | [`input.toml`](settings.md#keys-inputtoml), players can change their keys without your doing anything |
| PlayerInputManager | [`skald/players`](building-blocks.md#skaldplayers) |
| NavMeshAgent | `e:go_to(pos)`, see [Characters that think](ai.md). Nothing is baked by hand |
| Material, Shader Graph | [`materials.toml`](materials.md): layers, wear, wetness, snow. There is no graph, but [shaders of your own](shaders.md) in Slang. [What is called what in a shader](first-shader.md#coming-from-another-engine) |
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
| Profiler, Frame Debugger | [`skald perf`](performance.md), `skald look --view …` |
| Build Settings | [`skald build`](shipping.md) |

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
[[entity]]
name = "gate"
model = "door"
collider = { shape = "mesh" }
parts.door = { near = 3, move = [0, 3, 0], secs = 1 }
```

And if the engine had no doors, `scripts/parts/gate.luau` would be:

```lua
local Gate = { keys = { reach = 3, height = 3, secs = 1 } }
function Gate.new(e) return { shut = e.pos, k = 0 } end
function Gate:tick(dt)
    local open = dist(world:find("hero").pos, self.shut) < self.o.reach
    self.k = clamp(self.k + (if open then dt else -dt) / self.o.secs, 0, 1)
    self.e.pos = self.shut + UP * self.o.height * smooth(self.k)
end
return Gate
```

## Units and axes

Metres and seconds as in Unity. y is up. **Forward is −z**, not +z, and the system is right-handed: a model or a position brought over from Unity has to be mirrored in z. Angles are degrees, `yaw = 90` looks to −x. `skald import` turns models by itself, glTF as well as FBX, so they need nothing.

## What is missing

Know this before you begin:

- **Platforms.** Windows, on a graphics card with ray tracing and mesh shaders. No consoles, no phones, no web, no Mac. Linux compiles but is untested. VR does not exist. If your game has to run on weak computers, stay with Unity.
- **Shader graphs.** A material can have a [shader of its own](shaders.md) for its surface, for moving points and for holes, but it is written as text.
- **The Asset Store.** Models and sounds come from anywhere glTF, FBX and WAV come from. An FBX file from a Unity project can be imported as it is, `.mat` and `.prefab` files cannot. A level exported as FBX or glTF arrives [as a scene](importing.md#a-whole-scene) with `--scene`. Ready-made game systems you write, or let write.
- **`.blend` and PSD.** Export a `.glb` and save a PNG. [What the import reads](importing.md#what-it-can-read).
- **Physics.** Fixed colliders, loose bodies and water that carries them. Joints, ragdolls and vehicles are not on the level of PhysX.
- **Years of answers in forums.** `skald docs <words>` searches this handbook, and there is not much more.
- **Stability.** Before version 1.0 names still change between versions.

What you get for it: pictures with traced light without baking, games that can be played again exactly from a recording, a test player for every level, and a project that a coding agent can read, change and check from end to end.
