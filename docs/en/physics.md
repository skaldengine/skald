# Physics

Loose things fall and collide, characters go limp and get up again, walls break where they are hit, cloth hangs in the wind. All of it is described in text files, reacts to scripts, and gives the same result for the same recording. A scene that uses none of it pays nothing.

The lab scene shows everything on this page: `skald --game labor play --scene physik`.

## Loose bodies

An [entity](scene-format.md#entity-a-thing) with a `collider` and a `mass` above 0 is loose. More keys for `collider`:

| Key | Default | |
|---|---|---|
| `shape = "hull"` | | The convex hull of the model. Models that a script creates with it must be listed in `[physics] hulls`. |
| `material` | `""` | Name for [sounds and dust](#sounds-and-dust), such as `"stone"` |
| `friction`, `bounce` | 0.8, 0.18 | `bounce` 1 jumps back to the same height. Fixed things have 0. |
| `layer` | – | A layer from `[physics]` |
| `fast` | false | For arrows and cannon balls: never passes through anything between two frames |
| `gravity` | 1 | Share of the gravity: 0 floats, −0.1 rises like a balloon |
| `drag`, `spin_drag` | 0.15, 0.4 | How strongly air slows the flight and the spin, per second |
| `lock` | `[]` | Axes of the world along which a loose thing never moves: `x`, `y`, `z`, `turn`, `turn_x`, `turn_y`, `turn_z` |
| `center` | middle of the shape | Centre of mass in the axes of the thing. Low down, a figure always rights itself. |
| `belt` | – | Fixed things: the surface runs like a conveyor belt, m/s in the axes of the thing. It carries loose things and characters. |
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
| `to` | – | Spring and rope: the other end, in the axes of `b` or in the world |
| `limit` | – | Degrees for hinges, metres for sliders, twist for balls |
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
| `from`, `to` | | Ends in the world, or in the axes of `a` and `b` |
| `a`, `b` | – | Entities or `name/bone` at the ends |
| `loose` | false | The end at `to` hangs free |
| `link` | 0.2 | Distance between two joints |
| `slack` | 1.03 | Length compared with the distance of the ends |
| `radius`, `box` | 0.02, – | Round link, or a plank with half edges |
| `mass` | 0.4 | Per link |
| `twist` | 0 | Every second link is turned by this many degrees, 90 for chains |
| `pair` | 0 | Two joints side by side at this distance keep a bridge level |
| `damping`, `strength`, `material`, `scale` | 0.6, 0, –, 1 | |

A rope that tears or is cut at one link falls apart into two halves, and each keeps hanging from its own end.

## Vehicles

There are two kinds of things on wheels:

| | `[[vehicle]]`, this section | `car = "…"`, see [Cars](cars.md) |
|---|---|---|
| Take it for | things that roll along: a cart, a mine wagon, a trolley, something towed or pushed | things that are driven for their own sake: races, chases, a car or truck the player steers |
| What it is | any loose entity with collider and mass, four rays under it | a data sheet: engine, gearbox, tyres, brakes, wings, damage, sound, tyre marks, driver |
| Cost of one | one ray per wheel and step | about 0.25 ms per frame |
| Breaks | into pieces like any other body | loses parts, gets scratches |

Rule of thumb: if somebody sits at a steering wheel, take a car. If it only has to roll, take a vehicle. Both can stand in one scene and bump into each other. What flies has [`plane`](planes.md), what floats has [`boat`](scene-format.md#boats-and-things-that-float).

`[[vehicle]]` puts a loose entity on sprung wheels. Every wheel is a ray with a spring and tyre friction. If the body breaks, the wheels roll away. If a script removes it, they go with it.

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

The axle of a wheel model lies along x. `drive = false` is a wheel that only rolls.

`[[vehicle]]` has these keys:

| Key | Default | |
|---|---|---|
| `body` | – | The entity that drives, with a collider and a mass |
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
| `shape`, `size` | `"box"` | Half edges, or `"sphere"` with a radius |
| `pos`, `rot`, `name` | | |
| `only` | `[]` | Only things with one of these tags count |
| `gravity` | – | Instead of the gravity of the scene |
| `wind` | `[0, 0, 0]` | m/s |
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

`e:slack(bone, share)` takes this share of the strength from a bone and everything below it, until you give it back with `share = 0`. 0.3 is tired, 0.95 is a lame arm. The limb swings, hits walls and hangs down while the animation goes on. It lasts through falling and getting up. Without a bone it is the whole body except the hips. A character with slack limbs costs as much as a ragdoll and is never simplified in the distance.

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
| `head`, `arms`, `legs` | 1.5, 0.6, 1.2 | How much more or less a hit counts there |

Riders, drivers and climbers only flinch, and so do animals unless it makes them stagger or fall. `e:strike` remains the call for a limb that should hang loose for a moment.

## Things that break

`breakables.toml` and all files in `breakables/` list models that can break. The engine cuts them into fragments while cooking: real pieces with inner faces, held together by bonds. A hit tears the bonds around it. What loses its hold falls, and what has to carry too much gives way after a moment.

A blow that is too weak leaves damage behind, and the next one needs less. From about a third of what a bond can take, the crack is visible: the pieces move a few millimetres apart exactly where they will break later, a little dust trickles, and scripts hear `crack`. A wall that carries too much creaks and opens the same way before it comes down. `e:mend()` closes the cracks. The sound and dust are those of `[[break]]` in [`impacts.toml`](#sounds-and-dust), only fainter.

```toml
[wall]
kind = "stone"          # stone, wood, clay, glass or metal
pieces = 120            # roughly
parts = true            # separate parts of the mesh, such as bricks, stay whole where possible
inside = "rubble"       # material of the broken faces
```

| Key | Default | |
|---|---|---|
| `gap` | 0.02 | Separate parts closer than this hold on to each other |
| `strength` | 1 | Compared with what is usual for the kind. Mortar is about 0.1. |
| `density` | by kind | kg/m³. A loose entity weighs what its `mass` says. |
| `rough` | 1 | How uneven the broken faces are |
| `grain` | longest side | Wood: direction of the grain |
| `anchor` | 0.06 | Fragments that reach down to this height stand in the ground. −1 = stands nowhere |
| `seed` | 0 | Another pattern |
| `sheet` | 0 | For a [pane of glass](#panes) or anything else without a back: thickness of its pieces in metres, 0.002 to 0.2 |
| `framed` | false | Only with `sheet`: pieces at the border of the pane stay in the frame |
| `pattern` | by kind | Only with `sheet`: `star` (long splinters around a point, window glass), `crumbs` (equal small pieces, toughened glass) or `cells` (large and small mixed) |

Every kind breaks in its own way:

| `kind` | |
|---|---|
| `stone` | Rough lumps, large beside small. Small ones that hit something fast burst into grit |
| `wood` | Long splinters. It splits easily between the fibres and hardly across them, and a crack runs far along the grain |
| `clay` | Curved shards, small ones break again on the ground |
| `glass` | Flat shards that fall to crumbs when they hit the ground. A crack is only a hairline |
| `metal` | Bends off in few pieces and takes a lot |

A shard only turns to crumbs if `[[break]]` in [`impacts.toml`](#sounds-and-dust) has particles for its kind, otherwise it would vanish in plain sight. Rubble stays for `debris_time` seconds of the scene, then it sinks in and dissolves. Pieces of more than 160 kg stay.

Without `sheet` the mesh should be closed. Texture coordinates of inner faces are in metres. `breaks = false` on an entity protects it.

### What loses its support

A beam lies on two walls, a roof on its posts. `falls` says what happens when they are gone:

```toml
[[entity]]
name = "beam"
model = "beam"
pos = [0, 3, 0]
collider = { shape = "box", size = [2.2, 0.12, 0.12] }
falls = 180             # stands fixed, and falls as 180 kg when nothing carries it
```

It stands as long as the ground or something fixed touches its underside on more than one side of its middle, so a beam with one post left tips over. What only touches it from the side or from above does not hold it, and neither does anything loose. If it falls, whatever stood on it falls next. A thing that can break and is already damaged loses only the part that has nothing below it.

The engine looks again only where something fixed came, went, moved or broke, and once at the start: what hangs in the air then falls at once. `shape = "mesh"` cannot fall, use `hull` or a simple shape. In a network game every program works it out for itself from what broke; an entity that is [shared](networking.md#thingname-shared-entities) follows the server.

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

What still stands stays solid for characters, rays and the [navigation mesh](ai.md): a hole in a wall becomes a way through it.

## Cloth

`fabrics.toml` and all files in `fabrics/` list models that are cloth. The simulation runs on the triangles of the model, collides with characters, the ground and things, and follows the wind.

```toml
[banner]
spacing = 0.07          # distance of the simulated points in m
weight = 0.3            # kg per m²
stiff = 0.2             # 0 = silk, 1 = leather
tear = 0.4              # tears when stretched by 40 %, 0 = never
```

More keys: `stretch` (0), `sail` (1, how much wind it catches), `damping` (0.6), `thick` (0.012), `grip` (0.5), `materials` (only these are cloth). Characters whose model is listed wear it: `pins` names the bones it is sewn to, otherwise the top `hem` metres (0.05) are.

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
| `pin` | `[]` | `edge` (`top`, `bottom`, `left`, `right`, `front`, `back`, `corners`) or `at` in the axes of the model, `radius` (0.05), `to` (an entity or bone, empty = the world), `name` for `unpin` |
| `wind` | 1 | Share of the wind |
| `tear` | from `fabrics.toml` | |
| `settle` | 1.5 | Seconds it has already been hanging when the scene begins |

`rot`, `scale`, `paint`, `tags` and `far` work as in `[[entity]]`.

### Soft all the way through

With `solid = true` in `fabrics.toml` a closed model is not a skin but filled: a sack, a tyre, a cushion, jelly, a tin can that keeps its dents. It is placed like cloth, with `[[cloth]]` or `world:cloth{ … }`, and `pin`, `unpin`, `kick`, `pos` and `speed` work on it.

```toml
[straw_sack]
solid = true
spacing = 0.08          # size of the cells, coarser is cheaper
density = 90            # kg/m³
firm = 18               # kPa: 5 jelly, 20 cushion, 300 tyre
dent = 0                # 0.02 = what is bent by more than 2 % stays bent
material = "cloth"      # sound and dust
```

Scripts change it while the game runs: `sack:soft{ firm = 4 }` lets it slump, `tyre:soft{ air = 0.5 }` lets half of the air out and `air = 1.3` pumps it up. `air` is the volume it tries to reach compared with its own, 1 is no pressure from inside. `can:mend()` takes the dents out.

Things of the scene, fragments and falling characters press into it. Characters that walk do not: put a thin collider where they shall stand on it.

## Mud and snow

On a [ground of a landscape](land.md#ground) with `soft`, loose things sink in: as deep as `soft` says at 400 kg per m², a light crate less, a block of stone up to 1.4 times as much, thin things never more than a quarter of their thickness. Snow lies on top of that and carries nothing, but it holds things up as well. Whatever slides or rolls there slows down, the more the deeper it lies, and crates, barrels, rubble and people who fell press tracks within 24 m of a camera, at most 12 new ones per frame. On firm ground all of this costs nothing.

## Sounds and dust

`impacts.toml` says what is heard and seen. `[[impact]]` is for two materials that meet, `[[break]]` for something that breaks. `earth` is the terrain, and `flesh` is a character unless its `[ragdoll]` says otherwise.

```toml
[[impact]]
a = "stone"
b = "metal"             # leave it out for "whatever it hits"
sound = "clang"
fx = [{ kind = "funke", count = 20, spread = 3, size = 0.006 }]
[[break]]
kind = "wood"           # material of the collider, or kind from breakables.toml
sound = "crack"
heavy_sound = "splinter"
heavy = 0.2             # from this many m² of broken surface on
```

`[[impact]]` also has `heavy_sound`, `heavy` (Ns), `min` and `full` (m/s for silence and full volume), `every` (seconds between two sounds of this rule). Both have `vol`, `pitch = [low, high]` and `range`. `kind` in `fx` is any effect from [the library](effects.md), the other keys are those of `fx:burst`.

## In scripts

| | |
|---|---|
| `world:joint{ … }`, `world:joint(name)` | Create or find. The keys are those of `[[joint]]`; `a` and `b` can be entities, with `a_bone` and `b_bone`. Fields: `alive`, `name`, `at`, `speed`, `force`, `strength` (write only), `length` (ropes and springs). `j:drive{ target, speed, stiffness, damping, force }`, `j:remove()`. A winch: `j.length = math.max(1, j.length - 0.8 * dt)` every frame. |
| `world:rope{ … }` | List of links |
| `world:slash(a, b, radius)` | A blade from `a` to `b` cuts every link of a `[[rope]]` and every cloth it touches. Returns how many joints and how many triangles of cloth. |
| `world:volume{ … }`, `world:volume(name)` | Fields `on`, `pos`, `wind`, `gravity`, `pull`, `swirl`. `v:inside()`, `v:remove()`. |
| `world:vehicle{ … }`, `world:vehicle(name)` | Fields `drive` (−1 to 1), `steer` (−1 left to 1), `brake` (0 to 1), `speed` (m/s forward), `body`, `alive` |
| `world:cloth{ … }` | The cloth as an entity. `c:pin{ … }`, `c:unpin(name)` (without a name all of it), `c:slash(a, b, radius)` cuts it. `c:soft{ firm, air }` for [solid ones](#soft-all-the-way-through). |
| `world:blast{ pos, radius, power, lift, cover, soft, figures }` | Pressure wave. `power` is in Ns per m²: 200 topples crates, 2000 takes a wall apart. Walls protect characters unless `cover = false`. `soft` breaks nothing. `figures = false` leaves characters alone. |
| `world:gravity(v)`, `world:wind(pos)` | Read or change gravity, read the wind |
| `world:overlap{ shape, size, pos, rot }` | Entities a shape touches. Also `fixed`, `loose`, `limbs`, `ignore`. |
| `world:sweep{ shape, size, pos, dir, max }` | The first thing a moving shape hits, like `world:ray` |
| `e.speed`, `e.spin` | Of a loose body, m/s and rad/s. Writing sets it. |
| `e.mass`, `e.asleep` | |
| `e:slide(way, { … })` | Moves a thing that has a collider but no mass and no skeleton as far as nothing is in the way. See [Moving things by hand](#moving-things-by-hand). |
| `e:kick(impulse, at)` | Push in Ns |
| `e:force(newtons, at)`, `e:torque(newton_metres)` | Pushes and turns as long as it is called every frame: a rocket, a magnet, a fan |
| `e:nature{ gravity, drag, spin_drag, lock, center, belt }` | Changes these keys of the collider, what is missing stays: `belt:nature{ belt = v3(0, 0, 1.5) }` |
| `e:grab(item, { bone, at, force })`, `e:throw(velocity)`, `e.holding` | Carry and throw, without a velocity it is let go. Too heavy a thing slips away (`drop`). |
| `e:fall{ vel, impulse, at, tone, limp, catch, rise }`, `e:strike(at, impulse, s)`, [`e:hit(at, impulse)`](#hits), `e:rise()`, `e:stand(seconds)`, `e:slack(bone, share)`, `e.down` | [Ragdoll](#ragdolls). `stand` without a time is up at once. |
| `e:loosen(collider, mass)` | A thing in a hand becomes a loose body |
| `e:smash(at, impulse, radius, speed)` | Hit a breakable thing. Returns which share of the push it used up. `radius = nil` follows from the material and the push. With `speed` in m/s a fast hit punches through and a slow one only pushes. |
| `e:crumble()`, `e:mend()`, `e.broken`, `e.standing` | Break all of it, make it whole and take out dents, 1 = stands completely |

`world.show_physics = true` draws colliders, joints and cloth over the picture: blue is fixed, orange moves, grey sleeps, pink is a joint, green is cloth. In dev mode: `skald eval "world.show_physics = true"`.

| Event | Fields |
|---|---|
| `touch` | `a, b, a_material, b_material, pos, normal, speed, impulse` |
| `enter`, `leave` | `name, who` |
| `break` | `who, pos, area, left` |
| `crack` | `who, pos, area`: it is damaged and still holds |
| `rip` | `who, pos` |
| `snap` | `name, id, pos`: a joint has torn |
| `bump` | `who, by, pos, dir, speed, impulse`: something heavy hit a character |
| `fall`, `rest`, `rise` | `who` |
| `drop` | `who, item` |

## Thousands of bodies

Measured with boxes that fall onto each other in ten layers, on an Intel i5-12600K, without drawing them. Time per step of 1/60 s:

| Boxes | falling and hitting | all asleep |
|---|---|---|
| 1,000 | 0.6 ms | 0.1 ms |
| 2,000 | 1.2 ms | |
| 5,000 | 4.3 ms | 0.5 ms |

- What lies still falls asleep and costs almost nothing until something hits it. Things that are pushed a little every frame never sleep.
- From 500 bodies awake on, up to three cores compute. If other programs need the processor and the cores hold each other up, one computes alone for a while. The result is the same on any number of cores.
- `fast = true`, `shape = "hull"` and `"mesh"` cost more than boxes and spheres. A model of a crate does not need its own shape.
- With [`model = "rollback"`](networking.md#rollback) all of it is saved every few steps: 1.1 ms and 4 MB for 1,000 boxes, 7 ms and 22 MB for 5,000. For such games stay below about 1,000.

`cargo test --release -p skald-core --test physik -- --ignored --nocapture --test-threads 1 time_of` measures this on your computer.

## Moving things by hand

Characters walk by themselves. Everything else that a script steers, such as a ball, a tank, a beetle on the ceiling or the hero of a game seen from the side, moves with `e:slide`: it glides along obstacles, climbs steps and stays on the ground.

```lua
local r = beetle:slide(beetle.forward * 2 * dt - up * 9 * dt, { up = up, step = 0.1 })
if r.grounded then fall = 0 end
for _, h in r.hits do up = h.normal end
```

| Key | Default | |
|---|---|---|
| `up` | `v3(0, 1, 0)` | Any direction: walk on walls or around a planet |
| `step` | 0 | Climbs steps up to this height in m |
| `slope` | 50 | Steeper than this many degrees is a wall |
| `snap` | 0.1 | Stays on ground that drops by up to this many m |
| `push` | 0 | Pushes loose things with this force in N |

It returns `way` (how far it really went), `grounded`, `sliding` and `hits`, a list of `{ pos, normal, entity }`.
