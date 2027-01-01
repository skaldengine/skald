# Scripting

Game rules are written in [Luau](https://luau.org). A scene loads `scripts/<scene>.luau`, which has to exist, and the engine calls three functions if they exist:

```lua
function start() end      -- once; may wait
function tick(dt) end     -- every frame, before movement and physics
function draw() end       -- every frame, afterwards: draw the interface
```

Units are metres, seconds and degrees. y is up, forward is −z, right is +x. Vectors are Luau's native `vector` with `.x`, `.y` and `.z`, created with `v3(x, y, z)`. Inside option tables such as `world:spawn{ pos = … }` a list `{ x, y, z }` works too. Fields and method arguments need a real vector.

Each scene load starts with a fresh script state. Only [`store`](#store) survives. A script that runs for three seconds without yielding is stopped with an error.

Options are passed as tables. Unknown option names are errors.

This page names everything a script can call, by object. A subject with a page of its own has its names here and the details there. [Building blocks](building-blocks.md) lists the ready-made modules that save you from writing most of this yourself, and the [cookbook](cookbook.md) has short finished answers.

| You want to | Look at |
|---|---|
| wait, repeat, do things one after the other | [Coroutines and time](#coroutines-and-time) |
| react to something | [Events](#events) |
| find, make or remove things, ask what is where | [`world`](#world) |
| move or change one thing | [Entities](#entities), [Characters](#characters) |
| read keys, move the camera, slow down time | [`cam`, `input`, `time`](#cam-input-time) |
| draw numbers, bars and buttons | [`ui`](#ui) |
| hear something | [`audio` and `music`](#audio-and-music) |
| keep something for the next start | [`store`](#store) |
| find a way, hide, make noise | [`nav`](#nav) |
| drive, race, fly | [Cars and planes](#cars-and-planes) |
| play with others | [`skald/net`](#skaldnet) |
| find a mistake, see it line by line | [Stopping a script](debugging.md) |
| see while typing what there is | [Completion in your editor](completion.md) |

### The smallest script

`skald new mygame --kind thirdperson` brings a scene `start` with a hero and a crystal. This is a whole script for it, in place of the one that comes with it: the hero walks, the camera follows, and the crystal can be taken. The line `crystal = { text = "Touch" }` in the scene belongs to the old game, take it out.

```lua
-- scripts/start.luau
local camera = require("skald/camera")
local hero, crystal = world:find("hero"), world:find("crystal")

function start()
    world.fade = 0
    camera.yaw = hero.yaw
    fade_to(1, 1)
    print("the picture is there")
end
function tick(dt)
    local way = dir_of(camera.yaw) * input.y + dir_of(camera.yaw - 90) * input.x
    hero.vel = way * 3
    camera.follow(hero, nil, dt)
    if crystal.alive and dist(crystal.pos, hero.pos) < 1.2 then
        crystal:remove()
        store.taken = (store.taken or 0) + 1
    end
end
function draw() ui:text(40, 60, `Taken {store.taken or 0} times`, { size = 30 }) end
```

`world:find` answers with an entity of the scene file by its name. `start` waits inside `fade_to` while `tick` already runs. The number in `store` is still there at the next start of the program. `skald state` shows what `print` wrote.

## Coroutines and time

```lua
go(function()
    wait(1.5)
    boss:play("roar")
    wait_for(function() return boss.clip ~= "roar" end, 5)
    tween(0.8, function(k) world.fade = 1 - k end)
end)
```

| Function | Effect |
|---|---|
| `go(f, …)` | Run `f` alongside everything else, what follows are its arguments. Returns a handle. After `handle.who = e` it ends by itself as soon as the entity `e` is gone. |
| `stop(handle)` | End it |
| `wait(s)` | Wait in game time, so slow motion counts |
| `wait_real(s)` | Wait in real time |
| `wait_for(f, max)` | Wait until `f()` is true, at most `max` seconds. Returns the value or nil. |
| `tween(s, f)` | Call `f(k)` every frame while `k` runs smoothly from 0 to 1 |
| `tween_real(s, f)` | The same in real time |
| `freeze(on)` | Hold everything that runs so far, `wait_real` included. Meanwhile the functions of `on_tick` get 0 as the real time that passed. For menus. |

`wait` and its relatives only work inside `go` or `start`.

## Events

`on(name, f)` subscribes and returns a function that unsubscribes. `emit(name, data)` sends an event of your own.

| Event | Fields | When |
|---|---|---|
| `anim` | `who, name, value` | A [marker](animation.md#events) in an animation clip is reached |
| `done` | `who, clip` | A clip has ended |
| `pair` | `name, a, b, what` | [Two characters](moves.md#two-characters) met (`meet`), are through (`done`) or were interrupted (`apart`) |
| `say` | `who, sound, text, secs` | A character begins to speak, see [Faces](faces.md#speech) |
| `hit` | `who, target, key, pos, dir` | A blade touches a character. `key` is what `attack` returned. |
| `step` | `who, pos, force, on` | A foot touches the ground. `on` is the entity under it, nil for terrain: wood sounds different from snow. |
| `ignite`, `doused`, `burnt` | `who, by, pos, value` | A thing [catches fire](materials.md#fire) (`by` = the thing that lit it, nil for anything else), goes out before its time, or has burnt down. `value` = how much of it is burnt, 0–1 |
| `splash` | `who, pos, speed, size` | A body falls into the water. `speed` in m/s, `size` = its radius in metres |
| `lightning` | `pos, distance, ground` | [Lightning](weather.md#in-scripts) flashes, `ground` = it struck the ground |
| `thunder` | `pos, distance, volume` | Its thunder arrives |
| `traverse` | `who, what, value, speed` | A character with [traversal](traversal.md#skaldtraverse) changes its state |
| `region` | `name, here, view` | A camera entered a [region](land.md#regions) of the landscape (`here` = true) or left it, `view` = which one of a split screen, from 1 |
| `crash` | `who, with, speed, pos, normal` | A [car](cars.md#entitycar-in-scripts) hit something. `with` is nil if that is no entity |
| `honk` | `who, pos` | A car of the [traffic](traffic.md#in-scripts) honks |
| `part` | `who, name, thing, speed` | A part came off a car |
| `thrown` | `who, pos, speed` | The rider was [thrown off](cars.md#thrown-off) a motorcycle |
| `lap` | `who, lap, time, best` | A car finished a [lap](racing.md), `best` = it was its fastest |
| `sector` | `who, sector, time, gap` | It finished a part of the lap, `gap` = seconds to the best time, nil if there is none yet |
| `surface` | `who, name, pos, value` | In [2D](2d.md#water): something goes through the surface of a water, `value` = how fast |
| `fact` | `name, old, value` | A [fact](quests.md#facts) has changed |
| `zone` | `name, here` | A [zone](scene-format.md#zone-parts-of-a-large-world) is complete (`here` = true) or about to leave (false) |
| `arrived`, `blocked`, `stuck` | `who, pos` | A character sent with [`e:go_to`](ai.md#walking-ego_to) is there, or cannot get there |
| `hop` | `who, name, pos, value` | It begins a jump or a ladder on its way. `name` is the kind, `value` the seconds it takes. |
| `door` | `who, name, pos` | The [door](ai.md#navdoor) `who` begins to open or has closed, `name` is `"open"` or `"closed"` |
| `suspicious`, `spotted`, `lost`, `calm`, `heard` | `who, by, pos` | [Senses](ai.md#senses) |
| `sim` | `name, id, kind, pos, count` | Something happened in the [simulation](simulation.md#scripts) |
| `refused` | `what, why` | With [several players](simulation.md#several-players): the server did not do what this one wanted to change in the simulation |
| `setting` | `key` | The player changed an [option](settings.md) |
| `focus` | `on` | The window has come to the front, or left it. A game can open its pause here. Not in tests and in games without a window |
| `language` | `now` | The [language](texts.md) of the texts has changed |
| `menu` | `open` | A [menu](settings.md#skaldmenu) opened or everything is closed again |
| `saving`, `saved` | `slot`, with `saved` also `auto` | Right before and after a [save](saving.md) |
| `tape` | `name, data` | A [recording](matches.md#tape) comes past a note |
| `draw` | | After the game's own `draw()`, for modules that draw on top |

[Physics](physics.md#in-scripts) adds `touch`, `enter`, `leave`, `break`, `collapse`, `crack`, `rip`, `snap`, `bump`, `fall`, `rest`, `rise` and `drop`.

The modules below add `damage`, `dodged`, `stagger`, `death`, `clip:<marker>`, `skipped`, `quest`, `quest_done` and [`ride`](riding.md#functions). All events of all modules are in [one table](#events-of-the-modules).

```lua
-- scripts/start.luau
local off = on("step", function(e)
    if e.who.name == "hero" then fx:burst{ kind = "dust", pos = e.pos, count = 4 } end
end)
on("lever", function(e) print("lever", e.on) end)   -- an event of your own
emit("lever", { on = true })
off()                                               -- no more dust
```

`emit` calls everybody who listens at once, in the order in which they subscribed, and comes back when all are through. A listener cannot wait. If something takes time, start it there with `go`.

## Maths and helpers

| Function | Result |
|---|---|
| `v3(x, y, z)` | Vector, missing parts are 0 |
| `UP` | `v3(0, 1, 0)` |
| `flat(v)` | `v` without its height |
| `dist(a, b)` | Horizontal distance |
| `lerp(a, b, t)`, `clamp(x, a, b)`, `smooth(t)` | |
| `damp(a, b, rate, dt)` | Approach `b` independently of the frame rate |
| `wrap(deg)` | Angle in −180…180 |
| `yaw_to(a, b)` | Yaw that looks from `a` to `b` |
| `dir_of(yaw)` | Direction as a vector |
| `turn(e, yaw, rate, dt)` | Turn an entity towards `yaw`, at most `rate` degrees per second |
| `rand(a, b)` | Random number, default 0…1 |
| `math.random(a, b)` | Whole number from `a` to `b`, with one value from 1 to it, without one 0…1 |
| `v2(x, y)` | `v3(x, y, 0)`, for [2D](2d.md) |
| `print(…)` | Shows up in `skald state` and in the log, which keeps the last 200 lines |
| `require(name)` | `scripts/<name>.luau`, a module of the engine (`"@skald/menu"` or `"skald/menu"`) or a script of a [package](packages.md#which-file-counts) (`"@lanterns"`, `"@lanterns/night"`) |
| `tr(key, values, text)` | Text in the present language, see [Texts](texts.md) |
| `facts.name` | What is [true in the story](quests.md#facts) |
| `on_tick(f, order)`, `on_draw(f, order)` | For modules: run `f` before the `tick` or with the `draw` of the scene script. Smaller `order` comes first. `f` of `on_tick` gets `dt` and the real time that passed. Both return a function that ends it. |
| `folder(name)` | Names of all TOML files in a folder of the game, sorted: `folder("weapons")` |
| `data(path)` | Read `<path>.toml` from the game folder as a table |
| `pass(text)`, `fail(text)` | In [bots](#bots): the test is over and went well, or did not. The first verdict counts |

### Names of files

A game names its files from its own folder, with `/` between the folders on every system: `data("weapons/axe")`, `model = "props/barrel"`. Only files of the game and of its [packages](packages.md) can be named. A name with `..` in place of a folder, one that begins with `/`, one with a drive or a `\` is refused with a sentence that says so. The same holds for a file or folder in the game that is a link to somewhere else, except for [large files](#large-files-elsewhere): copy what it points to into the game. This goes for scripts, scenes and every other file of a game, including the shaders one shader includes. Maps from Tiled and LDtk may write `../` as long as the way stays inside the game.

#### Large files elsewhere

While you make a game, its models, motions, skies, sounds, textures and volumes may lie somewhere else, for example on another disk or in a folder that two games share. Make `models/`, `motions/`, `skies/`, `sounds/`, `textures/` or `volumes/`, or something in one of them, a link to that place. A height map (`.hgt`) beside `game.toml` may be a link, too. Playing, testing and the editor follow these links.

[`skald build`](shipping.md) does not. A finished game brings its own files along, so it names the links and stops, until the files themselves lie in the game. A [package](packages.md) cannot have links either, and what the editor renames, moves or deletes has to lie in the folder of the game.

Files from anywhere on the computer come in with [`skald import`](importing.md), which copies them into the game.

`rand`, `math.random` and `os.clock` use the world's own generator and clock, so recordings stay valid. `math.randomseed` does nothing.

## Scenes and music

| Function | Effect |
|---|---|
| `fade_to(value, s)` | Move `world.fade` to 0 (black) or 1. Waits. |
| `change_scene(name, s)` | Fade to black in `s` seconds (0.8) and load a scene. It does not wait: what follows the call still runs |
| `play_music(name, vol, fade)` | Cross-fade to a looping track, defaults 0.7 and 2.5 s. `nil` fades out. |

## `world`

| Member | Meaning |
|---|---|
| `world.env.<key>` | Read and write [environment values](scene-format.md#env-light-weather-look) |
| `world:mood(name, secs)` | Blend to a [mood](picture.md#moods), `nil` = back to that of the scene |
| `world:env_here(key)` | The environment value at the camera, with all moods. `world.env` leaves them out. |
| `world:env_pin(path, value)` | What `skald set env.…` calls: sets a value such as `"grade.tint"` in the scene and keeps moods from covering it. The old value releases it. |
| `world.mood_name` | The mood a script or cutscene has set, `""` = none |
| `world.weather`, `world.sky` | [Weather and time of day](weather.md#in-scripts), in scenes that have them |
| `world.fade` | Brightness of the image, 0 = black |
| `world.fire_power`, `world.fire_lean` | Power of the scene's `[fire]`, and how far wind blows it to the side per metre of height, a vector without `y` |
| `world.scene` | Name of the scene, read only |
| `world.version` | `version` of `game.toml`, `""` if there is none, read only |
| `world.decides` | False in a program that has joined a [server](networking.md): what happens in the world is decided there |
| `world:find(name)` | Entity or nil |
| `world:all(what)` | List of entities with this tag or this model. Without argument: all of them |
| `world:copies(model, pos, radius)` | How many scattered copies of a model there are, optionally only around a place. Counts `[[scatter]]` without `collide`, whose copies are not entities |
| `world:spawn{ … }` | Create an entity. Takes the same keys as [`[[entity]]`](scene-format.md#entity-a-thing). With `prefab = "camp"` it places a [prefab](scene-format.md#prefab-a-group-of-things-as-one) and returns an entity that carries everything fixed in it: move or remove it, and the rest follows. Characters and loose bodies are free. Ropes, joints, vehicles, volumes and cloths come along: what is tied to the world in the file of the prefab is tied to that entity. `[[decal]]` only shows where a scene places the prefab. Its keys are `prefab`, `name`, `pos`, `rot`, `scale` and `ground`. |
| `world:ground(x, z, y)` | Height of the terrain or of the race track on it, whichever is higher: what a ray straight down finds if nothing else stands there. With `y`, the height of whatever carries at `y` or below: a bridge if the point is above it, the terrain under the bridge otherwise. |
| `world:spline(name)`, `world:ground_kind(x, z)`, `world:region(pos)`, `world:plants(pos, radius)`, `world:cut_plant(id)` | Roads, ground and plants of a [landscape](land.md#in-scripts) |
| `world:dig(pos, radius, depth, options)`, `world:dug(pos)` | [Dig](land.md#digging) into the ground of a landscape or pile it up |
| `world:water(x, z, y)` | `{ y, depth, flow, normal, name }`: water level, depth in metres, current as a vector, direction of the surface and name of the water. With `y` the water that counts at that height, if several lie above each other. nil where there is no water |
| `world:pool(name)` | A `[[water]]` of the scene, or a river, a lake or the `sea` of its [landscape](land.md), however far away. See [Water](#water) |
| `world:ledge(from, dir, { low, high, reach })` | The first edge in this direction, see [traversal](traversal.md#without-the-module) |
| `world:ripple(pos, size, power)` | Ring of waves on the water, `size` = radius of the impact in metres (0.3), `power` = 1 for a thrown stone. Characters, footsteps and bodies make their own |
| `world:rays(from, dirs, max, options)` | Many rays in one call, computed on several cores: feelers of a swarm, a radar, cover behind a hundred points. `from` is one point or as many as there are directions. With `points = true` the list holds points instead of directions, and each ray ends at its point. `radius` makes them spheres. The other options are those of `world:ray`. Returns columns: `dist[i]` (`max` if nothing was hit), `pos[i]`, `normal[i]` (zero if nothing was hit), `entity[i]` (only where there is one), and `free`, the number of rays that hit nothing. |
| `world:ray(from, dir, max, options)` | First hit as `{ pos, normal, dist, entity, plant, building }` or nil. `entity` is nil for terrain. `plant` is the id of a tree or rock of a [landscape](land.md#biomes), `building` that of a house of the [simulation](simulation.md). Characters are not hit. `options` is a table: `ignore = e` lets the ray through a thing, for example the one it starts in, `soil = false` leaves out the terrain, `loose = false` what lies around loose, `fixed = false` what stands fast, and `limbs = true` counts ragdolls and debris. |
| `world:load(scene, options)` | Change to another scene, see [below](#scene-changes) |
| `world:prepare(scene, options)` | Build a scene in the background and fetch its models and textures. `options` knows [`preload`](#models-for-one-visit) |
| `world.arrival` | After a seamless change what the last scene passed on, otherwise nil |
| `world.restored` | True if the scene comes out of a [save](saving.md) or a world that stays, and not from its file |
| `world.show_physics` | Draws [colliders, joints and cloth](physics.md#in-scripts) over the picture. Read and write, false |
| `world:near(pos, far, what)` | List of the entities within `far` metres, nearest first. `what` is a tag, a model or a name. Without it: everything that can move |
| `world:track_wet()`, `world:rate_car(name, changes)` | How wet the [line and the rest of the road](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md#weather-in-a-race) are, two numbers; [how fast a car is](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md#how-fast-is-a-car) |
| `world:track()` | The [race track](racing.md) of the scene or nil: `{ name, title, length, goal, closed, sectors, slots, corners }`. `goal` is the distance from start to finish, on a stage it is shorter than the road |
| `world:track_at(s, across)` | A place on it, `s` metres from the start and `across` metres from the middle (right is positive): `pos, yaw, half`, where `pos` lies on the road and `half` is half the width of the road there |
| `world:traffic()` | The [traffic](traffic.md#in-scripts) of the scene or nil: its cars, junctions and lights, and the way from one place to another |
| `world:zone(name)` | Is this [zone](scene-format.md#zone-parts-of-a-large-world) complete? |
| `world:shoot{ from, dir, range, … }` | Everything a shot hits, one after the other, characters too: [`world:shoot`](weapons.md#worldshoot). It hurts nobody |
| `world:pair(name, a, b, { speed, fade, hold })` | Two characters do something [together](moves.md#two-characters). Defaults 1, 0.14 and false. `hold` = true, `"a"` or `"b"`: both or one of them keep the last pose |
| `world:heat(pos, radius, secs)`, `world:heat_at(pos)`, `world:quench(pos, radius, much)` | [Fire](materials.md#fire): heat a place for so many seconds (4), ask how hot it is, put out what burns there. `much` 1 = all of it. `quench` returns how many things it reached |
| `world:joint{ … }`, `world:rope{ … }`, `world:volume{ … }`, `world:vehicle{ … }`, `world:cloth{ … }` | Make joints, ropes, volumes, vehicles and cloth, or find one by its name: [Physics](physics.md#in-scripts) |
| `world:slash(a, b, radius)`, `world:blast{ … }` | Cut ropes and cloth (radius 0.03 m), let something [explode](physics.md#in-scripts) |
| `world:gravity(v)`, `world:wind(pos)` | Gravity as a vector, with an argument it is set. The wind at a place in m/s |
| `world:overlap{ … }`, `world:sweep{ … }` | What a shape [touches](physics.md#in-scripts), and what it hits on its way |
| `world:fell_plant(id, push)` | Fell a tree of a [landscape](land.md#in-scripts) |
| `world:record_cars(seconds)`, `world:replay_cars(at)`, `world:recorded_cars()` | Record all cars (600 s, at most 3600) and [show it again](racing.md) |
| `world:quit()` | End the game |
| `world:random(a, b)` | Same as `rand` |

### Water

```lua
local harbour = world:pool("harbour")
harbour:spring("canal", 9)          -- let 9 m³/s in
wait_for(function() return world:water(0, -11).y > 2.35 end)
harbour:spring("canal", 0)
boat:sail(1, 0.3)                   -- ahead, slightly to starboard
```

| Member | Meaning |
|---|---|
| `pool.name` | |
| `pool.level` | Current height of the calm surface. With `sim`, the height at the edges of the sea or the level of the scene file |
| `pool.volume` | m³ of water in the computed area, nil without `sim`. In a landscape also nil while the camera is not near |
| `pool:tide(y, seconds)` | Raise or lower the level in so many seconds. With `sim` and `edge = "sea"` the tide comes in from outside |
| `pool:swell(k, seconds)` | Make the swell stronger or calmer: 1 = as in the scene, 0 = flat |
| `pool:sea(wind, seconds, dir)` | For water with [`sea`](scene-format.md#a-sea-made-by-the-wind): in so many seconds it is as high as this wind in m/s makes it. `dir` as in the scene. `pool:sea()` returns to the wind of the scene |
| `pool.sea_height` | From trough to crest in metres, mean of the higher waves of that sea, otherwise nil |
| `pool:spring(name, rate)` | Open or close a spring or drain, m³/s |
| `pool:shade{ … }` | Values for its [shader](shaders.md#water). `pool:shade{}` returns to those of the scene |
| `e:sail(power, rudder)` | Drive a boat: −1…1 astern and ahead, −1…1 port and starboard. Stays until the next call |
| `e:fly{ throttle, pitch, roll, yaw, flaps }`, `e.flight` | Fly a [plane](planes.md#in-scripts) and read its instruments |
| `e:moor(pos, slack)` | Tie a boat to a point with a rope of this slack in metres (0.5). `nil` casts off |

A model that no scene mentions has to be listed under `preload` in `game.toml` before a script can spawn it. If the game loads per scene (`load = "scene"`), list it under `preload` in the scene file, characters and materials too.

### Scene changes

`world:load("cave")` is a cut: the new scene begins from its file, only `store` and the music come along. The music plays on until the new scene chooses another. Loops of the old scene and its script fade out, unless the new one names them within a second. Call `world:prepare("cave")` some seconds earlier and there is no waiting.

The new scene runs for the first time one step after the change. Until then the last picture of the old scene stays, in a window and in `skald film`, in 2D and in 3D. So the first picture of the new scene already has everything that its `draw` and `on_draw` paint. Only a scene that still has to load shows black with a bar in between.

#### Models for one visit

What a player chooses is not known when the scene file is written: six cars out of twenty-five, the armour somebody wears. Name it with the change of scene:

```lua
local cars = { "coupe", "van", "racer" }
world:prepare("ring", { preload = cars })  -- optional, some seconds earlier
world:load("ring", { preload = cars })
```

- The names are those of [`preload`](scene-format.md#gametoml) in a scene file: models, characters, cars, prefabs, materials and `"weapons/*"`. A car brings everything along that its file names, wheels, calipers and loose parts too.
- They come on top of what the scene names itself, stay as long as the scene and go with it. This saves graphics memory only with [`load = "scene"`](scene-format.md#gametoml), because otherwise everything stays loaded.
- A plain `world:load("ring")` takes what `world:prepare` was told. If the two lists differ, the scene is built again with the list of `world:load`.
- A name that does not exist is an error that says so.
- A [saved game](saving.md), `skald restart` and the other players in a [network game](networking.md) get the same list.
- `skald build` packs every model and character that a script names in quotes, and all files in `cars/`, as soon as one script contains `preload =`. A name put together from pieces has to stand in quotes somewhere.

#### Without a cut

With `shift` in the second argument the change is seamless. The player walks from one scene into the next and sees nothing of it:

```lua
-- in the gorge, when the player enters the tunnel
world:prepare("cave")

-- in the middle of the tunnel, which exists in both scenes
world:load("cave", {
    shift = v3(-120, 4, 36),  -- what stood at p stands at p + shift in the new scene
    carry = { "hero" },       -- entities that come along with pose, speed and cloak
    data = { torch = true },  -- the new scene reads it as world.arrival
})
```

- Both scenes contain the same piece of tunnel, long enough that neither end is in view. `shift` leads from one to the other. In x and z it has to be a multiple of 0.25 m, so that textures continue.
- What the old scene painted with `draw` and `on_draw` stays until the new one has painted for the first time.
- Each name in `carry` exists in both scenes and is the same character. What it holds comes along by itself, with its effect, its collider and whatever hangs on that. Somebody who rides stays on the animal if `carry` names both.
- With [`remember = "all"`](saving.md#slots) it stands where it came through, not where it was when it last left that scene.
- Camera, fade, shaking, particles and sound carry on. Loops that the new scene does not name within a second fade out.
- `env` changes at once. Give both scenes the same light and fog at the seam and move on from there with the script.
- `world.arrival` is known when the script is read. In `start()`, leave position, camera and `world.fade` alone if it is set, but set the values of `skald/camera` such as `dist` as usual.
- If the scene is not ready in time, the picture waits. The log says what was missing.

## Entities

Read and write:

| Field | Meaning |
|---|---|
| `name`, `pos`, `yaw`, `visible` | `yaw` in degrees, 0 looks to −z, 90 to −x. A thing that is not visible keeps its collider |
| `scale` | One number |
| `glow`, `snow`, `tint` | As in the scene file. `tint` is a list of four numbers. |
| `dirt`, `dirt_color` | How [dirty](materials.md#dirt) it is, 0–1, and with what. Belongs to the saved game. |
| `dissolve` | 0 = solid, 1 = gone. The surface breaks up in patches. Below 0 it is evenly see-through instead, -0.6 = 60 %, for ghosts, and its shadow gets paler with it. |
| `power` | Power of the entity's light |
| `channels` | [Light channels](lights.md#channels) it listens to, a list of numbers |
| `mark` | 0–255: a number that a [shader over the whole picture](shaders.md#what-is-seen-there) can read, for outlines |
| `wet` | 0 = dry, 1 = soaked. Characters get wet in [rain](weather.md#what-gets-wet-and-white) and up to the waterline in water, and dry again. |
| `burnt` | How much of it is [burnt](materials.md#fire), 0–1. Setting it to 0 makes it new again. Belongs to the saved game. |
| `climb` | As in the scene file: true, false or nil |
| `fire`, `fire_tint`, `fire_lean` | Power of its fire, its tint as a vector, and how far it leans per metre of height |
| `team` | The [team](ai.md#senses) it belongs to, for the senses of others and for `nav:foes` |
| `speed`, `spin` | Of a [loose body](physics.md#in-scripts): m/s and rad/s as vectors |

`model` can be changed to another loaded model: `boss.model = "boss_angry"`. A character keeps its pose and movement, so both models need the same bones. List the second model under `preload`.

`e.net.<field>` are the values an entity [shares with other players](networking.md#thingname-shared-entities).

Read only:

| Field | Meaning |
|---|---|
| `id` | Its number, different for every entity of the scene |
| `alive` | False once it is removed. Any other field of a removed entity is an error, so ask this first if you keep entities in a table |
| `tags` | List of its tags |
| `parts` | What the scene file says under [`parts`](building-blocks.md#parts), as a table |
| `key` | The name under which a [save](saving.md) knows it |
| `forward`, `right`, `up` | Its directions as vectors of length 1 |
| `smooth_pos` | Like `pos`, but it glides over stairs instead of jumping from step to step. Use it for cameras |
| `burning` | Height of its flames, 0–1, 0 = no fire |
| `lit` | How bright the place is where it stands, 0–1, as the [senses](ai.md#senses) see it |
| `watched` | Metres to the nearest camera or player |
| `mass`, `asleep`, `broken`, `standing`, `holding`, `down` | [Physics](physics.md#in-scripts): kg, does it sleep, is it broken, which share of it stands, what it carries, does it lie on the ground |
| `car`, `flight` | Its [car](cars.md#entitycar-in-scripts) and the instruments of its [plane](planes.md#in-scripts), nil if it is none |

`tostring(e)` is its name and number, `crate#12`. Two values are equal (`a == b`) if they mean the same entity.

| Method | Effect |
|---|---|
| `e:remove()` | Take it away, with every object below it |
| `e:rotate(yaw, pitch, roll)` | Set the rotation |
| `e:teleport(pos, yaw)` | Move without a trace of motion; characters stop and settle, and let go of what they hang on |
| `e:push(velocity, spin)` | Add to the velocity of a loose body or a [car](cars.md#pushing-a-car) |
| `e:ignite(pos)`, `e:extinguish()` | Set it on [fire](materials.md#fire), at this place or at its foot, and put it out. `ignite` returns whether it burns now |
| `e:collider(on)` | Switch the collider off or on again. It comes back where the entity is now. A boat only loses its deck and goes on floating. |
| `e:paint{ material = "other", … }` | Exchange materials of this one entity. Every call replaces the whole list, so put all exchanges into one call; `e:paint{}` gives the old ones back. A material the model does not have is an error that names those it has. The wheels of a car are entities of their own, `spawn` with `paint` reaches them too |
| `e:shade{ melt = 0.5 }`, `world:shade("ice", { melt = 0.5 })` | Values for a [shader of the game](shaders.md#from-a-script), for this thing or for a material everywhere. An empty table gives those of `materials.toml` back, without one it only returns what is set |
| `world:compute("ripples", { hit = v3(0, 0, 1) })` | Values for a [`[[compute]]`](shaders.md#memory) of the scene. An empty table gives those of the scene back |
| `world:cell("ripples", x, y)` | The four numbers in a [cell](shaders.md#reading-cells-from-a-script) of a `[[compute]]`, as they were a few frames ago. `nil` until the graphics card has answered |
| `world:screen("ink", 1, 2)` | Fade a [`[[screen]]`](shaders.md#the-whole-picture) of the scene to this strength in so many seconds. With a table instead of the number: its values. Returns the present strength |
| `e:attach(other, where, offset, rot)` | Hang the entity on another one. A lamp made by a script needs [`pos` in its `light`](lights.md#in-scripts), otherwise it stays 1 m above the offset |
| `e:attach_like(body, like, own)` | Hang it on `body` the way `like` hangs on `own`: for a copy of something made of parts, such as a ghost car |
| `e:turn_to(x, y, z, w)` | Turn it, as a quaternion |
| `e:detach()` | |
| `e:smash(at, impulse, radius, speed)`, `e:crumble()`, `e:mend()` | Hit a [breakable thing](physics.md#things-that-break), break all of it, make it whole again |
| `e:kick(impulse, at)`, `e:force(newtons, at)`, `e:torque(newton_metres)` | A push in Ns. A force that acts as long as it is called every frame |
| `e:nature{ gravity, drag, spin_drag, lock, center, belt }` | Change these keys of its collider |
| `e:slide(way, { up, step, slope, snap, push })` | [Move it by hand](physics.md#moving-things-by-hand) and stop at walls. Returns `{ way, grounded, sliding, hits }` |
| `e:pin{ … }`, `e:unpin(name)`, `e:soft{ firm, air }`, `e:slash(a, b, radius)` | For [cloth](physics.md#in-scripts). `unpin` and `slash` return how many points came loose and how many triangles were cut |
| `e:wiper(pane, { reach = {0.1, 0.56}, swing = {0, 105} })` | This entity wipes the [rain](transparency.md#rain-on-glass) off a pane from now on, `e:wiper()` ends it |
| `e:light{ kind, power, … }` | Change some keys of its [lamp](lights.md), or give it one. Returns all keys. `e:light(false)` removes it. |
| `e:mist{ size, density, … }` | Change some keys of the [mist](scene-format.md#mist-from-a-script) it carries, or give it one. Returns all keys. `e:mist(false)` removes it. |

`where` is a bone name, `"weapon"` (becomes the character's weapon), `"hand_r"` or `"hand_l"` (the grip of the right or left hand, which closes around the thing), or nil for the entity's origin. `"hand"` and `"hand_left"` are older words for the two hands. `"bone:hand_r"` means the bone itself, at the wrist.

A fixed collider follows its entity when a script moves, turns or scales it. Rays and characters notice from the next frame on. It [carries characters](scene-format.md#what-characters-walk-on) that stand on it and pushes others aside. The position of a loose body belongs to the physics, so move one with `e:push`. A thing without a body that should stop at walls, glide along them and climb steps, such as a drone or a player of your own, moves with [`e:slide`](physics.md#moving-things-by-hand).

### Entities in 2D

In a scene with a [`[canvas]`](2d.md) an entity has these besides:

| Member | Meaning |
|---|---|
| `flip`, `flop`, `alpha`, `order`, `angle`, `size` | How the [sprite](2d.md#sprites-in-scripts) lies |
| `on_ground`, `wall`, `ceiling`, `slope`, `thin`, `drop`, `water`, `crushed`, `values` | What its [body](2d.md#bodies) touches |
| `e:has_clip(name)`, `e:sprite(…)`, `e:flash(color, secs)`, `e:squash(x, y)`, `e:outline(color, width)` | Sprites. `flash` lasts 0.12 s |
| `e:part(name, value)`, `e:bone_angle(name)` | [Figures of parts and bones](2d.md#figures-of-parts-and-bones) |
| `e:meets(other)` | Do the two touch? |

### Example: a door that opens for whoever comes near

```lua
-- scripts/start.luau
local gate = world:find("gate")
local shut, open = gate.pos, 0

function tick(dt)
    local near = false
    for _, e in world:near(shut, 3) do
        if e ~= gate and e.height > 0 then near = true end    -- only characters have a height
    end
    open = damp(open, if near then 1 else 0, 4, dt)
    gate.pos = shut + UP * 2.6 * open
end
```

The collider follows by itself, so nobody runs into a door that is up. The part [`door`](building-blocks.md#parts) does the same without a script.

## Characters

Further fields of entities with a `character`:

| Field | Meaning |
|---|---|
| `vel` | Read: current velocity. Write: wanted velocity. Walking and running follow from it. |
| `jump` | Set the upward speed |
| `grounded` | Stands on something. Read only |
| `ground` | The entity it stands on, nil on terrain and in the air. Read only |
| `sliding` | Slides down something too steep to stand on. Read only |
| `solid` | Collide with walls and others. Without it a character goes through both, but what lies under its feet still carries it: whoever falls dead on a bridge stays there. It does not climb onto anything that way |
| `sinks` | Without `solid`: only the terrain carries it, everything else it falls through. For a leap through rocks or somebody who vanishes into the floor. False |
| `hurtable` | Can be hit |
| `frozen` | Stop all movement and animation |
| `key_light` | Share of its [light like on a film set](picture.md#key_light-light-that-follows-a-figure), 1 = as in its file, 0 = off |
| `root_scale` | Scales the distance clips travel |
| `clip`, `clip_time` | Current clip and its time. `clip_time` of a character can be set, see [animation](animation.md#playing-clips) |
| `mirrored` | Left and right are exchanged in all poses from `anims/`, see [animation](animation.md#playing-clips) |
| `clip_speed` | Speed of the current clip, 1 if none is playing |
| `gravity` | How hard it is pulled down, m/s², default 19 |
| `accel` | How fast it reaches the velocity it wants, m/s², from its [file](scene-format.md#characters) |
| `low` | Share of its height that collides, 0.2 to 1, for crouching |
| `height`, `radius` | Its size in metres, 0 for things that are no characters. Read only |
| `heading` | Direction in degrees that the character is turning to. `turn()` sets it. |
| `state`, `motion` | Current state of its [`moves`](moves.md) and the recording that plays, nil in a resting state. Read only |
| `base_clip` | The clip of the resting pose. Read only |
| `effort` | How much it is out of breath, 0–1, from [walking and running](moves.md#weight-gaze-and-wounds). Read only |
| `slide` | How fast its standing foot slips over the ground, m/s. For finding [clips that do not fit](moves.md#why-does-it-do-that). Read only |
| `going` | What `go_to` does with it: `"waiting"`, `"going"`, `"hopping"`, `"there"`, `"blocked"` or `"stuck"`, nil without an order. Read only |
| `speaking` | True while it says something. Read only |
| `mounted`, `seated`, `rider`, `saddle` | What it rides, what it sits in, who sits on it, where its saddle is |

| Method | Effect |
|---|---|
| `e:play(clip, { fade, speed, start, hold })` | Play a clip, returns its duration. Defaults 0.14, 1, 0, false. `hold` keeps the last pose. `to`, `yaw`, `from`, `until`, `most` and `within` make it [arrive exactly](motion.md#arriving-exactly) somewhere. |
| `e:act(name, { way, to, yaw, push, at, … })` | Do something, such as `"dodge"`, with the clip that [fits best](motion.md#which-recording-fits). Returns its duration and its name. `e:acts(…)` lists all of them with their cost, `e:can(name)` says whether there are any |
| `e:stop(fade)` | Back to the resting pose, default 0.2 s |
| `e:base(clip)` | Change the resting pose |
| `e:enter(state)`, `e:param(name, value)` | Control the [`moves`](moves.md) of a character with recorded motion |
| `e:overlay(slot, clip, { fade, speed, weight })` | Put a clip on top of everything else, one per slot. nil takes it away. |
| `e:reach("hand_r", pos, { fade, weight, rot, to, round })` | Bring a hand to a place in the world and keep it there, or let it hold a [rail](moves.md#hands-on-things). nil lets go. |
| `e:fingers("hand_r", 1)` | Close a hand: 0 = stretched, 0.35 = loose, 1 = a fist. nil gives it back to the pose. A hand that holds an attached thing closes by itself. |
| `e:sheathe(true)` | The [scabbard](motion.md#a-weapon-that-moves-in-the-hand) stays on the weapon the way it lies there now, whatever the figure does. `false` lets go of it |
| `e:aim(target, { with, weight, fade, at })` | Turn [arms and chest](moves.md#aiming) so that what is in the hand points at an entity or place. Defaults `"hand_r"`, 1 and 0.15 s. nil ends it |
| `e:grip(point, { aim, line, up })` | The left hand takes hold of the thing in the right one. `point` is measured in the right fist: x along its stick, z towards the knuckles, y to the right. Far from the fist the hand carries from below, close to it it wraps around. nil lets go. `aim` turns the right hand until what it holds points along this direction of the world. `line` and `up` say which way that thing points and where its top is, in the same axes, normally `v3(0, 0, 1)` and `v3(1, 0, 0)`. Call it again when the direction changes. [`skald/shooter`](weapons.md) does this for guns. |
| `e:view{ pos, rot, fov, on }` | Hold a thing with a model in front of the eye, with its own field of view, for hands and weapons in first person. `rot` is `v3(pitch, yaw, roll)`. `on` is another thing in front of the eye that it sticks to, `view` the picture of a [split screen](building-blocks.md#skaldplayers) whose player holds it. It has to be named in every call. `e:view()` ends it. |
| `e.unseen` | Only shadow and reflection are left, for the own body in first person. Without rays a figure loses its shadow as well |
| `e:spot(point)` | Where a point of the model is in the world, also when it is held in front of the eye |
| `e:events(clip)` | Markers of a clip as `{ { t, name, value }, … }` |
| `e:look(target)` | Head and eyes follow an entity or a point. nil ends it. |
| `e:express(…)`, `e:say(…)`, `e:face{…}`, `e:shape(name)`, `e:hush()`, `e.speaking` | Expressions and speech, see [Faces](faces.md) |
| `e:hit(pos, impulse)` | Something strikes the character there with so many Ns. It flinches, staggers, goes down on a knee or falls, whatever [fits](physics.md#hits), and the answer says which: `"none"`, `"flinch"`, `"stagger"`, `"knee"`, `"fall"` |
| `e:flinch(v, pos)` | Send a jolt through the body, on top of any clip. `v` is direction and strength, 2 = a shove, 8 = a heavy blow. With `pos` the part of the body that is there gives way in its own manner |
| `e:strain{ tired, load, side, leg_l, … }` | How tired, laden and injured a person is, [visible](moves.md#weight-gaze-and-wounds) in bearing and gait. Only the values named change, `e:strain(false)` clears all. Returns all of them. |
| `e:bone(name)` | Position of a bone |
| `e:fits(low, at)` | Is there room for it at `at`, or where it stands, with this share of its height? Ask before it gets up |
| `e:blade()` | Start and tip of the blade |
| `e:attack{ radius, bone }` | From now on the blade hits, or a bone if given. Returns a number that comes back as `key` in the `hit` event. Each target is hit once. |
| `e:attack_end()` | |
| `e:turn(bone, yaw, pitch, roll)` | Rotate a bone of a creature |
| `e:traverse(…)`, `e:steer{…}`, `e:moving()`, `e:release()`, `e:grapple(rope)`, `e:grips()` | [Climbing, ropes and swimming](traversal.md#without-the-module) |
| `e:body(points, ups)` | Lay a creature's spine along these points, neck first |
| `e:mount(animal, seconds)`, `e:dismount(seconds, side)` | [Ride](beasts.md#riding) an animal with a saddle. Fields `mounted`, `seated`, `rider`, `saddle`. Also `e:reins(hands)` and `e:unseat(push)` |
| `e:sit(thing, o)`, `e:sit_aim(dir)` | [Sit](cars.md#getting-in) in a car or anything else that moves |
| `e:feet()` | Feet of an [animal](beasts.md#in-scripts). Fields `pace`, `stride`, `lead`, `swimming`, `flying` |
| `e:fall{ … }`, `e:strike(at, impulse, s)`, `e:rise()`, `e:stand(secs)`, `e:slack(bone, share)` | [Ragdoll](physics.md#ragdolls): fall, let a limb give way, get up again |
| `e:grab(item, { bone, at, force })`, `e:throw(velocity)`, `e:loosen(collider, mass)` | [Carry and throw](physics.md#in-scripts) loose things |
| `e:leaps()` | How often a character with [traversal](traversal.md#without-the-module) has jumped so far, from the ground or from one hold to the next |

What a character does by itself is in [Characters that think](ai.md):

| Method | Effect |
|---|---|
| `e:go_to(target, { speed, near, yaw, face, turn, accel, costs, hold, agent })` | Walk there around everything. `target` is a place, an entity or `{ leader, right, back }`. Defaults: `speed` 1.4 m/s, `near` 0.25 m, 1.5 m for an entity, `turn` 260 degrees per second, `accel` 5 m/s², `hold` false. Ends with `arrived`, `blocked` or `stuck` |
| `e:halt()` | Stay where you are |
| `e:senses{ … }`, `e:profile{ … }` | What it sees and hears, and how conspicuous it is itself |
| `e:knows(other)` | `{ who, aware, seen, pos, vel, since, light, part, how, level }`. `aware` 0–1, `since` seconds since it was last noticed, `level` `"calm"`, `"suspicious"` or `"spotted"` |
| `e:known(most)` | List of all it knows of |
| `e:tell(other, at, aware, ago)`, `e:forget(other)` | Put something into its head (`aware` 1) or take it out |

Between two frames the blade is tested as a swept area, so fast swings do not pass through a target.

`e:body` needs a character with [`body`](scene-format.md#free-body-creatures) in its file.

## `canvas`

Exists in every script, does something in [2D scenes](2d.md): the view, layers, tiles, rays, water and ways over the tiles.

| Member | Meaning |
|---|---|
| `canvas.active` | Is this a 2D scene? |
| `canvas.at`, `canvas.zoom`, `canvas.look`, `canvas.follow` | [Camera](2d.md#camera): place, magnification 0.05 to 20, look ahead, and whom it follows (an entity, a list, a name; only for writing) |
| `canvas.gravity` | m/s² downwards |
| `canvas:set{ … }` | Change keys of [`[canvas]`](2d.md#canvas) |
| `canvas:camera(n)`, `canvas:jump()` | One picture of a split screen, and a hard cut to where the camera wants to be |
| `canvas:view()` | Left, bottom, right and top edge of the picture in metres |
| `canvas:layer(name, { … })`, `canvas:air(n, { … })` | Change a [layer](2d.md#layer) or the [air](2d.md#air) |
| `canvas:splash(pos, width, speed)`, `canvas:shock(pos, { strength, size, secs })` | A wave on the [water](2d.md#water), a ring that bends the picture |
| `canvas:map(name)`, `canvas:way(from, to, { up, far })` | [Tiles](2d.md#maps-in-scripts), and a way over them |
| `canvas:within(middle, size, tag)`, `canvas:free(middle, size, except)` | Entities in a box, and is the box empty? |
| `canvas:join{ … }`, `canvas:cut(e)` | Make and cut a [`[[link]]`](2d.md#link) |

## `cam`, `input`, `time`

| Member | Meaning |
|---|---|
| `cam.pos`, `cam.target`, `cam.fov`, `cam.roll` | Where it is, the point it looks at, the height of the field of view in degrees, tilt in degrees |
| `cam.focus`, `cam.aperture` | Distance in focus, depth of field |
| `cam.lens` | Shape of the blur, a table with any of the keys of [`[camera.lens]`](picture.md#cameralens-blur) |
| `cam:focus_on(who, secs)` | Keep an entity, `"entity"` or `"entity:bone"` in focus, `nil` = no longer |
| `cam.sway`, `cam.squeeze` | Shake of a camera on the shoulder (0 to 1), anamorphic lens (1 = off, 1.6 = oval blur and streaks). `cam.squeeze` is the same as `cam.lens.squeeze`. |
| `cam.see_through` | Fixed things closer than this distance dissolve in the middle of the image. 0 = off. |
| `cam.see_plants` | The same only for what sways in the wind: trees, bushes, grass. It can reach further, up to an opponent, without walls and rocks giving way |
| `cam:mirror{ x, y, w, h }` | A second picture, reversed like a mirror, at this place as shares of the screen. Returns its camera; set `pos`, `target` and `fov` every step. `cam:mirror(nil)` takes it down. `cam.views` does not count it, and there is room for 4 pictures in all |
| `cam:split(n, …)`, `cam:view(n)`, `cam:hide(e, on)`, `cam.views` | [Split screen](building-blocks.md#skaldplayers): up to 4 pictures, the camera of one of them, what it does not show (or fades by a share, `cam:hide(e, 0.6)`), and how many there are |
| `cam:cut()` | A hard cut. Clears the image history. Call it after every jump, in the same frame: scripts that `wait` run after all `on_tick`, so a camera that moves in `on_tick` has to call it there. |
| `cam:shake(strength)` | On a split screen every picture shakes, `cam:view(2):shake(…)` only one |
| `input.x`, `input.y` | Movement, −1…1, forward is `y = 1` |
| `input.look_x`, `input.look_y` | Camera movement in degrees this frame |
| `input.pad` | True if a gamepad was used |
| `input.last` | What was used last: `"keys"`, `"pad"` or `"wheel"`, the [steering wheel](settings.md#steering-wheels) |
| `input.touch` | True while the stick and the buttons [on the screen of a phone](browser.md#on-a-phone) are shown |
| `input.pointer_x`, `input.pointer_y`, `input.wheel` | Mouse pointer in the units of [`ui`](#ui), `nil` while it is hidden, and wheel steps |
| `input:cursor(on)` | Show the mouse pointer. The mouse then no longer turns the camera. |
| `input:value(action)` | 0…1 for an action that is `analog`, otherwise 0 or 1 |
| `input.steer`, `input.steer_degrees`, `input.steer_range`, `input.steers`, `input:force{ … }`, `input.wheel_force` | A [steering wheel](settings.md#steering-wheels): how far it steers, nil while something else does, and the force it pulls with |
| `input:rumble(strong, weak, secs)` | Vibration, 0…1 for both motors. Without `weak` both are equal, without `secs` it lasts 0.15 s, at most 5 |
| `input:apart(on)`, `input:device(name)`, `input.connected`, `input.name`, `input.id` | [Several players](building-blocks.md#skaldplayers) at one computer |
| `input:seize()` | For menus: nobody else sees input for the rest of this frame. `input:consume()` without a name does the same |
| `input:pressed(action)` | Pressed in this frame |
| `input:down(action)` | Held |
| `input:answer(action, took, why)` | For `skald press`: `true` if your script took the key, `false` if it refused, and a sentence that says why, or a function that returns it. Costs nothing while nobody plays with commands |
| `input:consume(action)` | Use up a key press: `pressed` is false for the rest of this frame. |
| `time.now`, `time.dt`, `time.real_dt` | Seconds. `time.now` begins at 0 in every scene and after loading: put into `store` how long something still lasts, not until when. `time.real_dt` runs on in slow motion and is never more than 0.05, so it does not measure frame rates: [`--bench`](cli.md) does |
| `time.scale` | Slow motion, 0–4 |
| `time:hitstop(s)` | Almost stop the world for a moment |

Every game has the actions `attack, heavy, dodge, jump, lock, use, heal, sprint, pause, skip, block, left, right, up, down, walk`, and `menu_up, menu_down, menu_left, menu_right, menu_ok, menu_back, menu_prev, menu_next, menu_reset, menu_more, menu_click` for menus. [`input.toml`](settings.md#keys-inputtoml) changes their keys and adds new actions. Players can change all of them except those for menus.

## `audio` and `music`

| Method | Effect |
|---|---|
| `audio:play(name, { pos, vol, pitch, range })` | Play once. Defaults 1, 1 and 30 m. Without `pos` it is not placed in space. |
| `audio:loop(key, name, vol, fade, { pos, range })` | Start or adjust a loop. `vol = 0` fades it out. |
| `audio:hit(what, on, force, { pos })` | Footstep or blow, sounds by the surface it meets |
| `audio:stop_all(fade)` | End all loops |
| `audio:surface(on)` | Name of the surface of an entity or at a place |
| `audio:set(name, value)`, `audio:snapshot(name, weight, fade)` | Set a [value](sound.md#values-of-the-game), move the [mixer](sound.md#snapshotname-positions-of-the-mixer) |
| `audio:portal(name, open)` | Open or close a [portal](sound.md#soundportal-doors-and-windows), 0–1 |
| `audio:space()`, `audio:path(pos, size)`, `audio:heard(at)`, `audio:measure(secs)` | Ask what the [room](sound.md#scripts) is like, how a sound from a place arrives, what can be heard, and in a [test](sound.md#tests) how loud it was |
| `music:play(name, { fade, part })`, `music:part(name, { at, fade })`, `music:intensity(x)`, `music:sting(name)`, `music:stop(fade)` | [Music](sound.md#music) that follows the game. Fades 1, 0.4 and 2 s |
| `audio:voice(key, pos, vol)` | Play the [recording](dialogue.md#voices) of a line in the present language. Returns its seconds, nil if there is none. `audio:voice_stop()` ends it. |

Files are `sounds/<name>.wav`, `.opus`, `.ogg`, `.flac` or `.mp3`. A missing sound is a warning, not an error. If there are `name_1`, `name_2` and so on, they alternate. [Sound](sound.md#scripts) lists all calls and options.

## `ui`

Panels, buttons, images, icons and styled text in every script are on the page [Interface](ui.md). The methods here are the plain ones.

The screen is always 1080 units high and `ui.width` wide, whatever the resolution. Colours are `{ r, g, b, a }`. The list is emptied at the start of every frame.

| Method | |
|---|---|
| `ui:text(x, y, text, { size, color, align, spacing, shadow, outline, weight })` | `y` is the baseline, `align` 0, 0.5 or 1. Returns the width. Default size 22. `weight = 0.1` thickens the strokes, which helps text below size 16. `outline = 0.07` draws a dark edge, as a share of the size and at most 0.12, so that text can be read on any ground. Without it `text_outline` of [`ui.toml`](ui.md#text) counts, 0.04 in a new game. |
| `ui:measure(text, size, spacing)` | Width |
| `ui:wrap(text, size, max)` | List of lines |
| `ui:rect(x, y, w, h, color, radius, soft)` | |
| `ui:gradient(x, y, w, h, a, b, down)` | Vertical by default |
| `ui:ring(x, y, radius, thickness, fill, color, soft)` | `fill` 0…1. The edges are as sharp as the screen allows, `soft` is the width over which they fade, both inwards |
| `ui:line(x, y, x2, y2, thickness, color)` | With round ends |
| `ui:frame(x, y, w, h, thickness, color, radius)` | Outline, the thickness grows inwards |
| `ui:backdrop(k)` | Blur the game behind the interface, 0…1 |
| `ui:label(x, y, text, { style, … })`, `ui:size`, `ui:rows`, `ui:plain`, `ui:key`, `ui:style`, `ui:has_style`, `ui:has_icon` | Text with [styles, icons and keys](ui.md#drawing-by-hand), and questions about it. `y` is the upper edge |
| `ui:shader(name, x, y, w, h, values, o)` | A rectangle drawn by a [shader of the game](shaders.md#the-interface) |
| `ui:box`, `ui:image`, `ui:picture`, `ui:icon`, `ui:lines` | [Boxes, pictures and icons](ui.md#drawing-by-hand) |
| `ui:video(name, x, y, w, h, { … })` | [Plays a film](ui.md#films) from `videos/` with its sound. Returns `playing`, `paused`, `ended`, `time`, `length`, `failed` and `stop(fade)` |
| `ui:push{ … }`, `ui:clip(x, y, w, h)`, `ui:panel(pos, { … })`, `ui:pop()` | Move, turn and cut everything in between, or put it into the world |
| `ui:theme()` | `{ color, box }`: the named colours and boxes of `ui.toml` |
| `ui.language`, `ui.rtl` | Language of the texts, and does it run from right to left? |
| `ui:view(n)` | `x, y, w, h` of a picture of a [split screen](building-blocks.md#skaldplayers) |
| `ui:project(pos, view)` | `x, y, visible, ahead` of a point in the world. On a split screen `visible` also means inside that picture, `ahead` only in front of the camera |
| `ui:ray(x, y, view)` | The way back: start and direction of the view ray through a point of the screen, for `world:ray`. On a split screen it belongs to the picture that lies there, or to the one you name |

`ui:text` uses the font `text` of [`ui.toml`](texts.md#fonts). A game without that file has one font: the built-in one has capitals only, lower-case letters appear as small capitals. Or turn a TTF or OTF file into `font.png` and `font.json` in the game folder, with Python in the folder of the engine: `python scripts/font.py Cinzel.ttf path/to/mygame --weight 500`.

## `fx`

```lua
fx:burst{ kind = "sparks", pos = p, count = 40, vel = UP * 3, spread = 4, size = 0.01, life = 0.6, gravity = 9 }
local id = fx:emitter({ kind = "cinders", rate = 20 }, torch)
fx:play("stone_hit", { pos = p })
fx:stamp{ pos = p, dir = d, len = 0.5, width = 0.1, depth = 0.1, pack = 1 }
```

| Method | Effect |
|---|---|
| `fx:play(name, opts)` | Start an effect from `effects/` or from the library: [Effects](effects.md) |
| `fx:burst(desc)` | `count` particles at once |
| `fx:emitter(desc, follow)` | A lasting source with `rate` particles per second, returns an id |
| `fx:rate(id, n)`, `fx:color(id, c)`, `fx:shade(id, values)`, `fx:move(id, pos)`, `fx:stop(id)`, `fx:count()` | See [Effects](effects.md) |
| `fx:tracer{ from, to }` | A shot that is seen as a streak on its way. `speed`, `width`, `color` and `len` (metres) can be set. Close to the camera it stays two pixels thin, its tail fades. |
| `fx:trail{ who, color, life, from }` | A glowing trail behind the weapon of `who` until `fx:stop(id)`. `life` is how long it lingers, `from` how much of the blade near the hand stays dark, 0 to 1, `rise` how far it drifts up (0.25 m), `light` how much it lights around it (1). |
| `fx:bolt{ from, to, color, width, life, jag, light }` | A branching lightning bolt that lights its surroundings, `light = 0` turns that off |
| `fx:ring{ pos, from, to, width, life, color }` | A shock wave that runs along the ground from radius `from` to `to`. If both are equal it is a warning circle that fills up during `life`. |
| … `shader`, `values` | On `fx:tracer`, `fx:trail`, `fx:bolt` and `fx:ring`: a [shader of the game](shaders.md#ribbons) draws it |
| `fx:decal{ material, pos, dir, spin, size, cell, alpha, tint, glow, life, fade, fade_in, on }` | Lay blood, soot, cracks or runes onto what is there, or with `on` onto a thing or character. Returns a number. See [Decals](transparency.md#decal). |
| `fx:fade_decal(id, seconds)`, `fx:clear_decals(seconds, on)` | Let one decal or all from scripts fade, with `on` all that stick to this thing |
| `fx:decal_count()` | How many exist, with those of the scene |
| `fx:stamp{ pos, dir, len, width, depth, pack }` | Press a mark into the snow |

| Particle key | Default | |
|---|---|---|
| `kind` | `"dust"` | `dust`, `cinders`, `chunks`, `sparks`, `flames`, `spray`, or the name of any effect with one emitter |
| `pos` | 0 | |
| `count` | 10 | For `burst` |
| `rate` | 0 | Per second, for `emitter` |
| `area` | 0 | Half extents of the starting box |
| `vel` | `{0, 1, 0}` | |
| `spread` | 0.5 | Random speed in all directions |
| `size`, `grow` | 0.05, 1 | Size, and its factor at the end |
| `life` | 1 | |
| `gravity`, `drag`, `wind` | 0, 1, 0 | |
| `color` | white | `{r, g, b, a}`. Without `a` it is opaque |

For anything that lasts, collides or has a course of colors write an [effect](effects.md) instead.

## `store`

`store.name = value` keeps numbers, texts, true, false and tables of them, at most 100 inside each other, across scenes, deaths and restarts of the program. Assigning nil deletes the entry.

```lua
store.run = store.run or { number = 1, cards = {} }
store.run.number += 1                       -- kept
table.insert(store.run.cards, "cut")        -- kept
local run = store.run
run.number += 1                             -- kept too, also seconds later
```

What you read from `store` belongs to the saved game, and so does every table inside it. What you assign is copied: after `store.run = mine` a change of `mine` is not kept, so go on with `local run = store.run`.

- The keys of a table are 1, 2, 3 … without a gap, or names. For levels with numbers write `store.best["level " .. n]`.
- A vector, an entity or a function inside a table cannot be kept as it is. The log says once which one it was. Write a place as `{ p.x, p.y, p.z }` and an entity as its name.
- Names that begin with `_` or `ghost/`, and `store.facts`, belong to the engine. What you read there is a copy. Set facts with [`facts`](quests.md#facts).
- Changes arrive at the end of the picture, at the latest when the game is saved or the scene changes. A table with thousands of entries that a script holds on to without reading it from `store` again can take a second.

## `skald/camera`

```lua
local camera = require("skald/camera")
function tick(dt) camera.follow(hero, target, dt) end
```

| Member | |
|---|---|
| `follow(e, lock, dt)` | Third-person camera with collision. `lock` is an entity to keep in view, or nil. |
| `take_over(s, rest)` | Blend from the current view into following, default 1.2 s. `rest` is the aperture it ends with, 0 |
| `face(how)` | Where the following camera looks after a shot: `"shot"` = where the picture looks now, `"hero"` = where the figure looks |
| `turned(e)` | The view that `face` asked for as `yaw, pitch`, once, nil without one. For a camera of your own |
| `held` | Set to true while something else moves the camera: `follow` then does nothing |
| `shot{ … }` | A camera move between two points. Waits. |
| `fly(keys, { cut, start })` | A flight through many points on a smooth curve. Waits. |
| `yaw`, `pitch`, `dist`, `height`, `side`, `fov` | 0, 12, 4.2, 1.45, 0.35, 52 |
| `low`, `high` | Limits of `pitch`: −25 and 62 |
| `skip` | Set to true to end a running shot |
| `time` | Current time of a flight |

`shot` takes `from, to, look, look_to, fov, fov_to, time, cut, blend, clear, linear, roll, aperture, focus, pull`. `look` is a vector, an entity or a function. `time` is required. `blend` = seconds in which the game's own view turns into the shot, without a cut. `pull` = function that gets the time and returns the distance in focus. The keys mean the same as in [cutscene files](cutscenes.md).

## `skald/combat`

Health, poise, attacks with timing windows, dodging and hit feedback.

```lua
local combat = require("skald/combat")
local hero = combat.fighter(world:find("hero"), { hp = 100, poise = 16, team = "hero" })

on("damage", function(ev) print(ev.f.e.name, "lost", ev.amount) end)
on("death", function(ev) ev.f.e:play("die", { hold = true }) end)

function tick(dt)
    hero:update(dt, boss)
    if input:pressed("attack") and hero:ready() then
        hero:attack{ clip = "slash", damage = 12, turn = 360 }
    end
end
```

| Function | |
|---|---|
| `combat.fighter(e, { hp, poise, poise_regen, team })` | Poise defaults to 20 and recovers 8 per second. Members of one team cannot hurt each other. |
| `combat.of(e)` | Fighter of an entity |
| `combat.clear()` | Forget all fighters |
| `combat.damage(f, by, act, pos, dir)` | Deal damage without a blade, for example from an area attack |

| Method | |
|---|---|
| `f:attack{ … }` | Start an attack, see below |
| `f:action(state, clip, { speed, fade, hold, turn, invuln })` | Any other action. `invuln = { from, to }` makes the fighter untouchable in that window. |
| `f:choose(state, what, { way, to, yaw, push, at, … })` | The same, but the engine [finds the clip](motion.md#which-recording-fits): `f:choose("dodge", "dodge", { way = dir * 2.5, invuln = { 0.05, 0.35 } })` |
| `f:update(dt, target)` | Call every frame. Turns towards `target` while the action allows it. |
| `f:ready()` | May something new begin? |
| `f:heal(n)`, `f:dead()`, `f:reset()` | |

Fields: `hp`, `max_hp`, `shown` (follows `hp` slowly, for health bars), `poise`, `state`, `free`, `invuln`, `power` (damage multiplier). `state` is `"free"` when nothing is going on, `"attack"` during an attack and `"dead"` after death. `action` sets it to whatever you pass. The state `"stagger"` blocks `ready`, and `"scene"` is not reset when a clip ends.

| Attack key | Default | |
|---|---|---|
| `clip` | required | |
| `act` | – | Instead of `clip`: `"slash"` takes the [fitting one](motion.md#which-recording-fits) of all slashes. With `to`, `yaw` and `most` it gets there by the marker `on` |
| `damage` | required | |
| `poise` | = damage | Poise it takes. At 0 the target staggers. |
| `speed`, `fade` | 1, 0.12 | |
| `radius` | from the weapon | |
| `bone` | – | This bone hits instead of the weapon: `"jaw"`, `"paw_l"` |
| `turn` | 0 | Degrees per second towards the target |
| `stop`, `shake`, `knock` | 0.06, 0.3, 1 | Hit stop, camera shake, strength of the flinch |
| `swing`, `pitch` | `"swing"`, 1 | Sound of the swing. Give your game a sound of that name or set another one. |
| `sound` | – | Sound of the hit |

The timing comes from markers in the clip: `on` turns damage on, `off` turns it off, `free` allows the next action, `turn_off` stops turning. See [Animation](animation.md#events).

| Event | Fields |
|---|---|
| `damage` | `f, by, amount, pos, dir, act`. `amount` includes the attacker's `power`. |
| `dodged` | `f, by, act` |
| `stagger` | `f, by, act, push` |
| `death` | `f, by` |
| `clip:<marker>` | `f, value` for every marker of a fighter's clip |

## `skald/story`

```lua
local story = require("skald/story")
function tick(dt) story.update(time.real_dt) end
function draw() story.draw() end
```

| Function | |
|---|---|
| `say(who, text, secs, voice)` | Show a subtitle and wait. The duration depends on the length of the text if `secs` is missing. |
| `play(name, { background })` | Play [`cutscenes/<name>.toml`](cutscenes.md) and wait |
| `hook(name, f)` | Function for `event = "name"` in a shot |
| `letterbox(on)` | Black bars |
| `quest(id, text)` | Set the current task, also stored in `store.quest` |
| `finish(id)` | It is done. Sends `quest_done` |
| `silence()` | Take the present subtitle away |
| `update(real_dt)`, `draw()` | Call both every frame |

`story.active` is true during a cutscene, and `story.current` is the current task as `{ id, text, t }`. Drawing the task is up to you. For whole quests with steps, journal and markers see [Story](quests.md), for conversations [Dialogue](dialogue.md).

`draw` draws the bars and the ring for skipping. Subtitles appear by themselves. They follow what the player chose for [subtitles](settings.md#options-a-game-gets-for-free). `line_at(x, y, who, text, alpha, max_width, scale)` draws a line in the same way anywhere.

## `skald/menu` and `settings`

Ready-made menus, key symbols and the player's options are described in [Settings, menus and input](settings.md).

## `skald/crowd`

Characters that walk along paths, stop, greet and step out of each other's way. For those who find their own way, use [`e:go_to`](ai.md#walking-ego_to).

```lua
local crowd = require("skald/crowd")
crowd.walk(villager, {
    points = { v3(0, 0, 0), v3(8, 0, 3), v3(12, 0, 12) },
    speed = 1.3,
    start = 0.4,                                           -- where on the path, 0…1
    stops = { [3] = { secs = 4, clip = "wave" } },          -- stop at point 3 and wave
})
function tick(dt) crowd.update(dt) end
```

| Key | Default | |
|---|---|---|
| `points` | required | Points of the path, connected by a smooth curve. `y` only matters for `start` on a bridge or floor: give its height there. |
| `speed` | 1.3 | m/s |
| `ring` | false | Closed path. Otherwise walkers turn around at the ends. |
| `dir` | 1 | −1 walks backwards along the path |
| `start` | – | 0…1. Places the character there. Without it the character starts from where it stands. |
| `side` | random | Offset to the right in metres |
| `stops` | – | Per point: `{ secs, clip, look }`, duration, clip, look target |
| `done` | – | Called at the end of an open path |

Any other key is an error, also in a stop.

`crowd.walk` returns the walker, `crowd.next(walker, k)` is the next stopping point on its path. `crowd.drop(e)` ends the walk. `crowd.lens` (2.6) is the distance in metres that walkers keep from the camera, 0 turns it off.

## `sim`, `skald/overview`, `skald/builder`, `skald/charts`

Tens of thousands of things that act on their own, a camera from above, building and diagrams: see [Simulation](simulation.md#scripts).

## `skald/creature`

Moves [free-body creatures](scene-format.md#free-body-creatures) along a flight path. The body follows through the same curve and undulates.

```lua
local creature = require("skald/creature")
local dragon = world:spawn{ name = "dragon", character = "dragon" }
local flight = creature.fly(dragon, {
    keys = { { 0, v3(40, 14, 70) }, { 4, v3(0, 10, 45) }, { 8, v3(-45, 14, 60) } },
    length = 45,
    legs = { "leg_fl", "leg_fr", "leg_hl", "leg_hr" },
    jaw = "jaw",
})
function tick(dt) creature.update(dt) end
```

| Key | Default | |
|---|---|---|
| `keys` | required | `{ second, position of the head }`, at least two |
| `length` | 45 | Length of the body in metres |
| `wave` | 1.4 | Width of the undulation |
| `turns` | 2.2 | Waves along the body |
| `beat` | 1 | Speed of all movements |
| `bank` | 1 | How far the body leans into curves |
| `t` | first key | Starting time |
| `legs` | `{}` | Prefixes of bone chains `<prefix>_0` to `_2` that paddle. Turn wings and fins yourself with `e:turn` after `creature.update` |
| `jaw` | – | Bone that opens and closes |

The returned object has a writable `t`, the time on the path. `w.s` is how many metres the head has gone. `creature.at(w, s)` gives the point at path length `s`: `creature.at(w, w.s - 60)` lies 60 m behind the head. `creature.place(w)` puts the body there at once, `creature.drop(e)` ends the flight.

For a creature that goes where a player or a script decides, there is no path in advance. `creature.trail(e, { length, wave, beat, bank, legs, jaw, pos, yaw })` lays it out straight behind its head, and `creature.pull(w, head)` moves the head to a point, every frame. The body follows on the way the head took.

## `skald/beast`, `skald/pack`, `skald/mount`

Steering animals, and packs that hunt together: see [Animals](beasts.md#in-scripts). Riding on the ground, in the water and in the air: see [Riding](riding.md).

## `nav`

Exists in every script and answers in scenes with a [`[nav]`](ai.md#nav-in-the-scene-file) table. `nav.ready` says whether there is a mesh.

| Member | Meaning |
|---|---|
| `nav.ready`, `nav.busy`, `nav.agents`, `nav.clock` | Is there a mesh, is some of it being rebuilt, the sizes it knows, the clock of the scene as `{ hour, day }` |
| `nav:path(a, b, { agent, costs })`, `nav:next(a, b, agent)`, `nav:reach(a, b)`, `nav:outline(a, b, agent)` | A way as `{ points, length, whole }`, its next corner, is there one at all, and a rough one over a large landscape |
| `nav:spot(pos, agent)`, `nav:random(pos, radius)`, `nav:walk(a, b)` | The nearest place on the mesh, a random one, and how far one gets straight ahead (place, and was something in the way) |
| `nav:danger(pos, radius, cost, secs)` | Everybody avoids this circle. Defaults 5 and 4 s |
| `nav:door(name)`, `nav:open(name, from)`, `nav:close(name)`, `nav:lock(name, on)` | [Doors](ai.md#navdoor). `door` returns `{ open, locked, pos, entity }`, `lock` without `on` locks |
| `nav:timed_doors()` | The doors that have opening hours, a list of `{ name, hours }` |
| `nav:noise(pos, radius, who, { kind })` | Everybody with ears in `radius` metres hears it. `kind` `"noise"` |
| `nav:light(pos)`, `nav:sees(a, b)` | Brightness 0–1, is the line of sight free? |
| `nav:friends(a, b)`, `nav:foes(a, b)` | Make two teams friends, ask whether they fight |
| `nav:fly(a, b)`, `nav:clear(a, b)` | Ways through the [air](ai.md#nav-in-the-scene-file): points and do they arrive, is the straight line free? |
| `nav:seek{ … }`, `nav:cover{ … }`, `nav:spots(kind)` | [Good places](ai.md#finding-a-good-place-navseek), [cover](ai.md#cover), marked places |
| `nav:show(what)` | Draw `"mesh"`, `"paths"`, `"senses"`, `"places"`, `"cover"` or `"all"` over the picture |

## Cars and planes

`e.car` is nil for everything that is not a car. What you set stays set until you change it: full throttle is one line, not one per frame.

```lua
-- scripts/start.luau: a car that drives to the market by itself
local taxi = world:find("taxi")
local course = taxi.car:course({ v3(0, 0, 0), v3(40, 0, -10), v3(80, 0, 0) }, { level = 0.4, pace = 12 })
function tick(dt)
    if course and course:drive(dt) < 2 then
        course = nil
        taxi.car.throttle, taxi.car.brake = 0, 1
    end
end
```

| To | Members of `e.car` |
|---|---|
| drive | `throttle, brake, handbrake, clutch, steer, gear, auto, held, limiter, shift(by)` |
| let the car help | `help, abs, traction, stability, steer_help, guide(mode, view)` |
| use a steering wheel | `wheel_turn, lock_turn, direct, wheel_force, wheel_player` |
| read instruments | `speed, kmh, rpm, limit, boost, g, slip, slide, kick, angle, align, bang, airborne, shifted, abs_works, traction_works, draft, lean, fallen` |
| ask where it is | `pos, forward, right, up, vel, spin, turn, size, point(v), eyes, wheels, things, entity` |
| place and repair it | `place(pos, yaw, speed), grid(k), reset(), repair(), mend(share), puncture(wheel, secs), dirt, scratches, damage, wounds, frail` |
| fuel, tyres, parts | `fuel, tank, thirst, tyres, make_tyres, fit(name), rebuild(changes), built, rating(changes), spec(path, stock), make, title` |
| look after people and lamps | `inside, manned, sit(n, on), rider, lights, wipers` |
| race | `lap, sector, lap_time, best, last, total, wrong_way, along, across, off_track, clear_laps(), in_pit, stopping, pit(k), leave_pit()` |
| let it drive itself | `driver, wanted, course(points, options), ghost` |
| remember it | `state(), restore(t)` |

What each of them means is in [Cars](cars.md#entitycar-in-scripts), those for a race in [Racing](racing.md). `course` returns `{ left, off, length, lost, turning, pace }` with `course:drive(dt)` (metres left), `course:mind{ … }` and `course:at(s)`. For planes there are `e:fly{ … }` and `e.flight`, see [Planes](planes.md#in-scripts), for ships `e:sail`.

`world:traffic()` has `count, length, roads, cars, junctions, running, clock` and the functions `route, lane, light, clear, take`, see [Traffic](traffic.md#in-scripts).

## `settings`, `facts`, `language`, `tape`

| Member | Meaning |
|---|---|
| `settings:get(key)`, `settings:set(key, value)`, `settings:reset(what)` | [Options of the player](settings.md#settings-in-scripts) |
| `settings:groups()`, `settings:list(group)`, `settings:save_point()`, `settings:restore(point)`, `settings:stats()`, `settings:detect()` | For a menu of your own |
| `settings:actions()`, `settings:bind(…)`, `settings:unbind(…)`, `settings:reset_keys(…)`, `settings:clashes(…)`, `settings:key_name(…)`, `settings:listen(device)`, `settings:heard()` | Keys |
| `settings.language`, `settings.playstation`, `settings.pads` | |
| `facts.name`, `facts.group.name = value`, `facts()`, `facts:has(name)` | [What is true in the story](quests.md#facts): read, write, all of it as a table. `has` answers 1 for a fact, 2 for a group of facts, nil for neither |
| `language.now`, `language.source`, `language.all`, `language:set(code)` | The language of the [texts](texts.md), the one the game is written in, all there are |
| `tape:keep(secs)`, `tape:play{ ago, secs, speed, hide }`, `tape:stop()`, `tape:note(name, data)`, `tape:pose(e, ago)`, `tape:into(f)`, `tape.on`, `tape.time`, `tape.bytes` | The [last seconds](matches.md#tape) once more |

## `skald/net`

Needs a [`net.toml`](networking.md#nettoml). `local net = require("skald/net")` has:

| | |
|---|---|
| Who decides | `net.server, net.online, net.again, net.world, net.recording, net.can_talk, net.relay, net.room` |
| People | `net.me, net.persons, net.players, net.watchers, net.hearer, net.player(e), net.person(n, o), net.person_leaves(n), net.hands(), net.add_bot(name), net.kick(p, why, { ban }), net.pardon()` |
| Shared | `net.state`, `e.net.<field>`, `e.net.owner`, `net.move(f)`, `net.keep(e, t)`, `net.after(seconds, f)` |
| Messages | `net.on(name, f)`, `net.send(name, …)`, `net.send_as(p, name, …)`, `net.send_to(p, name, …)`, `net.send_near(pos, metres, name, …)` |
| Hits and sight | `net.rewind(p, f)`, `net.ray(from, dir, metres, without)`, `net.reveal(e, seconds, whom)` (1 s), `net.known_to(e)`, `net.knows(p, e)`, `net.see(metres)` (at least 5) |
| Games | `net.host{ … }`, `net.join(address, { … })`, `net.describe{ … }`, `net.leave()`, `net.invite()`, `net.find(f)`, `net.command(text)`, `net.stats(p)` |
| Voice | `net.talk(on)`, `net.voice_to(who)` |

All of it is explained in [Playing together](networking.md#skaldnet). In a game without a connection `net.server` is true and there is one player, so the same script serves both.

## Modules at a glance

`require("skald/…")` loads a module once. The second call returns the same table.

| Module | For | Page |
|---|---|---|
| `skald/player`, `move`, `view`, `players`, `panes` | Figure, camera, several people | [Building blocks](building-blocks.md#skaldplayer) |
| `skald/parts`, `who`, `health`, `spawn` | Doors, switches, coins, health, coming back | [Building blocks](building-blocks.md#parts) |
| `skald/phase`, `score`, `board`, `pointer`, `grid`, `deck`, `hand`, `beat` | Rules and displays | [Building blocks](building-blocks.md#skaldphase) |
| `skald/bag`, `goods`, `craft`, `shop`, `skills`, `level`, `status`, `act`, `whose`, `quick`, `map`, `hints`, `feats`, `codex` | Role-playing | [Building blocks](building-blocks.md#for-role-playing-games), [Story](quests.md) |
| `skald/ability` | Abilities with cooldown and cost | [Abilities](abilities.md) |
| `skald/combat` | Swords and fists | [above](#skaldcombat) |
| `skald/arms`, `skald/shooter` | Guns | [Weapons](weapons.md) |
| `skald/match` | Rounds, teams, ranking | [Matches](matches.md) |
| `skald/ai` | People and enemies that think | [Characters that think](ai.md) |
| `skald/camera`, `story`, `cutscene`, `dialogue`, `quests`, `subtitles`, `voice` | Telling a story | [above](#skaldstory), [Cutscenes](cutscenes.md), [Dialogue](dialogue.md), [Story](quests.md) |
| `skald/hud`, `journal`, `menu`, `glyphs`, `ui`, `motion`, `lines`, `earshot` | Displays and menus | [Interface](ui.md), [Settings](settings.md), [Sound](sound.md#sounds-to-see) |
| `skald/save` | Saving | [Saving](saving.md) |
| `skald/traverse` | Climbing, swimming, ropes | [Traversal](traversal.md) |
| package [`platformer`](2d.md#the-package-platformer), `skald/topdown` | 2D | [2D games](2d.md) |
| packages [`cars`](cars.md#the-package-cars) and [`racing`](racing.md#the-package-racing), `skald/fly` | Cars, races, planes | [Cars](cars.md), [Tracks](racing.md), [Planes](planes.md) |
| `skald/beast`, `pack`, `mount`, `creature`, `crowd` | Animals, monsters, passers-by | [Animals](beasts.md), [Riding](riding.md) |
| `skald/overview`, `builder`, `charts` | Building towns and factories | [Simulation](simulation.md#camera-tools-and-charts) |
| `skald/logic` | Conditions written as text, as in dialogues | [Dialogue](dialogue.md#conditions) |
| `skald/net` | Several computers | [above](#skaldnet) |

A `require` of something that is neither in `scripts/` nor part of the engine is an error that lists the modules there are.

## Events of the modules

These come only while the module is in use. Listen to them with `on(name, f)` like to those of the engine.

| Event | Fields | From |
|---|---|---|
| `moved` | `who, what, speed` | [`skald/move`](building-blocks.md#skaldmove) |
| `fall` | `who, height, speed, damage` | [`skald/traverse`](traversal.md#skaldtraverse). The one of the physics has only `who` |
| `door_moved`, `switched`, `used`, `entered`, `left`, `picked`, `bounced`, `clip_done`, `checkpoint` | see [Parts](building-blocks.md#parts) | Parts |
| `hurt`, `healed`, `died`, `back` | `who, by, amount, pos, dir, kind`; `who, amount`; as `hurt`; `who` | [`skald/health`, `skald/spawn`](building-blocks.md#health) |
| `joined`, `gone` | the entry of the list | [`skald/players`](building-blocks.md#skaldplayers) |
| `phase` | `name, before` | [`skald/phase`](building-blocks.md#skaldphase) |
| `score` | `key, value, change, who` | [`skald/score`](building-blocks.md#skaldscore) |
| `beat`, `missed`, `song_over` | `n, bar, song`; `note, song`; `song` | [`skald/beat`](building-blocks.md#skaldbeat) |
| `damage`, `dodged`, `stagger`, `death`, `clip:<marker>` | [above](#skaldcombat) | `skald/combat` |
| `ability` | `u, name, phase`, where `phase` is `start`, `cast`, `end` or why it broke off | [`skald/ability`](abilities.md#in-scripts) |
| `buff`, `shielded` | `u, name, on, by, secs`; `u, name, amount` | [`skald/ability`](abilities.md#buffs) |
| `fire` | `s, weapon, from, dirs, hits, n, ahead, spread` | [`skald/shooter`](weapons.md#skaldshooter) |
| `struck` | `s, e, weapon, pos, dir, damage` | It hit something that is no shooter |
| `blast` | `pos, by, weapon, radius` | |
| `hurt`, `down`, `rise` | `s, who, by, amount, armour, zone, pos, dir, weapon`; `s, by, weapon, zone, dist, assists, dir, pos`; `s` | |
| `leap`, `land` | `s`; `s, secs` | |
| `ride` | `s, ride, seat, on`, for [animals](riding.md#functions) `mount, who, rider, what` | |
| `ride_hurt`, `ride_wreck` | `ride, by, amount, weapon`; `ride, by, weapon` | [Vehicles](weapons.md#vehicles) |
| `match:join`, `match:leave`, `match:me`, `match:back`, `match:spawn` | `p` | [`skald/match`](matches.md#the-match-in-scripts) |
| `match:phase` | `phase, was, round` | |
| `match:score`, `match:win` | `team, p, points, why`; `team, why, over` | |
| `match:kill` | `p, by, assists, weapon, zone, dist, dir` | |
| `match:team`, `match:place` | `p, was, team`; `team, place, of` | |
| `match:bomb`, `match:flag`, `match:zone`, `match:ring`, `match:bounds` | `p, what, site, pos`; `team, p, what`; `zone, what, team`; `what, i, secs, last`; `p, out` | |
| `match:item`, `match:loot`, `match:ping`, `match:ranked`, `match:suspect` | `p, item, what`; `p, item, n, what`; `p, pos, kind`; `changes, board`; `p, why, text` | |
| `ai:<name>` | | [`skald/ai`](ai.md#events): `alarm, broken, call, caught_up, crime, deed, door, down, fallen, fight, gossip, greet, healed, hm, level, loose, order, pardon, phase, report, reset, say, scream, shop, shot, spot, talk, tell, up` and those of a trade |
| `pack`, `pack_growl`, `pack_howl` | `pack, mood`; `pack, who` | [`skald/pack`](beasts.md#skaldpack) |
| `race_finish`, `pit_stop`, `race_weather`, `series` | `who, place, time`; `who, time, tyres, stops`; `state, seconds`; `name, place, over, final` | [`@racing`](racing.md#the-package-racing) |
| `drift`, `drift_zone` | `who, points, chain, seconds, kept`; `who, title, points, stars` | [Drifting](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md) |
| `line`, `choice`, `talk`, `talk_end` | `who, name, text, key, talk`; `text, key, talk`; `talk, node`; `talk` | [`skald/dialogue`](dialogue.md#in-scripts) |
| `cutscene_end`, `skipped` | `name` | [Cutscenes](cutscenes.md) |
| `quest`, `quest_step`, `quest_done` | `id, text, state`; `id, step, text, state`; `id` | [`skald/quests`, `skald/story`](quests.md) |
| `item`, `bag`, `item_used`, `worn`, `dropped`, `box` | `id, count, change`; `bag, id, count, change`; `id, bag`; `id, slot, on, bag`; `id, count, bag`; `id` | [Role-playing](building-blocks.md#for-role-playing-games) |
| `recipe`, `crafted`, `traded` | `id, item, whose`; `id, count, item, whose`; `shop, item, count, money` | |
| `xp`, `level`, `skill`, `skill_points` | `change, level, whose`; `level, text, whose`; `id, level, whose`; `points, change, whose` | |
| `codex`, `feat`, `hint`, `place`, `waypoint`, `quick` | `id, title`; `id, name`; `id, done`; `id, name, scene`; `pos`; `id` | |
| `refused` | `act, why, text` | Buying, crafting and the like did not work. `text` is the sentence for the player |
| `menu`, `setting`, `saving`, `saved` | [above](#events) | |

## Bots

A bot is a script in `bots/` that returns a function. The engine calls it every frame and takes what it returns for the input: `x`, `y`, `look_x`, `look_y`, every action as `true` or a number, `steering`, `wheel`, `pointer_x`, `pointer_y`, `pad`, `touch`, and one table each for `keys`, `keys2`, `pad1` to `pad4`. It sees the same world as the scripts of the game and ends the test with `pass(text)` or `fail(text)`.

```lua
-- bots/touch.luau
-- scene: start
-- time: 40
return function(dt)
    local hero, crystal = world:find("hero"), world:find("crystal")
    if not crystal then pass("taken") return nil end
    local way = wrap(yaw_to(hero.pos, crystal.pos) - yaw_to(cam.pos, cam.target))
    return { look_x = clamp(-way, -4, 4), y = if math.abs(way) < 20 then 1 else 0 }
end
```

`skald test touch` runs it without a window. More in [Testing](testing.md#bots).

## How to check a script

```console
$ skald check                                 # reads all files, runs every scene for 3 seconds
$ skald eval "return world:find('hero').pos"   # asks the running dev mode
$ skald state                                 # what is running, and the last lines of print
$ skald test                                  # lets the bots play
```

In `skald dev` a changed script is read again as soon as the file is saved, and the scene begins anew. An error keeps the last picture on the screen with the file and the line. Correct the file, there is no need to start anything again.

A mistake ends only what made it: the `go` it happened in, or this one call of a function given to `on` or `on_tick`. Everything else of the same step still runs, also the physics, and what players sent arrives. A server started with `skald host` writes the message down and goes on.

### When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `the script runs for more than 3 s: probably an endless loop without wait()` | `while true do … end` without a pause, or far too much work in one call | `wait(0)` in the loop, inside `go` |
| `'vel' cannot be read: the entity no longer exists` | A variable still holds something that was removed | Ask `e.alive` before |
| `'crate' is not a character` | A field or method that only characters have, on a thing | Look at the table under [Entities](#entities) |
| `require("x"): … is missing. Included modules: …` | A mistake in the name, or the file is not in `scripts/` | The list shows what there is |
| `'…' does not name a file of the game: write its path from the folder of the game, …` | The name leads out of the game, has a drive or a `\` in it | See [Names of files](#names-of-files) |
| `'…' is reached through a link that leads out of …` | A file or folder of the game is a link to another place | Copy the file into the game. Only [large files](#large-files-elsewhere) may lie elsewhere |
| `world:shoot: unknown key 'power'. Allowed: from, dir, range, …` | Options are checked by name | Take one of the list |
| `this scene has no [nav] table, so nobody can look for a way. Add [nav] to the scene file` | `nav:` or `e:go_to` without a mesh | Add `[nav]` |
| An error with `attempt to yield` | `wait` in `tick`, `draw` or an event | Put it into `go(function() … end)` |
| `attempt to index nil with …` | `world:find` found nothing | Compare the name with that in the scene file |
| Values set in `tick` flicker | Two scripts or a module set the same one | Let one of them do it. `camera.held = true` stops [`skald/camera`](#skaldcamera) |
| `tick` works, but slower on slow computers | A step without `dt` | Multiply by `dt`, or use `damp` |
| Something happens twice after a while | `on` was called in `tick` | Call it once, at the top of the file or in `start` |

## What a script costs

All scripts of a scene run one after the other on one core. [`skald perf scripts`](performance.md) names the lines that take longest. Three habits keep it cheap:

- `world:all` and `world:near` in `tick` build a new list each time. Keep what stays the same in a variable at the top of the file.
- One call of `world:rays` with a hundred directions is spread over several cores, a hundred calls of `world:ray` are not. At most 100,000 rays fit into one call.
- What nobody sees may think less often: `if e.watched > 60 then return end`.
