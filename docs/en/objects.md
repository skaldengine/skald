# Objects

> Skald runs everything on this page since 0.3. `skald new` makes a game of objects, and so do the kinds `empty`, `empty2d` and `topdown2d` and the example `puzzle`. The other kinds still write [the older form](scene-format.md), which keeps running: `skald upgrade --objects` turns such a game into objects when you ask for it.

Everything in a scene is an object. An object has a name, a place, objects below it, and components that say what it is: a model, a lamp, a body for the physics, a camera, or a script of yours.

![The editor with a cart selected: barrel, crate and lantern stand below it in the hierarchy, the inspector shows its components Place, Model, Look, Body and Collider](../media/site/editor-objects.webp)

## A car

`prefabs/car.toml`:

```toml
[root]
model = "car_body"
body = { mass = 1200 }
collider = { shape = "box", size = [0.9, 0.6, 2.1], offset = [0, 0.7, 0] }
vehicle = { power = 2200, brake = 1500 }
driver = { speed = 22 }

[[object]]
name = "wheel_fl"
model = "wheel"
pos = [-0.8, 0.35, -1.3]
wheel = { radius = 0.35, steer = true }

[[object]]
name = "lamp_l"
pos = [-0.62, 0.66, -2.05]
light = { kind = "spot", dir = [0, -0.075, -1], power = 160, range = 70 }

[[object]]
name = "driver_cam"
pos = [-0.36, 1.21, 0.3]
camera = { fov = 58 }
```

`scenes/street.toml` says only where the car is and what is different about it:

```toml
[[object]]
name = "taxi"
prefab = "car"
pos = [4, 0, -12]
set."lamp_l".light.power = 90

[[object]]
name = "taxi/flag"
model = "flag"
pos = [0, 1.4, 0]
```

## Names are paths

- `taxi/flag` is the object `flag` below `taxi`. Its place, turn and scale count from its parent, so the flag drives along.
- `taxi` has to exist. A folder is an object with only a name: write it down as well.
- Names below the same parent are different. Every character is allowed except `/`. At most 64 levels.
- An object at the top may have no name. It cannot have children, and a script cannot find it by name.
- The order of the blocks is the order of the siblings in the tree. A child may stand before its parent or in another file of the scene.
- `[root]` in a prefab is the prefab itself.

## Many copies, one line each

```toml
[[place]]
name = "lamp"
prefab = "street_lamp"
columns = "x y z yaw"
rows = """
0 0 0 0
12 0 0 90
"""
```

