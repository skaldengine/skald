# Physics

Loose things fall and collide, characters go limp and get up again, walls break where they are hit, cloth hangs in the wind. All of it is described in text files, reacts to scripts, and gives the same result for the same recording. A scene that uses none of it pays nothing.

Not everything that moves needs this page. Characters walk with their own capsule, see [`skald/move`](building-blocks.md#skaldmove) and [AI](ai.md). Doors, lifts and platforms on a fixed way are [parts](building-blocks.md#parts), and what a script steers itself moves with [`e:slide`](#moving-things-by-hand). Things to drive for their own sake are [cars](cars.md). 2D scenes have joints and forces of their own, see [2D](2d.md).

The lab scene shows everything on this page: `skald --game lab play --scene physics`.

## The first falling things

This works in a new game from `skald new mygame --kind empty`, which has a model `cube` of one metre with its origin at the bottom. Put three of them, smaller, at the end of the scene:

```toml
# scenes/start.toml
[[object]]
name = "box_a"
model = "cube"
pos = [1.6, 0, -1]
scale = 0.6
body = { mass = 40 }        # kg. Without a body the thing is fixed
collider = { shape = "box", size = [0.5, 0.5, 0.5], offset = [0, 0.5, 0] }
[[object]]
name = "box_b"
model = "cube"
pos = [1.7, 0.65, -1]
scale = 0.6
body = { mass = 40 }
collider = { shape = "box", size = [0.5, 0.5, 0.5], offset = [0, 0.5, 0] }
[[object]]
name = "box_c"
model = "cube"
pos = [1.95, 2.5, -1]
rot = [20, 0, 30]
scale = 0.6
body = { mass = 40 }
collider = { shape = "box", size = [0.5, 0.5, 0.5], offset = [0, 0.5, 0] }
```

`size` holds half edges, before `scale`. `offset` moves the box to the middle of the model. When the scene begins, `box_b` settles on `box_a`, and `box_c` drops onto both and tumbles off.

A script can push them, and hears when they hit something:

```lua
-- scripts/start.luau, at the end
on("touch", function(ev)
    if ev.a and ev.speed > 2 then print(`{ev.a.name} hit something at {math.floor(ev.speed)} m/s`) end
end)
go(function()
    wait(4)
    world:find("box_a"):kick(v3(80, 60, 0))     -- Ns: 100 Ns against 40 kg are 2.5 m/s
end)
```

After four seconds the lowest box jumps out of the pile, and what lay on it falls. An impulse divided by the mass is the change of speed, that is the only sum you need for `e:kick`, `e:strike` and the `impulse` of all events.

## Loose bodies

An [object](objects.md) with a `collider` and a `body` is loose, `body = { mass = 40 }` says how heavy it is in kg. In a scene of [the older form](objects.md#beside-the-old-form) it is an `[[entity]]` with a `mass` above 0. More keys for `collider`. `fast`, `gravity`, `drag`, `spin_drag`, `lock` and `center` belong into the `body` of an object, and into the `collider` of an `[[entity]]`:

| Key | Default | |
|---|---|---|
| `shape = "hull"` | – | The convex hull of the model, no `size`. Models that a script creates with it must be listed in `[physics] hulls`. |
| `material` | `""` | Name for [sounds and dust](#sounds-and-dust), such as `"stone"`. Things that break use their `kind` if it is empty. |
| `friction`, `bounce` | 0.8, 0.18 | `bounce` 1 jumps back to the same height. Fixed things have 0. |
| `layer` | – | A layer from `[physics]` |
| `fast` | false | For arrows and cannon balls: never passes through anything between two frames |
| `gravity` | 1 | Share of the gravity: 0 floats, −0.1 rises like a balloon |
| `drag`, `spin_drag` | 0.15, 0.4 | How strongly air slows the flight and the spin, per second |
| `lock` | `[]` | Axes of the world along which a loose thing never moves: `x`, `y`, `z`, `turn`, `turn_x`, `turn_y`, `turn_z` |
| `center` | middle of the shape | Centre of mass in the axes of the thing. Low down, a figure always rights itself. |
| `belt` | – | Fixed things and shapes that are a part of a body: the surface runs like a conveyor belt, m/s in the axes of the thing. It carries loose things and characters, characters only while the thing itself stands still. |
| `carries` | false | Characters stand on it although it weighs less than 25 kg. Planks of a `[[rope]]` with `box` always do. |

Characters kick light things aside and push heavy ones. From 25 kg on, a loose thing stops them and carries whoever stands on it.

```toml
[physics]
gravity = [0, -9.81, 0]
steps = 1               # calculation steps per frame, 2 for very fast or very high piles
iterations = 4          # more makes chains and towers stiffer
debris = 600            # at most this many fragments lie around, the oldest small ones fade first
debris_time = 25        # seconds a small fragment stays after it has come to rest, 0 = forever
far = 0                 # loose things further from every camera than this wait, see below
hulls = ["crate"]       # models a script creates with shape = "hull"
layers = { ghost = ["fixed", "soil"] }   # own layers and what they collide with
```

`far = 120` saves time in large worlds: what still falls, swings or slides more than 120 m from every camera stops where it is and goes on with the same speed as soon as somebody comes near or something pushes it. Vehicles, ragdolls and soft bodies always go on. On a split screen every camera counts. In a [game with rollback](networking.md) and on a server without a picture nothing waits.

A layer may list `fixed`, `soil`, `loose` (cars too), `limbs`, `debris`, `characters` and other layers of the scene.

## Joints

`[[joint]]` connects two entities, or one entity with the world.

```toml
[[joint]]
name = "door_hinge"
kind = "hinge"
a = "door"              # what moves: an entity, or "guard/hand_r" for a bone
b = ""                  # what it hangs from, empty = the world
at = [-0.5, 0, 0]       # pivot in the axes of a
axis = [0, 1, 0]
limit = [-100, 0]       # degrees
friction = 4
```

| Key | Default | |
|---|---|---|
| `a`, `b` | – | What moves, and what it hangs from. Empty `b` = the world |
| `at`, `axis` | `[0, 0, 0]`, `[0, 1, 0]` | Pivot and axis in the axes of `a` |
| `kind` | `"ball"` | `hinge`, `slider`, `ball`, `fixed`, `spring`, `rope` |
| `to` | – | Only spring and rope, which need `to` or `b`: the other end, in the axes of `b` or in the world |
| `limit` | – | `[smallest, largest]`: degrees for hinges, metres for sliders, twist for balls |
| `swing` | – | Balls: how far they tilt, degrees |
| `length` | distance at the start | Of springs and ropes. A script can change it at any time: a winch, a grappling hook, a lift |
| `target`, `speed` | – | Motor of hinges and sliders: degrees or metres, or degrees and metres per second |
| `stiffness`, `damping` | 60, 8 | Of motors and springs, in Nm per radian and Nm per rad/s, or N per metre and N per m/s |
| `force` | 0 | The motor never pulls harder, Nm or N. 0 = unlimited |
| `friction` | 0 | Nm or N |
| `strength` | 0 | Tears at this force in N, 0 = never. A thing of 100 kg pulls with 981 N. |
| `contacts` | false | Do the two still collide with each other? |

When the thing that holds a joint breaks, the joint stays on the fragment it was fixed to.

`[[rope]]` builds ropes, chains and hanging bridges from links. Every link is an entity with the rope's name as tag.

| Key | Default | |
|---|---|---|
| `model` | – | One link, lying along x, centred on its origin. Without a model the rope is invisible. |
| `from`, `to` | `[0, 0, 0]` | Ends in the world, or in the axes of `a` and `b` |
| `a`, `b` | – | Entities or `name/bone` at the ends |
| `loose` | false | The end at `to` hangs free |
| `link` | 0.2 | Distance between two joints, more than 0.02 |
| `slack` | 1.03 | Length compared with the distance of the ends, at least 1 |
| `radius`, `box` | 0.02, – | Round link, or a plank with half edges |
| `mass` | 0.4 | Per link |
| `twist` | 0 | Every second link is turned by this many degrees, 90 for chains |
| `pair` | 0 | Two joints side by side at this distance keep a bridge level |
| `damping`, `strength`, `material`, `scale` | 0.6, 0, –, 1 | |

A rope that tears or is cut at one link falls apart into two halves, and each keeps hanging from its own end.

## Vehicles

There are two kinds of things on wheels:

| | `vehicle`, this section | `car = "…"`, see [Cars](cars.md) |
|---|---|---|
| Take it for | things that roll along: a cart, a mine wagon, a trolley, something towed or pushed | things that are driven for their own sake: races, chases, a car or truck the player steers |
| What it is | any loose object, a ray under it for each wheel | a data sheet: engine, gearbox, tyres, brakes, wings, damage, sound, tyre marks, driver |
| Cost of one | one ray per wheel and step | about 0.25 ms per frame |
| Breaks | into pieces like any other body | loses parts, gets scratches |

Rule of thumb: if somebody sits at a steering wheel, take a car. If it only has to roll, take a vehicle. Both can stand in one scene and bump into each other. What flies has [`plane`](planes.md), what floats has [`boat`](scene-format.md#boats-and-things-that-float).

`vehicle` puts a loose object on sprung wheels. Every wheel is a ray with a spring and tyre friction. If the body breaks, the wheels roll away. If a script removes it, they go with it.

```toml
[[object]]
name = "cart"
model = "cart_body"
collider = { shape = "box", size = [0.7, 0.3, 1.4], offset = [0, 0.7, 0] }
body = { mass = 300 }
vehicle = { power = 4000 }      # N, all wheels together

[[object]]
name = "cart/front_left"
model = "wheel"
pos = [-0.8, 0.4, -1.1]         # the middle of the wheel, from the cart
wheel = { radius = 0.4, steer = true }

[[object]]
name = "cart/front_right"
model = "wheel"
pos = [0.8, 0.4, -1.1]
rot = [180, 0, 0]               # turned round for the other side
wheel = { radius = 0.4, steer = true }

[[object]]
name = "cart/back_left"
model = "wheel"
pos = [-0.8, 0.4, 1.1]
wheel = { radius = 0.4 }

[[object]]
name = "cart/back_right"
model = "wheel"
pos = [0.8, 0.4, 1.1]
rot = [180, 0, 0]
wheel = { radius = 0.4 }
```

Every wheel is an object below the vehicle. In a scene of the older form all of it stands in one table that names the thing it carries, `body`, and lists the wheels:

```toml
[[vehicle]]
name = "cart"
body = "cart_body"      # an entity with collider and mass
power = 4000            # N, all wheels together
wheel = [
  { model = "wheel", at = [-0.8, 0.4, -1.1], radius = 0.4, steer = true },
  { model = "wheel", at = [0.8, 0.4, -1.1], radius = 0.4, steer = true, turn = 180 },
  { model = "wheel", at = [-0.8, 0.4, 1.1], radius = 0.4 },
  { model = "wheel", at = [0.8, 0.4, 1.1], radius = 0.4, turn = 180 },
]
```

One wheel. `model`, `at` and `turn` are for the older form, an object has `model`, `pos` and `rot` for that:

| Key | Default | |
|---|---|---|
| `model` | `""` | Its axle lies along x. Without a model the wheel is invisible. |
| `at` | `[0, 0, 0]` | Middle of the wheel in the axes of the body |
| `radius` | 0.35 | m |
| `steer` | false | Turns with `steer` of the script |
| `drive` | true | false = only rolls |
| `turn` | 0 | Turns the model around the upright axis, degrees: 180 for the other side |

`[[vehicle]]` has these keys, and so has the `vehicle` of an object. `body`, `name` and `wheel` are for the older form:

| Key | Default | |
|---|---|---|
| `body` | – | The entity that drives, with a collider and a mass |
| `name` | `""` | For `world:vehicle(name)`, which also takes the name of the body |
| `wheel` | – | List of wheels, see above |
| `power`, `brake` | 3000, 6000 | N, all wheels together |
| `angle` | 32 | How far the steering wheels turn, degrees |
| `travel` | 0.15 | How far a wheel moves on its spring, m |
| `stiffness` | 40 | Of the springs, 40 = cart, 100 = racing car |
| `damping` | 0.4 | 0 = bounces for long, 1 = not at all |
| `grip` | 1.4 | Of the tyres |
| `roll` | 0.03 | Rolling resistance as a share of the weight, 0 rolls forever |

## Volumes

`[[volume]]` is a room that reports who enters and leaves, and in which other forces can rule.

| Key | Default | |
|---|---|---|
| `shape`, `size` | `"box"`, – | `size` is always needed: three half edges, or `[radius]` for `"sphere"` |
| `pos`, `rot`, `name` | `[0, 0, 0]`, `[0, 0, 0]`, `""` | Middle, turn in degrees, name for scripts and events |
| `only` | `[]` | Only things with one of these tags count |
| `gravity` | – | Instead of the gravity of the scene |
| `wind` | `[0, 0, 0]` | m/s, on top of the wind of the scene. It pushes loose things, cloth, boats, planes, columns of smoke and the models that [effects](effects.md) throw |
| `pull` | 0 | Towards the centre, m/s², negative = away |
| `swirl` | 0 | Around the upright axis, m/s |
| `drag` | 0 | Slows everything down, per second |
| `fade` | 0.2 | Share of the edge where the effect runs out |
| `on` | true | |

## Ragdolls

Every character can fall. The engine measures the limbs from the skin and builds bodies and joints from the skeleton, for humans, four-legged animals and chains of bones. Muscles keep pulling towards the animation, so nobody collapses like a sack.

People catch themselves: while they fall, both hands go to the place on the ground where the body is about to land, the elbows give way on impact, and the head stays off the ground. In a fall to the side the lower arm takes the weight, the upper one comes across in front of the chest, and trunk and head bend away from the ground. In a fall backwards the back rounds, and the arms go out to both sides, almost straight, so that nobody lands on an elbow. Once down, they lower the trunk and then the head before the muscles give in. High in the air the arms row. The dead (`limp = 0`) do not, `catch` decides otherwise.

A hard blow with `e:strike`, or the edge of a `world:blast`, also pushes the whole body: 180 Ns against a man of 85 kg are 2 m/s. For a moment the feet have little grip, so the movement graph picks steps that catch up with the body. From `knock` on it is a fall.

```lua
guard:fall{ vel = v3(0, 3, -6) }                    -- thrown
guard:fall{ limp = 0 }                              -- dead
guard:strike(hit.pos, hit.dir * 25)                 -- only the part that was hit gives way
guard:strike(hit.pos, hit.dir * 180)                -- it also costs steps
guard:rise()                                        -- gets up from any position
guard:stand(0.4)                                    -- back into the running movement, even in mid-air
guard:slack("arm_l", 0.95)                    -- a wounded arm hangs while everything else goes on
```

`e:stand(seconds)` blends out of any position without a clip for getting up. The momentum stays and the character can be steered at once: somebody who is hurled away catches themselves in the air. On the ground use `e:rise()`, it looks like getting up.

`e:slack(bone, share)` takes this share of the strength (1 if left out) from a bone and everything below it, until you give it back with `share = 0`. 0.3 is tired, 0.95 is a lame arm. The limb swings, hits walls and hangs down while the animation goes on. It lasts through falling and getting up. Without a bone it is the whole body except the hips. A character with slack limbs costs as much as a ragdoll and is never simplified in the distance.

`e:fall` takes any of these keys:

| Key | Default | |
|---|---|---|
| `vel` | – | m/s, on top of the movement |
| `impulse`, `at` | – | A push in Ns at a point of the world |
| `tone` | 0.55 | Strength of the muscles at the start, 0 = limp at once |
| `limp` | from `[ragdoll]` | Strength that is left at the end, 0 = dead |
| `catch` | true unless `limp` is 0 | Hands go to the ground |
| `rise` | from `[ragdoll]` | Gets up this many seconds after coming to rest |

A `[ragdoll]` table in `characters/<name>.toml` changes what was measured:

| Key | Default | |
|---|---|---|
| `power` | 1 | Strength of the muscles |
| `limp` | 0.05 | How much of it is left on the ground |
| `knock` | 0 | Falls by itself when something pushes it by this many m/s, 0 = only when a script says so |
| `stagger` | 1 | Share of a blow that pushes the whole body, 0 = only the limb gives way |
| `rise` | – | Gets up this many seconds after coming to rest |
| `rise_back`, `rise_front` | built in | Clips for getting up |
| `material` | `"flesh"` | For sounds |
| `part.<bone>` | measured | `radius`, `mass` (share), `power` (Nm at 80 kg), `twist`, `side`, `bend` (degrees, `[from, to]`) |

### Hits

`e:hit(pos, impulse)` is one call for everything between a pebble and a hammer. The impulse in Ns, divided by the weight of the character, is the speed the whole body would get; where it strikes and how fast that is decide what happens.

```lua
on("hit", function(ev)
    local what = ev.target:hit(ev.pos, ev.dir * 60)      -- a sword: about 60 Ns
    if what == "knee" or what == "fall" then ev.target:attack_end() end
end)
```

| Reaction | |
|---|---|
| `flinch` | On top of any movement. A blow to the head throws the head back, one to the shoulder turns the trunk, one to the belly folds it, an arm is knocked aside, a leg gives way |
| `stagger` | Costs steps: the body is pushed and the feet have to catch up |
| `knee` | A hard blow to a leg: down on that knee, and up again after 1.7 s. It does not walk meanwhile. Clips called `knee_l` and `knee_r` in the character's file replace the built-in ones |
| `fall` | Becomes a [ragdoll](#ragdolls). Somebody on one knee falls when they would otherwise stagger |

`[hit]` in `characters/<name>.toml` sets the limits, in m/s. 0 means never:

| Key | Default | |
|---|---|---|
| `flinch` | 1 | Strength of the flinching, also of `e:flinch` |
| `stagger` | 0.5 | |
| `knee` | 1.1 | Legs only |
| `fall` | 2.6 | Whoever falls gets up by themselves only with `rise` in `[ragdoll]` |
| `unseat` | 0 | Falls out of the saddle. 3 is a good value for a lance |
| `head`, `arms`, `legs` | 1.5, 0.6, 1.2 | How much more or less a hit counts there |

With recordings of people being hit, name them in the same file, and each hit plays the one that goes where the blow pushes, [found by the engine](motion.md#which-recording-fits):

```toml
[act.flinch]
clips = ["hit_light_*"]
mirror = true              # a blow from the left is one from the right with sides swapped
[act.stagger]
clips = ["hit_heavy_*"]
mirror = true
```

`[act.knee]` works the same way. A recorded flinch only plays while no other clip runs, so nobody is stopped in the middle of an attack by a pebble. The calculated flinch comes on top, weaker, which makes two hits with the same recording look different. Without these entries, or if no recording goes in the direction of the blow, everything is calculated.

Drivers and climbers only flinch, riders too unless `unseat` is set, and so do animals unless it makes them stagger or fall. `e:strike` remains the call for a limb that should hang loose for a moment.

## Things that break

`breakables.toml` and all files in `breakables/` list models that can break. The engine cuts them into fragments while cooking: real pieces with inner faces, held together by bonds. A hit tears the bonds around it. What loses its hold falls, and what has to carry too much gives way after a moment.

A blow that is too weak leaves damage behind, and the next one needs less. From about a third of what a bond can take, the crack is visible: the pieces move a few millimetres apart exactly where they will break later, a little dust trickles, and scripts hear `crack`. A wall that carries too much creaks and opens the same way before it comes down. `e:mend()` closes the cracks. The sound and dust are those of `[[break]]` in [`impacts.toml`](#sounds-and-dust), only fainter.

### My first breaking wall

This works in a new game from `skald new mygame --kind empty`, which has a model `cube` of one metre. Any other closed model does it too.

First say that the model can break, in a new file `breakables.toml`:

```toml
[cube]
kind = "stone"
pieces = 60
inside = "ground"       # what the broken faces are made of, a material from materials.toml
```

Then put up a wall, at the end of `scenes/start.toml`:

```toml
[[object]]
name = "wall"
model = "cube"
pos = [0, 0, -2.5]
scale = [2.4, 1.6, 0.6]
collider = { shape = "box", size = [0.5, 0.5, 0.5], offset = [0, 0.5, 0] }
```

The cube that was there before can break now as well. `breaks = false` in its `[[object]]` protects it.

Now throw something at it. In `scripts/start.luau`, above `tick`:

```lua
local wall = world:find("wall")
local function throw()
    local ball = world:spawn{
        model = "cube", pos = cam.pos - v3(0, 0.4, 0), scale = 0.3, breaks = false, mass = 60,
        collider = { shape = "box", size = { 0.5, 0.5, 0.5 }, offset = { 0, 0.5, 0 }, fast = true },
    }
    ball.speed = vector.normalize(wall.pos + v3(0, 0.9, 0) - ball.pos) * 40
end
on("break", function(ev) print(`{math.floor(ev.left * 100)} % still stands`) end)
```

and as a line in `tick`:

```lua
    if input:pressed("use") then throw() end
```

The empty game has no actions of its own yet. Replace the line `only = []` in `input.toml`, otherwise `use` has no key and is never pressed:

```toml
only = ["use"]
```

Press E in the game, or `skald press use` on the command line. `skald restart` puts the wall back.

A hit from the command line needs no script. Repeat it: first cracks open, then stones fall.

```sh
skald eval "world:find('wall'):smash(v3(0, 1, -2.2), v3(0, 0, -120))"
```

Dust and chips come from a new file `impacts.toml`, [sounds](#sounds-and-dust) as well:

```toml
[[break]]
kind = "stone"
fx = [
    { kind = "dust", count = 4, spread = 1.8, size = 0.17, grow = 7, life = 3, drag = 2, color = [0.6, 0.6, 0.6, 0.13] },
    { kind = "chunks", count = 12, spread = 3, size = 0.022, life = 1.8, gravity = 9.8, color = [0.5, 0.5, 0.5, 1] },
]
```

If the wall holds too well or too badly, change `strength` in `breakables.toml`. 0.1 is loose mortar.

### Keys of `breakables.toml`

```toml
[wall]
kind = "stone"          # stone, wood, clay, glass or metal
pieces = 120            # roughly
parts = true            # separate parts of the mesh, such as bricks, stay whole where possible
inside = "rubble"       # material of the broken faces
```

| Key | Default | |
|---|---|---|
| `kind` | `"stone"` | `stone`, `wood`, `clay`, `glass`, `metal`, see below |
| `pieces` | 24 | Roughly so many fragments, 2 to 600 |
| `inside` | first material of the model | Material of the broken faces |
| `parts` | false | Separate parts of the mesh stay whole as long as `pieces` allows it |
| `gap` | 0.02 | Separate parts closer than this hold on to each other |
| `strength` | 1 | Compared with what is usual for the kind. Mortar is about 0.1. |
| `density` | by kind | kg/m³. A loose entity weighs what its `mass` says. |
| `rough` | 1 | How uneven the broken faces are |
| `grain` | longest side of each part | Wood: direction of the grain, `[0, 1, 0]` |
| `anchor` | 0.06 | Fragments that reach down to this height stand in the ground. −1 = stands nowhere |
| `seed` | 0 | Another pattern |
| `sheet` | 0 | For a [pane of glass](#panes) or anything else without a back: thickness of its pieces in metres, 0.002 to 0.2 |
| `framed` | false | Only with `sheet`: pieces at the border of the pane stay in the frame |
| `building` | false | Knows its load and comes down when it loses a support, see [Buildings](#buildings) |
| `margin` | 2 | Only with `building`: every bond holds at least so many times what it carries while all is whole, 1.05 to 50 |
| `pattern` | by kind | Only with `sheet`: `star` (long splinters around a point, window glass), `crumbs` (equal small pieces, toughened glass) or `cells` (large and small mixed) |

A model of several materials, such as a house of brick with beams and window glass, breaks as each part of it would. `of` names materials of the model. A separate part of the mesh belongs to the one it shows most of. It needs `parts = true`.

```toml
[house]
kind = "stone"                 # everything that is not named below
parts = true
pieces = 400
inside = "rubble"
[house.of.oak]                 # beams: "oak" is a material of the model
kind = "wood"
inside = "splinters"
[house.of.pane]
kind = "glass"
inside = "glass_edge"
```

`kind`, `inside`, `strength`, `density`, `grain` and `rough` are possible there. What is missing is as in `[house]`. Two materials hold on to each other as well as the weaker one would.

Every kind breaks in its own way:

| `kind` | |
|---|---|
| `stone` | Rough lumps, large beside small. Small ones that hit something fast burst into grit |
| `wood` | Long splinters. It splits easily between the fibres and hardly across them, and a crack runs far along the grain |
| `clay` | Curved shards, small ones break again on the ground |
| `glass` | Flat shards that fall to crumbs when they hit the ground. A crack is only a hairline |
| `metal` | Bends off in few pieces and takes a lot |

A shard only turns to crumbs if `[[break]]` in [`impacts.toml`](#sounds-and-dust) has particles for its kind, otherwise it would vanish in plain sight. Rubble stays for `debris_time` seconds of the scene, then it sinks in and dissolves. Pieces of more than 160 kg stay, and so does all rubble of a [building](#buildings).

Without `sheet` the mesh should be closed. Texture coordinates of inner faces are in metres. `breaks = false` on an entity protects it.

### What loses its support

A beam lies on two walls, a roof on its posts. `falls` says what happens when they are gone:

```toml
[[object]]
name = "beam"
model = "beam"
pos = [0, 3, 0]
collider = { shape = "box", size = [2.2, 0.12, 0.12] }
falls = 180             # stands fixed, and falls as 180 kg when nothing carries it
```

It stands as long as the ground or something fixed touches its underside on more than one side of its middle, so a beam with one post left tips over. What only touches it from the side or from above does not hold it, and neither does anything loose. If it falls, whatever stood on it falls next. A thing that can break and is already damaged loses only the part that has nothing below it.

The engine looks again only where something fixed came, went, moved or broke, and once at the start: what hangs in the air then falls at once. `shape = "mesh"` cannot fall, use `hull` or a simple shape. In a network game every program works it out for itself from what broke; an entity that is [shared](networking.md#thingname-shared-entities) follows the server.

### Buildings

A house, a tower or a footbridge from one ordinary model:

```toml
[footbridge]
kind = "wood"
parts = true            # beams and boards of the model stay whole where possible
pieces = 200
building = true
margin = 1.6            # near its limit already. 5 = built for eternity
```

Without `building` what is left of a wall is judged roughly, which is enough for walls, statues and crates. With it the engine works out what every bond carries: weight, and the leverage of everything that sticks out. First it does so for the whole building, and every bond then holds at least `margin` times that, so no building falls down because of how it was modelled. After damage it does so again with what still stands. A balcony that hung on two beams breaks off at the wall when one is gone. A tower that lost one side of its foot leans on the rest, cracks there and falls to that side.

What it carries counts as well: loose bodies that lie on it, and things with [`falls`](#what-loses-its-support) that stand on it, with all that stands on those. Give the furniture, the roof tiles or the bell a mass or `falls`, and they are part of the load. Characters and cars do not count.

What stands on the ground holds by itself. A post or a stone that nothing else holds any more is knocked over by a blow from the side that would move its weight at 0.5 m/s.

When much of it comes down at once:

- the pieces slide past each other for a moment instead of jamming,
- pieces that land on what still stands hit it like any other blow, and their weight stays on it. So one floor takes the next one along,
- scripts hear `collapse`, and [`[[collapse]]`](#sounds-and-dust) in `impacts.toml` has a sound for it and dust for every heavy piece that lands.

Rubble of a building stays where it lies. `debris_time` does not count for it, only when a scene has more than `debris` loose pieces the oldest small ones go. It falls asleep and then costs next to nothing. Pieces of 25 kg and more that lie still for 1.5 seconds become part of the [navigation mesh](ai.md): ways lead around them or over them. They come back in a [save](saving.md) where they were, and whatever was still in the air falls on from there.

Everything that breaks things breaks buildings: what is thrown, [`world:blast`](#in-scripts), `e:smash`, the guns of `skald/shooter`, [cars](cars.md) and [characters](#characters-that-break-things).

The work is limited to a fixed amount per frame for all buildings together, so a large house takes a few frames longer to notice and does not make the picture stutter. A building that nobody touched costs nothing. 100 to 400 pieces are a good size. For a street, let every house be an entity of its own.

`skald break house` tells before the game does what an ordinary model is good for: which parts it has, what they are made of, which hang in the air, and what falls if a support goes. With `--write` it writes the entry for `breakables.toml`. See [Command line](cli.md#skald-break). `skald recipe collapse` and `skald --game lab play --scene collapse` show a house and a footbridge, and an ogre who runs through them.

### Characters that break things

With `[smash]` in `characters/<name>.toml` a figure breaks what is breakable, without a line of script:

```toml
[smash]
blow = 900              # Ns that an attack puts into whatever it meets
run = 0.5               # share of its momentum that goes into what it runs into
```

| Key | Default | |
|---|---|---|
| `blow` | 0 | From `e:attack` to `e:attack_end` the blade, or the bone, hits every breakable thing it meets once, with this push in Ns |
| `run` | 0 | Share of weight times speed that hits what stands in its way. What gives way does not hold it up |

Both are for a figure of scale 1 and grow with its size like its weight. A strong man has a `blow` of about 150: jars and thin boards. An ogre of 900 kg that runs at 6 m/s with `run = 1` puts 5400 Ns into a wall and goes through it. `run` needs at least 1 m/s straight at the thing; walking along a wall does nothing. Whoever is held up throws itself against the obstacle again about twice a second, as fast as it gets in half a second.

### Panes

A window of [thin glass](transparency.md#glass) is a single sheet. `sheet` gives its pieces a thickness, so it looks the same whole and broken:

```toml
[window]
kind = "glass"
sheet = 0.004
framed = true           # splinters stay in the frame, only `e:crumble()` clears them out
pieces = 60
inside = "glass_edge"   # broken edges: an ordinary material, pale green and smooth
[car_side_window]
kind = "glass"
sheet = 0.004
pattern = "crumbs"
pieces = 400
inside = "glass_edge"
```

Give the entity a thin box as `collider`. `e:smash(hit.pos, hit.dir * 3)` breaks it, and so does whatever is thrown at it. A model that contains the frame too needs `parts = true`; closed parts of it are not thickened.

What still stands stays solid for characters, rays and the [navigation mesh](ai.md): a hole in a wall becomes a way through it. If a script moves the entity, what still stands goes along and carries whoever stands on it. Loose rubble stays where it lies.

## Cloth

`fabrics.toml` and all files in `fabrics/` list models that are cloth. The simulation runs on the triangles of the model, collides with characters, the ground and things, and follows the wind.

```toml
[banner]
spacing = 0.07          # distance of the simulated points in m
weight = 0.3            # kg per m²
stiff = 0.2             # 0 = silk, 1 = leather
tear = 0.4              # tears when stretched by 40 %, 0 = never
```

| Key | Default | |
|---|---|---|
| `spacing` | 0.06 | Distance of the simulated points in m. Half of it means four times as many points. |
| `weight` | 0.35 | kg per m² |
| `stiff` | 0.15 | Resists folding, 0 = silk, 1 = leather |
| `stretch` | 0 | 0 = not at all, 0.1 = a good 10 % under its own weight |
| `tear` | 0 | Tears when stretched by this share, at least 0.05. 0 = never |
| `sail` | 1 | How much wind it catches |
| `damping` | 0.6 | How soon it comes to rest, per second |
| `thick` | 0.012 | Distance it keeps from everything, m |
| `grip` | 0.5 | Friction on characters and things |
| `materials` | all | Only these materials of the model are cloth |
| `pins`, `hem` | `[]`, 0.05 | Characters whose model is listed wear it: `pins` names the bones it is sewn to, otherwise the top `hem` metres are |

```toml
[[cloth]]
name = "banner"
model = "banner"
pos = [0, 4, 0]
pin = [{ edge = "top", to = "pole" }]
```

`[[cloth]]` has these keys:

| Key | Default | |
|---|---|---|
| `model` | – | A model from `fabrics.toml` |
| `pin` | `[]` | `edge` (`top`, `bottom`, `left`, `right`, `front`, `back`, `corners`) or `at` in the axes of the model, `radius` (0.05), `to` (an entity or `name/bone`, empty = the world), `name` for `unpin` |
| `wind` | 1 | Share of the wind |
| `tear` | from `fabrics.toml` | |
| `settle` | 1.5 | Seconds it has already been hanging when the scene begins |

`rot`, `scale`, `paint`, `tags` and `far` work as in `[[object]]`.

### Soft all the way through

With `solid = true` in `fabrics.toml` a closed model is not a skin but filled: a sack, a tyre, a cushion, jelly, a tin can that keeps its dents. It is placed like cloth, with `[[cloth]]` or `world:cloth{ … }`, and `pin`, `unpin`, `kick`, `pos` and `speed` work on it.

```toml
[straw_sack]
solid = true
spacing = 0.08          # size of the cells, coarser is cheaper
density = 90            # kg/m³, 80 if left out
firm = 18               # kPa: 5 jelly, 20 cushion (if left out), 300 tyre
dent = 0                # 0.02 = what is bent by more than 2 % stays bent
material = "cloth"      # sound and dust, nothing if left out
```

Solid things do not tear: `tear` is an error there.

Scripts change it while the game runs: `sack:soft{ firm = 4 }` lets it slump, `tyre:soft{ air = 0.5 }` lets half of the air out and `air = 1.3` pumps it up. `air` is the volume it tries to reach compared with its own, 1 is no pressure from inside. `can:mend()` takes the dents out.

Things of the scene, fragments and falling characters press into it. Characters that walk do not: put a thin collider where they shall stand on it.

## Mud and snow

On a [ground of a landscape](land.md#ground) with `soft`, loose things sink in: as deep as `soft` says at 400 kg per m², a light crate less, a block of stone up to 1.4 times as much, thin things never more than a quarter of their thickness. Snow lies on top of that and carries nothing, but it holds things up as well. Whatever slides or rolls there slows down, the more the deeper it lies, and crates, barrels, rubble and people who fell press tracks within 80 m of a camera, at most 12 new ones per frame. On firm ground all of this costs nothing.

## Sounds and dust

`impacts.toml` says what is heard and seen. `[[impact]]` is for two materials that meet, `[[break]]` for something that breaks. `earth` is the terrain, and `flesh` is a character unless its `[ragdoll]` says otherwise.

```toml
[[impact]]
a = "stone"
b = "metal"             # leave it out for "whatever it hits"
sound = "clang"
fx = [{ kind = "sparks", count = 20, spread = 3, size = 0.006 }]
[[break]]
kind = "wood"           # material of the collider, or kind from breakables.toml
sound = "crack"
heavy_sound = "splinter"
heavy = 0.2             # from this many m² of broken surface on
[[collapse]]            # a building comes down
sound = "rumble"
fx = [{ kind = "dust", count = 10, spread = 2.5, size = 0.4, grow = 5, life = 6, drag = 2, color = [0.6, 0.6, 0.6, 0.2] }]
```

| Key | `[[impact]]` | `[[break]]` | |
|---|---|---|---|
| `a`, `b` | – | | The two materials. Without `b` it is whatever `a` hits |
| `kind` | | – | Material of the collider, or `kind` from `breakables.toml` |
| `sound`, `heavy_sound` | – | – | Files in `sounds/`. Without them it is silent |
| `heavy` | 60 Ns | 0.6 m² | From here on `heavy_sound` |
| `min`, `full` | 0.7, 7 | | m/s for silence and full volume |
| `every` | 0.05 | | Seconds between two sounds of this rule |
| `vol` | 1 | 1 | |
| `pitch` | `[0.9, 1.1]` | `[0.92, 1.08]` | Lowest and highest |
| `range` | 35 | 60 | How far one hears it, m |
| `fx` | `[]` | `[]` | `kind` is any effect from [the library](effects.md), the other keys are those of `fx:burst` |

`[[collapse]]` belongs to [buildings](#buildings):

| Key | Default | |
|---|---|---|
| `kind` | any | As in `[[break]]`. Without it for every building that has no rule of its own |
| `mass` | 500 | From so many kg on that come down together it is heard. It is as loud as it gets at eight times as much |
| `sound`, `vol`, `pitch`, `range` | –, 1, `[0.92, 1.08]`, 250 | |
| `fx` | `[]` | Where a heavy piece lands. All of it at a push of twice `mass` in Ns, less for lighter ones |

## In scripts

| | |
|---|---|
| `world:joint{ … }`, `world:joint(name)` | Create or find. The keys are those of `[[joint]]`; `a` and `b` can be entities, with `a_bone` and `b_bone`. Fields: `alive`, `name`, `at`, `speed`, `force`, `strength` (write only), `length` (ropes and springs). `j:drive{ target, speed, stiffness, damping, force }` for hinges and sliders with the defaults of `[[joint]]`, `j:remove()`. A winch: `j.length = math.max(1, j.length - 0.8 * dt)` every frame. |
| `world:rope{ … }` | List of links |
| `world:slash(a, b, radius)` | A blade from `a` to `b`, 0.03 m thick unless `radius` says otherwise, cuts every link of a `[[rope]]` and every cloth it touches. Returns how many joints and how many triangles of cloth. |
| `world:volume{ … }`, `world:volume(name)` | Fields `on`, `pos`, `wind`, and only for writing `gravity` (nil = that of the scene), `pull`, `swirl`. `v:inside()`, `v:remove()`. |
| `world:vehicle{ … }`, `world:vehicle(name)` | Fields `drive` (−1 to 1), `steer` (−1 left to 1), `brake` (0 to 1). Read only: `speed` (m/s forward), `body`, `alive` |
| `world:cloth{ … }` | The cloth as an entity. `c:pin{ … }`, `c:unpin(name)` (without a name all of it), `c:slash(a, b, radius)` cuts it. `c:soft{ firm, air }` for [solid ones](#soft-all-the-way-through). |
| `world:blast{ pos, radius, power, lift, cover, soft, figures, crater }` | Pressure wave. `radius` 5 m. `power` 600 is in Ns per m²: 200 topples crates, 2000 takes a wall apart. `lift` 0.35 is how much it throws upwards. Walls protect characters unless `cover = false`. `soft = true` breaks nothing. `figures = false` leaves characters alone. `crater = 1.2` leaves a hole of this depth in the ground of a [landscape](land.md#digging), flatter the higher above it. |
| `world:gravity(v)`, `world:wind(pos)` | Read or change gravity, read the wind: that of the scene or its [weather](weather.md) with its gusts, and that of all volumes at this place |
| `world:overlap{ shape, size, pos, rot }` | Entities a shape touches, without a shape a sphere of 0.5 m. `size` and `rot` are those of a collider. Also `fixed` and `loose` (true), `limbs` (false) and `ignore`, an entity. |
| `world:sweep{ shape, size, pos, dir, max }` | The first thing a moving shape hits, like `world:ray`. `dir` and `max` are needed, the rest is as in `world:overlap`. |
| `e.speed`, `e.spin` | Of a loose body or a [car](cars.md#pushing-a-car), m/s and rad/s. Writing sets it. |
| `e.mass`, `e.asleep` | Of a loose body, read only. `e.mass` is 0 for everything else. |
| `e:slide(way, { … })` | Moves a thing that has a collider but no mass and no skeleton as far as nothing is in the way. See [Moving things by hand](#moving-things-by-hand). |
| `e:kick(impulse, at)` | Push in Ns, at a point of the world or in the middle |
| `e:force(newtons, at)`, `e:torque(newton_metres)` | Pushes and turns as long as it is called every frame: a rocket, a magnet, a fan |
| `e:nature{ gravity, drag, spin_drag, lock, center, belt }` | Changes these keys of the collider, what is missing stays: `belt:nature{ belt = v3(0, 0, 1.5) }` |
| `e:grab(item, { bone, at, force })`, `e:throw(velocity)`, `e.holding` | Carry and throw, without a velocity it is let go. `bone` is the hand that holds it, without one it floats in front of the chest. `at` is in the axes of the bone, `force` 900 N. Too heavy a thing slips away (`drop`). |
| `e:fall{ vel, impulse, at, tone, limp, catch, rise }`, `e:strike(at, impulse, s)`, [`e:hit(at, impulse)`](#hits), `e:rise()`, `e:stand(seconds)`, `e:slack(bone, share)`, `e.down` | [Ragdoll](#ragdolls). `stand` without a time is up at once. `s` is how long the limb gives way, 0.35 seconds. |
| `e:loosen(collider, mass)` | A thing in a hand becomes a loose body. `collider` is a table as in the scene file. |
| `e:smash(at, impulse, radius, speed)` | Hit a breakable thing. Returns which share of the push it used up. `radius = nil` follows from the material and the push. With `speed` in m/s a fast hit punches through and a slow one only pushes. |
| `e:crumble()`, `e:mend()`, `e.broken`, `e.standing` | Break all of it, make it whole and take out dents, 1 = stands completely |

`world.show_physics = true` draws colliders, joints and cloth over the picture: blue is fixed, orange moves, grey sleeps, pink is a joint, green is cloth. In dev mode: `skald eval "world.show_physics = true"`.

| Event | Fields |
|---|---|
| `touch` | `a, b, a_body, b_body, a_material, b_material, pos, normal, speed, impulse` |
| `enter`, `leave` | `name, who` |
| `break` | `who, pos, area, left`: m² torn, and the share from 0 to 1 that still stands |
| `collapse` | `who, pos, mass, left`: much of a [building](#buildings) comes down, kg and the share that still stands. Once per collapse |
| `crack` | `who, pos, area`: it is damaged and still holds |
| `rip` | `who, pos` |
| `snap` | `name, id, pos`: a joint has torn |
| `bump` | `who, by, pos, dir, speed, impulse`: something heavy hit a character |
| `fall`, `rest`, `rise` | `who` |
| `drop` | `who, item` |

`a_body` and `b_body` differ from `a` and `b` only for a collider that lies below another thing with a body and has become a part of that body. They name the thing with that body.

## Thousands of bodies

Measured with boxes that fall onto each other in ten layers, on an Intel i5-12600K, without drawing them. Time per step of 1/60 s:

| Boxes | falling and hitting | all asleep |
|---|---|---|
| 1,000 | 0.6 ms | 0.1 ms |
| 2,000 | 1.2 ms | |
| 5,000 | 4.3 ms | 0.5 ms |

- What lies still falls asleep and costs almost nothing until something hits it. Things that are pushed a little every frame never sleep.
- Water only looks after what it can reach: bodies outside every lake, river and sea, or more than four metres above their highest wave, cost it nothing. What sleeps on dry ground asks once, and again when the level, the ground or the body changes. A lake with `sim` can rise to any height, so within its area everything keeps asking. Under a sea, and next to a river that runs into one, only what lies higher than the waves stops asking.
- From 500 bodies awake on, up to three cores compute. If other programs need the processor and the cores hold each other up, one computes alone for a while. The result is the same on any number of cores.
- `fast = true`, `shape = "hull"` and `"mesh"` cost more than boxes and spheres. A model of a crate does not need its own shape.
- With [`model = "rollback"`](networking.md#rollback) all of it is saved every few steps: 1.1 ms and 4 MB for 1,000 boxes, 7 ms and 22 MB for 5,000. For such games stay below about 1,000.

`cargo test --release -p skald-core --test physics -- --ignored --nocapture --test-threads 1 time_of` measures this on your computer.

## Moving things by hand

Characters walk by themselves. Everything else that a script steers, such as a ball, a tank, a beetle on the ceiling or the hero of a game seen from the side, moves with `e:slide`: it glides along obstacles, climbs steps and stays on the ground.

```lua
local beetle, up = world:find("beetle"), v3(0, 1, 0)
function tick(dt)
    local r = beetle:slide(beetle.forward * 2 * dt - up * 9 * dt, { up = up, step = 0.1 })
    for _, h in r.hits do up = h.normal end         -- walks on whatever it touches
end
```

| Key | Default | |
|---|---|---|
| `up` | `v3(0, 1, 0)` | Any direction: walk on walls or around a planet |
| `step` | 0 | Climbs steps up to this height in m |
| `slope` | 50 | Steeper than this many degrees is a wall |
| `snap` | 0.1 | Stays on ground that drops by up to this many m |
| `push` | 0 | Pushes loose things with this force in N |

It returns `way` (how far it really went), `grounded`, `sliding` and `hits`, a list of `{ pos, normal, entity }`.

## How to check it

```sh
skald eval "world.show_physics = true"           # colliders, joints and cloth over the picture
skald step --seconds 2                           # dev --headless is paused, let time pass
skald look --at box_a --side front
skald query box                                  # where they are now
skald eval "return world:find('box_a').asleep"   # true once it lies still
skald inspect                                    # floats, overlaps, stuck
```

`skald query` answers with everything whose name, model or tag fits, and with the number of bodies:

```json
{
  "scene": "start",
  "entities": [
    { "id": 3, "name": "box_a", "model": "cube", "pos": [1.6, 0.0, -1.0], "visible": true, "distance": 5.24 }
  ],
  "counts": { "entities": 5, "bodies": 3, "colliders": 5 }
}
```

This is shortened. A thing whose `y` keeps falling has gone through the ground or stands beside it. [`skald strip`](seeing.md) puts several moments of a fall next to each other, and [`skald rewind`](cli.md#live-commands) goes back to before it. `skald break NAME` judges a breakable model [without the game](cli.md#skald-break).

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| The thing does not fall | It has no `body`, so it is fixed | `body = { mass = 40 }` beside the `collider` |
| `'crate' has no collider` | `e:collider(true)` or `e:nature` for a thing without one | Give it a `collider` in the scene |
| It floats above the ground, or sinks in | `size` holds half edges, `offset` is missing, or the model has its origin at the bottom | `world.show_physics = true`, then compare box and model |
| `collider 'box' needs 3 values in size, it has 1` | Box three values, sphere one, capsule and cylinder two: radius and half height. `hull` and `mesh` take none | |
| `unknown collider shape 'cube'. Allowed: box, sphere, capsule, cylinder, hull, mesh, none` | | Take one of the list |
| `collider shape 'hull' needs a model that is listed in the scene file with this shape or in [physics] hulls` | A script creates it, and the hull was not prepared | `hulls = ["crate"]` in `[physics]` |
| `collider shape 'mesh' only works for entities with a model that are listed in the scene file` | A script creates it | `hull` or a simple shape |
| `unknown collider layer 'ghost'. Add it to [physics] layers in the scene file` | | As it says |
| An arrow or a ball flies through a thin wall | It is on one side in one step and on the other in the next | `fast = true` in its collider |
| A tower or a chain is soft | Too few rounds of the solver | `iterations = 8` in `[physics]`, then `steps = 2` |
| Things never fall asleep | A script pushes or moves them every frame | Only push what has to move |
| `only loose things can be carried: give the entity a collider and a mass` | `e:grab` on something fixed | As it says |
| What a character carries slips away at once, event `drop` | It is too heavy for `force` | A lighter thing, or `force = 2000` |
| `a loose body moves by itself. Leave out its mass, or push it with e:kick` | `e:slide` on something with `mass` | One or the other |
| `joint 'door_hinge': a rope needs its other end, give it 'to' or 'b'` | Springs and ropes have two ends | |
| `joint '…': 'to' only works for spring and rope, a hinge turns around 'at'` | | Write the pivot into `at` |
| `there is no entity named 'pole'` | `a`, `b` or `to` of a joint, a rope or a pin names a thing that is not in the scene | Compare the names |
| `only joints of the kinds rope and spring have a length`, `only hinges and sliders have a motor` | `j.length` or `j:drive` on another kind | |
| `it would have 520 links, at most 400 are possible. Make 'link' longer` | A long rope of short links | |
| `breakables.toml: there is no model 'wall'` | The headings are names of models, not of entities | `[cube]`, if the model is `cube` |
| A thing does not break | Its model is not in `breakables.toml`, the entity has `breaks = false`, or the push is too small | `skald break NAME`, then `strength` |
| `the model does not fall into pieces, raise 'pieces' or check that its surface is closed` | A single sheet, or holes in the mesh | Close it, or `sheet` for a [pane](#panes) |
| `wall: 'of' is about separate parts of the mesh, add parts = true` | | As it says |
| `the model 'flag' is not listed in fabrics.toml` | `[[cloth]]` needs an entry there | Add `[flag]` |
| `the cloth would have 15000 points, raise 'spacing'` | The limit is 12,000. Half the spacing means four times the points | |
| `the model encloses no space. A solid fabric needs a closed mesh` | `solid = true` on an open mesh | Close it, or leave `solid` out |
| `world:sweep needs a direction in 'dir' and a distance in 'max'` | One of them is missing or 0 | |
| `a kick or force on entity #12 was ignored because it is not a number. Look for a division by zero in the script` and similar in the log | A script divided by 0, often by normalizing a vector of length 0 | Check the length first |

## What it costs

- Sleeping bodies cost almost nothing, [bodies awake](#thousands-of-bodies) about 0.6 ms per thousand boxes. So let piles come to rest before the player sees them, and use `far` in large worlds.
- `box` and `sphere` are the cheapest shapes. `hull` has at most about 60 corners, `mesh` has all triangles of the model and belongs to things that stand.
- A ragdoll is a body with joints for every limb. A crowd that falls at once costs more than one that falls one by one.
- Cloth grows with its points: half of `spacing` is four times the work. A flag far away can do with twice the spacing.
- Breaking is prepared in advance: the first start after a change in `breakables.toml` cuts the model, after that the pieces come from the cache. In the game `debris` and `debris_time` limit what lies around.
- [`skald perf`](performance.md#processor) says how much of a frame the physics takes.

## See also

- [Scene format](scene-format.md#entity-a-thing): all keys of `collider`
- [Scripting](scripting.md): rays, `world:shoot` and everything else a script can call
- [Cookbook](cookbook.md#physics): crates, hinges, breaking and wind in a few lines
- [Weapons](weapons.md): guns that push, pierce and break
- [Cars](cars.md), [Planes](planes.md), [Riding](riding.md)
- [Networking](networking.md): which program computes the bodies when several play