The copies are called `lamp1`, `lamp2`, … and have their children below them. `[[place]]` with a `model` works [as before](scene-format.md#place-many-things-one-line-each) and knows components as well. A figure, a vehicle, a camera and a thing with `at` or `active = false` need an `[[object]]` of their own.

## Keys of every object

| Key | Meaning |
|---|---|
| `name` | The path |
| `prefab` | The prefab it is made from |
| `pos` `rot` `scale` | Place in metres, turn in degrees, scale, all from the parent |
| `at` | Hangs it on a hand or a bone of the figure above: `hand_r`, `hand_l`, `weapon` or the name of a bone. The two hands mean the grip, `bone:hand_r` the bone itself |
| `ground` | The height counts from the terrain |
| `active` | `false`: it and everything below is switched off. No picture, no light, no sound, no collider, no script |
| `visible` | `false`: only not drawn |
| `tags` | Words by which scripts and commands find it |
| `save` | Whether it belongs into a saved game |
| `glow` `snow` `tint` `dirt` `dirt_color` `paint` `shade` `wind` `far` `rt` `rt_detail` `shelter` `channels` `mark` | Its looks |

## Components

A component is a table with its name: `light = { power = 20 }` or `light.power = 20`. What is not written has its default.

- **Short form.** A component with one main value may be written short: `model = "wheel"`, `character = "wanderer"`, `breaks = true`.
- `driver = true` is the component with all its defaults.
- `active = false` inside a component switches off only that one.
- An object has each component at most once. Two lamps are two objects.
- Numbers may lie outside the range of a slider. The range only says where the slider ends.

If a package and the game both have a component `horn`, write which one you mean: `"cars:horn" = { … }` or `"game:horn" = { … }`. The names of the components of the engine are taken: call your own door `gate`.

A key can name another object: `needs = "lever"`. It is looked up from the nearest: below the own object, then below each parent, then in the scene. `/car` counts from the top.

## Prefabs

| | Written as |
|---|---|
| A copy | `prefab = "car"` |
| Another value of the copy itself | `driver.speed = 30` |
| Another value of a child | `set."lamp_l".light.power = 90` |
| Of a child of a prefab inside the prefab | `set."light/lamp".light.power = 12` |
| Take away a component of a child | `set."lamp_l".light = false` |
| Leave out a child and what is below it | `without = ["driver_cam"]` |
| An additional child | an ordinary object: `name = "taxi/flag"` |
| A variant | a prefab whose `[root]` has a `prefab`. *Make a variant …* in the editor or `skald prefab variant` writes it |

A `[[place]]` with `prefab` takes the same keys.

Tables are merged key by key. Lists such as `tags` are replaced as a whole. `set` changes values only, it cannot change `name`, `prefab` or `without`.

## Beside the old form

A game may have files in both forms, one file has only one. A file with `[[object]]` or `[root]` is in the new form and cannot contain `[[entity]]`, `[[light]]`, `[[prefab]]` or `[[vehicle]]`. Everything else in a scene, such as `[env]`, `[[water]]` or `[[zone]]`, is written as before. An object may be made from a prefab in the old form, but `set` and `without` only reach into prefabs in the new form.

## Your own components

`scripts/components/driver.luau`. The name of the file is the name of the component. To rename it, use *Files* in the [editor](editor.md) or `skald file move`: every object that has the component is changed with it.

```lua
-- Drives a car with the keys
local Driver = component({
    speed = slider(22, 0, 60, "m/s"),    -- top speed
    lamps = objects("lamp_l", "lamp_r"), -- lamps that it switches
})

function Driver:start()
    self.car = self.object:get("vehicle")
end

function Driver:tick(dt)
    self.car.drive = if self.car.speed < self.speed then input.y else 0
    self.car.steer = input.x
end

return Driver
```

### Keys

| Written as | In the inspector |
|---|---|
| `22`, `"text"`, `true`, `v3(0, 1, 0)`, `{ "a", "b" }` | A field for this kind of value |
| `color = { 1, 0.5, 0 }` | A colour, because the name ends in `color`, `colour` or `tint` and there are three numbers. Scripts may also give it as `v3(1, 0.5, 0)` |
| `slider(22, 0, 60, "m/s")` | A slider from 0 to 60 |
| `one_of("iron", "wood")` | A menu. The first word is the default |
| `object("lever")`, `objects("a", "b")` | Fields for objects |
| `model("wheel")`, `sound("horn")` | A field for a file |
| `need("color")` | Has to be given, else the scene is an error |
| `may("object")` | May be missing, then it is `nil` |

`need` and `may` take `any number text yes_no vector color list table object objects function` and the files `model sound picture material effect character anim prefab`.

The comment behind a key is its help, the comment above `component` is the help of the component. A file that should not depend on comments writes the same as a table: `Driver.help = { "Drives a car with the keys", speed = "Top speed" }`. `Driver.main = "speed"` allows the short form `driver = 30`.

The keys are read without the game running. Their values have to be fixed ones: `world.time` is not known there. The names `object`, `active`, `listen` and those of the calls below are taken.

`self.speed` reads a key, `self.object` is the object. Any other name is yours: `self.time = 0` in `start`. `self.active = false` switches off only this component.

### Calls

| Call | When |
|---|---|
| `start()` | Once, when it is first switched on. All objects of the scene, or of the `spawn`, exist |
| `enable()` | Switched on, also right after `start` |
| `tick(dt)` | Every step while it is on |
| `draw()` | Every picture while it is on, for displays |
| `touched(other, hit)` | A collider of the object met something. `other` is `nil` for the ground. `hit` has `pos`, `normal`, `speed`, `impulse`, `material` of the other side and `own_material` |
| `disable()` | Switched off, also right before `removed` |
| `removed()` | The object or the component goes |

- A scene starts from parents to children, and what goes away goes from children to parents.
- `tick` runs in the order in which the objects came into the world, before `tick` of the scene script. The order is the same on every run.
- `start` may `wait`, and what it begins with `go` belongs to the component: it rests while the component is off and ends with it.
- `on`, `on_tick`, `on_draw`, `net.on` and `net.after` in a component end with it as well. An error in such a function is one of the component. What a module does while `require` reads it for the first time belongs to nobody and stays.
- An error switches off the one component in which it happened and is reported with object, file and line. The game goes on. `disable` and `removed` are not called for it any more, `get` no longer finds it. `skald check`, `skald test` and `skald state` list such components.
- In dev mode a saved file replaces the old functions at once. The values stay as they are, `start` does not run again, and a component that had stopped tries again. If the file has a mistake, the last working one keeps running. A component whose values you change in the scene file starts anew with them.
- In dev mode an object that you change in the scene file goes to its place from the file, also when a script has moved its parent in the meantime: change the lamp of a lift that has gone up, and the lamp hangs where the lift began. It moves along with the lift from there. `skald restart` puts everything together again.

### Saved games

`Driver.saves = { "fuel" }` names what belongs into a saved game. These fields come back before `start`, so write `self.fuel = self.fuel or 100` there. Numbers, texts, true, false, vectors, objects and tables of them can be saved. Whether the component is on is saved by itself. An object is found again by its path. If a script gives several the same name, the place where they began counts as well.

### Completion in your editor

Your editor can list the fields of a component after `self.` and after `car:get("driver").`, with the comments behind them as an explanation. [Completion in your editor](completion.md) says how to switch it on.

## Objects in scripts

```lua
local car = world:spawn({ prefab = "car", name = "taxi", pos = v3(4, 0, -12) })
car:find("lamp_l")            -- below the car, nil if there is none
car:get("light")              -- a component of the car, nil if it has none, an error if no such component exists
car:add("driver", { speed = 30 })
car:drop("driver")            -- take a component away
car:copy({ pos = v3(8, 0, 0) })
car.active = false
car:remove()                  -- with everything below
```

| | In the world | Below the parent |
|---|---|---|
| Place | `e.pos` | `e.local_pos` |
| Turn | `e.yaw`, `e:rotate(…)` | `e.local_yaw`, `e:rotate_local(…)` |
| Scale | `e.world_scale`, only to read | `e.scale` |

- `flag.parent = car` hangs the flag on the car and leaves it where it is. `flag.parent = nil` takes it off again. `flag:hang(car, v3(0, 2, 0))` says the new place as well. Below a parent whose scale is 0, `flag.parent = car` cannot keep place and scale: both become 0 and stay so when the parent grows, so use `flag:hang` there.
- `world:find("lamp_l")` takes the exact path first. Otherwise it takes, of all objects whose path ends in `/lamp_l`, the one nearest to the top, and of several equally near the one that came into the world first. `car:find` does the same below the car. Write `world:find("taxi/lamp_l")` to mean a certain one. The same names count for `world:near`, `world:vehicle`, `who` of a trigger and `match = "name:…"` in `net.toml`: an object that moves into a group keeps answering to its own name. `near`, `who` and `match` take all that are called so, not only the first.
- `flag:hang(hero, v3(), v3(), "hand_r")` hangs it on a bone, as `at` does in a file. The third value is the turn.
- `e.name` is the last part of the path, `e.path` the whole. An object with a parent or children cannot get a name with `/`.
- `world:spawn` takes every key of an object and every component. It returns when everything below has started. If a value is wrong, nothing is created. Give a car its wheels first and then `car:add("vehicle", { … })`.
- `car:copy` takes `name`, `pos`, `rot`, `scale`, `parent`, `active`, `visible`, `tags` and components: `car:copy({ driver = { speed = 40 }, light = false })`. Keys that name objects below the car name the ones below the copy.
- A component of the engine is read and changed like one of yours: `lamp:get("light").power = 5`. `character`, `boat` and other components that decide how the object is made can only be given in `world:spawn` or in the file.
- `world:components("driver")` is the list of all drivers, in the order in which their objects came.
- `cam:use(eye)` looks through the `camera` of the object `eye` from now on, `cam:use(nil)` gives the camera back to the script.
- `car:send("hurt", 10)` calls `hurt` of every component of the car that has it, `car:send_down("hurt", 10)` also below.
- `needs = may("list")` in a component of the engine, such as a door, takes names of switches and of signals. `signal("power", true)` sets a signal, `signal("power", false)` takes it back. `signals = ["power"]` at the top of the scene says that it exists from the start, otherwise the door reports a name that nobody has until a script gives it.
- `self:listen("won", f)` in a component hears `emit("won")` and ends by itself with the component.

A figure, a car, a soft body and a thing with `body` move by themselves. As children they are switched off, copied and removed with their parent, but they do not follow it. Only `teleport` takes them along: they stand at the new place as they stood at the old one.

## Physics below a parent

| An object | What happens |
|---|---|
| with `collider`, no `body` above it | It is fixed and moves with its parent. Who stands on it rides along |
| with `collider` below an object with `body` | Its shape becomes a part of that body, also when objects without a collider lie between them |
| with `body` below any parent | It is a body of its own and moves freely |
| with `character` below any parent | It walks by itself. If it stands on something that moves, it rides along |
| with `wheel` below an object with `vehicle` | The vehicle places it. Its collider is not used while the vehicle has it |

- `mass` of a body is the weight of the whole. It lies in the collider next to `body`, the shapes below add none. If the object with `body` has the collider shape `none`, the weight is spread over the shapes below it. `center` moves the middle by hand.
- A shape that is a part of a body cannot be a `mesh`. Use `hull`, `box`, `sphere`, `capsule` or `cylinder`.
- A child can be moved, turned and scaled at any time, its shape follows. A push against the child pushes the body.
- If the body loses its collider or breaks, the shapes below it become fixed colliders again.
- What breaks below a body, a figure or a boat breaks loose and does not hang on it any more. Below objects that only group things it breaks as it does at the top: what stands on its foot stays standing.
- `touched` is called on the object whose shape was met and on the object with the body.
- A joint takes the path of an object: `b = "car/hook"` holds the body of `car` at the place of the hook.
- `active = false` takes colliders and bodies out of the simulation. This holds for loose and fixed things, soft bodies, cloth, cars and bodies in 2D. Switched on again they are where they were, at rest. A figure that was lying stands again, and pieces of something broken stay where they are.
- A joint lets go while one of its ends is switched off and holds again afterwards. It keeps its name, and motor, length and strength can be set in between. Cloth and soft bodies stay pinned at the place where the switched off thing is.
- A `belt` also runs on a shape that is a part of a body.
- A boat takes no shapes from below: a collider below it stays a fixed one and moves along.

## From the old form

`skald upgrade --objects` turns `[[entity]]`, `[[light]]`, `[[prefab]]`, `[[vehicle]]`, `parts.` and `group` into objects, in scenes, prefabs and scripts. Comments, order and spelling stay.

| Old | New |
|---|---|
| `[[entity]]`, `[[prefab]]` | `[[object]]`; `[[prefab]]` with `rows` becomes `[[place]]` |
| `[[light]]` | `[[object]]` with `light.power`, `light.range`, … |
| `parts.door = { … }` | `door = { … }` |
| `parts.of(e, "door").on`, `.t` and `.e` of any part | `e:get("door").open`, `.time`, `.object` |
| `door:open()`, `door:close()`, `door:touch(who)`, `door.locked` | `door:set(true)`, `door:set(false)`, `door:try(who)`, `door.shut`, also in a loop over `parts.all("door")` |
| `string.match(e.name, "^[^/]+")`, `e.name == "a/b"` | the same with `e.path`: `e.name` is only the last part |
| `mass`, and `fast`, `gravity`, `drag`, `spin_drag`, `lock`, `center` of `collider` | `body.mass`, `body.fast`, … |
| `body` in 2D | `body2d` |
| `light` without `pos` | `pos = [0, 1, 0]` is written down, where it stood before |
| `group = "a/b"` | `name = "a/b/…"` and the empty objects `a` and `a/b` |
| `set.house.set.oven.glow` | `set."house/oven".glow` |
| `[[vehicle]]` | `vehicle` on its body, one child with `wheel` for each wheel |
| `[[sound.emitter]]` with `on` = one object | `sound` on this object |
| `parts.of(e, "x")`, `parts.add`, `parts.remove` | `e:get("x")`, `e:add`, `e:drop` |
| `scripts/parts/x.luau` | `scripts/components/x.luau`, runs through `old_part` |
| `"hand"`, `"hand_left"` in `e:attach`, in the `bone` of a `[[nav.spot]]` and in `on` of a cutscene | `"hand_r"`, `"hand_l"`: the grip of the hand |
| `"hand_r"`, `"hand_l"` at the same places | `"bone:hand_r"`, `"bone:hand_l"`: still the bone at the wrist |

Three keys have a new name, because `start` and `play` are now functions: `start` of `mover` and of `clip` is `begin`, `play` of `clip` is `mode`, `"loop"` or `"once"`.

`old_part(Drum)` at the end of `scripts/components/drum.luau` lets a part of the old form run as a component, with `self.e`, `self.o`, `new`, `state` and `restore`. Functions called `start`, `enable`, `disable`, `touched` or `listen` need another name, and so does a key that is called like a function.

A script that still asks `skald/parts` for a door, for example in a package, finds the old names there too.

Where a script asks for a part of something that can be missing, such as `parts.of(ev.by, "health")`, the new line asks for the thing first: `ev.by and ev.by:get("health")`. `.name` only becomes `.path` where a scene has an object with this path, a table of your own keeps its `name`. If several objects have the name in `world:find("gate")`, the scene script gets the whole path of the one it meant.

A package keeps its form and goes on working. `look_at` names each one that is still in the old form.

`skald upgrade --undo` takes the upgrade back as long as you did not change its files.

**Games that players saved before the upgrade lose the state of old parts.** They still load, but a thing with a part starts anew: its door is as in the scene, its health is full. `skald upgrade --objects` says so before it writes, and so does `--dry`. So upgrade between two versions of a published game only if that does no harm.

A part whose name an object already uses gets `part_` in front: `parts.light` becomes `part_light`. What a program cannot decide is listed in `look_at`: scenes that a program writes, a hand whose name comes from a variable, `parts.on` in scripts, tables that a script puts together while running.

## Commands

The editor, the command line and agents use the same commands: `skald object move flag --to taxi`. Every command that changes something knows `--dry`, which only says what would change. While the editor or `skald dev` runs, `skald edit undo` takes it back. Before anything is written, the scene and everything that uses a changed prefab is read once with the change. If that gives an error, the files stay as they were.

An address says which objects are meant:

| Address | Means |
|---|---|
| `taxi/lamp_l`, `lamp_l` | This object. The end of a path is enough while only one object fits |
| `taxi/*`, `taxi/**` | Its children, everything below it. `*` and `**` alone count from the top |
| `tag:tree`, `model:lamp`, `has:light` | All with this tag, model or component |
| `street.toml:12` | The object that is written in this line, also in a scene that does not load |

`object move`, `copy`, `align`, `spread`, `vary`, `group` and `delete` take several addresses: `skald object delete lamp_1 lamp_2`. `object keep` takes one, since every object has its own place in the running game. They are looked up in the open scene, or in the one given with `--scene`. `--scene prefabs/car` changes the prefab itself, and `/` is its `[root]`.

| Command | What it does |
|---|---|
| `object list [WHAT]` | Path, prefab, components, file and line. Parts of prefabs are only counted, `--full` lists them. Without `WHAT` also a line for every `[[place]]` and the total of the scene |
| `object get WHAT [KEY]` | What is written, all values with the line they come from, the place below the parent and in the world |
| `object add` | `--parent`, `--name`, `--prefab`, `KEY=VALUE …`. It stands behind the last child of the same parent |
| `object shape KIND` | A visible `cube`, `sphere`, `cylinder`, `capsule`, `plane` or `ramp` with a collider: `object shape cube pos=0;0;4 scale=2;1;3`. `--parent`, `--name`. See [Simple shapes](editor.md#simple-shapes) |
| `object set WHAT KEY VALUE` | Also `KEY=VALUE …`, `*2`, `+0.5`. A value that is the same as the default or the prefab is not written |
| `object unset WHAT KEY` | The default or the value of the prefab counts again |
| `object rename WHAT NAME` | Everything below and every key that names it follows. `scripts` lists the lines of scripts to look at |
| `object move WHAT` | `--to PARENT`, `--root`, `--before`, `--after`, `--file`. It keeps its place in the world, with `--keep local` its numbers |
| `object copy WHAT` | `--count 5 --step 1;0;0`, `--to PARENT`. The step is measured like `pos`. Copies name their own parts |
| `object align WHAT x` | Lines objects up with the first one, `--to low`, `middle` or `high`: `skald object align lamp_1 lamp_2 lamp_3 z`. It counts the box around the models, with everything below an object |
| `object spread WHAT x` | Leaves equal gaps between objects of any size, the two outer ones stay. With `--gap 0.5` the first stays and the others follow in the order they are named, `skald object spread crate_1 crate_2 y --gap 0` stacks them |
| `object ground WHAT` | Sets objects down onto the terrain or the model below them, up to 60 m, and lifts what sank in by up to half a metre. Several come down as a pile, with everything below them. The scene is measured as it is in the files, `lamp=0.5` says the metres instead |
| `object vary WHAT` | `--turn 180 --scale 0.2`: each object is turned and sized a little differently, starting from its present values. The same `--seed` gives the same result |
| `object group WHAT NAME` | A new empty object at the origin of the common parent, with the objects below it |
| `object delete WHAT` | With everything below. A part of a copy goes into `without`. `references` lists who still names it |
| `object keep WHAT` | Writes place, turn and scale of the running game into the file |
| `component list`, `add`, `remove` | `skald component add lamp light power=3` |
| `component new NAME` | Writes `scripts/components/NAME.luau`, with `--like driver` a copy of that script |
| `prefab make WHAT NAME` | Moves the object with everything below into `prefabs/NAME.toml`. The copy that stays keeps its name and place |
| `prefab variant PREFAB NAME` | A prefab that starts as `[root]` with `prefab = "PREFAB"` |
| `prefab changes WHAT` | Values, left out and added objects in which a copy differs. Its name, `pos`, `rot`, `at`, `ground` and `active` do not count |
| `prefab apply WHAT [KEY]` | Writes them into the prefab, `--to` names one farther up. `instances` counts the copies that change with it |
| `prefab revert WHAT [KEY]` | Takes them back |
| `prefab unpack WHAT` | Puts the objects of the prefab in the place of the copy, `--all` also those of the prefabs inside |
| `scene list`, `format`, `split` | The files of a scene. `format` puts children behind their parents, `split` keeps an object and everything below in one file |

`changed` in the answer names every key with its old and new value, file and line. An empty `key` is a new or deleted object, `file` and `order` say that it was moved, `text` that only spaces or comments changed.

With `--in pause` ten of them change the blocks of a menu instead, see [Screens as files](screens.md#commands).

`skald object` lists the commands, `skald object move --help` explains one, and agents find the same under the tools `object`, `component`, `prefab` and `edit`. `skald merge-file --install` lets git merge scenes object by object, see [Command line](cli.md#skald-merge-file).
