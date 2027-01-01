# Physics and figures

`crates/skald-core/src/phys`, `src/anim`, `src/world`, `crates/skald-body`. What a game can do with it is in [Physics](../physics.md) and [Motion](../motion.md).

## Working with rapier

- **Fetching a body to change it makes rapier sort it in anew.** Look first whether a change is needed. `phys/float.rs`
- **When the faces of a pair have other numbers from step to step, rapier has to be told.** Otherwise its solver remembers the number of a face that is gone, computes with a wrong one or aborts. `phys/ask.rs`
- **`as_composite_shape` creates triangles for a stone.** Ask for the kind of shape first. `phys/ask.rs`
- **Bodies whose place or speed is no longer a number are held**, and it is said once with the name of the thing. `phys/sane.rs`
- **Speed has an upper limit.** Something faster makes the ground of whole countries when the land is streamed. `phys/sane.rs`
- **Long frames are computed in pieces.** Stacks slide and chains tear otherwise. `phys/step.rs`
- **A figure that is stuck comes out at most 10 cm per frame.** `phys/capsule.rs`
- **Several cores are used from a number of awake bodies on.** A thousand cost one core 1 ms. On a busy computer the cores hold each other up, then one alone is up to a hundred times faster. `phys/many.rs` measures that and waits longer before each new try.
- **Games that run beside each other, as in `skald test`, have one core each.** All would wait for the same one otherwise. `phys/many.rs`

## Cars

- **The body of a car does not meet the road and the land in rapier.** `ground` in `crates/skald-drive/src/car/body.rs` sends a ray from the centre of gravity to each of 14 corners, the wheels send theirs downwards. So these contacts are in `car.out.scrape` and not among the crashes.
- **A ray on a land is only answered once the point lies on the surface.** Three quick steps towards the slope are enough for a wheel. A flat ray to a corner runs far away on a wavy land and is anywhere after three steps, also in the air above it. Then the ray is searched from its start. `cars/meet.rs`
- **Without a height map a car meets the same plane at height 0 as everything else.** `World::height` is empty then, and the rays of a car once took that for no ground, so cars fell through `height = ""` while characters stood on it. Two things are only so without a map. A collider up to 2 mm below the plane wins, because a plate with its top at 0 is the usual floor of such scenes and its surface should count, not that of the plane, whichever the rounding prefers. And where a track that goes below 0 lies under the car, the plane is not there, otherwise a car that jumps would land in the air. `cars/floor.rs`
- **The verge of a track falls by 3.5 cm a metre and soon lies below the meadow.** A road at 0.03 with a verge of 2.5 m ends at −0.06, with a wall 5 m away at −0.2, and the wheels sank into the grass that is drawn at 0. Without a map the plane therefore wins over a verge below it and keeps the surface of the verge. The whole track has to lie above 0 for that, its banked edges too.
- **Shots and thrown models treat the plane as ground only where nothing fixed lies below it.** `Phys::plane` looks straight down from the point where the ray meets height 0. So a shot from above still reaches a cellar, a pit and a track below 0, and a ray that starts below 0 never meets the plane. A shot at a character more than 1 m below 0 passes as well. Rays between two points, for sight, for cover and for lamps, do not ask for the plane: if both ends are above 0 it cannot lie between them, and if one is below, it must not. Particles drawn by the graphics card meet what is drawn and need no map. `world:ray` always counted the plane, from everywhere, and still does.
- **Downforce is worth less to a driver than weight.** A tyre pressed twice as hard holds clearly less than twice as much. A driver who counts all of it asks for more in long fast bends than the tyres have, and the car slides out over the front. `Skill::keeps` is the share that is left at a speed, 1 for a car without wings. `crates/skald-drive/src/track/speed.rs`
- **The force on a steering wheel is an output only.** `crates/skald-drive/src/car/feel.rs` reads the tyres and writes into `Car::feel`, never into `State`. Recordings, ghosts and the line between two computers stay as they are, and a test compares two cars with different shares bit by bit. The network puts `feel` back together with `out` before it repeats steps.
- **The tyre alone makes the wheel light early enough.** With trail `t` of the tyre and `m` of the caster the torque is `F · (m + t · (1 − 0.9 ρ))`. For the cars that come along its peak lies at 0.58 to 0.64 of the slip at which the tyre holds best, and at twice that slip 0.5 to 0.7 of it are left. The kart has so much caster that only 0.8 was left, hence its `trail = 2`.
- **The lift of the inner wheel by `scrub` and caster is left out of the torque.** In a fast bend nearly all weight is on the outer wheel, where the same lever pushes the other way, and a kart would lose a third of its force where it should be heaviest.
- **Torque is smoothed with 12 ms and may change by 12 a second.** The tyres build up their force over a distance already. Only grip jumps, where one surface ends, and there the limit spreads it over several steps.
- **Direct steering is recognised by the value.** A script that sets `car.steer` to exactly what the wheel says steers directly. That needs no list of devices, works on the computer that checks the moves of a player, tells whose wheel gets the force, and leaves cars alone that a script drives by itself. `crates/skald-core/src/cars/hands.rs`

## Breaking things

- **Hulls of neighbours that were connected a moment ago overlap a little.** Deeper than 8 mm does not count, or the solver throws whole pieces of wall into the air. `phys/joint/apart.rs`
- **What a bullet knocks out must not stop the bullet**, and what it knocked out would get stuck in the hole. Both ignore each other for a moment. `phys/joint/apart.rs`
- **Mass and centre of a lump are computed once after all cracks.** For each single one, a wall of a hundred stones cost five thousand computations. `phys/chips.rs`
- **The lever of a splinter is limited**, or it spins like a top. `phys/chips.rs`
- **A body that breaks a wall keeps the momentum the wall would have cost it.** `phys/chips.rs`
- **A figure that wedges itself between two posts has no speed left to break them with.** Its real speed counts while it runs. When it has stood still for 0.4 s although it wants to walk, the speed it could reach in half a second counts once. Whether it stands still is measured over the whole step: it walks in and is pushed out again by the same amount. `tick/blow.rs`, `tick/walk/mod.rs`
- **A piece at the foot of a building is held by the ground, and no bond says so.** Nothing could tear it off, so the single post of a footbridge stopped an ogre of a ton forever. A blow now takes the hold away from a foot without bonds. `world/wreck/load.rs`
- **Rubble of a building is saved while it still moves, too.** Only what had been calm for 0.2 s used to be saved. Two blocks that rocked on each other at 4 cm/s were missing in the save, stood in the air again after loading and fell a second time. Without its speed a piece in the air simply falls from where it was. `world/wreck/share.rs`
- **Panes without a back get a thickness for breaking.** Only the broken edge of it is drawn, or a ray would hit each shard twice. `crates/skald-asset/src/shatter/sheet.rs`
- **Points of a cut are rounded, and the winding number uses the rounded ones as well.** Hair-thin triangles land on the wrong side otherwise. `crates/skald-asset/src/shatter/cut.rs`

## Water

- A part is not lifted by the water it pushed up itself, or both rock each other higher and higher. `phys/hull.rs`
- Damping in the air does not hold in water. Everything would lag behind the current. `phys/float.rs`
- A sleeping body stays asleep while the water around it is as it was. `phys/float.rs`
- Computed basins never take more partial steps than allowed. The water runs slower for once instead. `src/basin/basin.rs`

## Figures

- **A foot that cannot reach its place hangs a little higher above it.** If the leg pulled it towards the hip, it would slide over the ground. `anim/motion/feet.rs`
- **The heel lifts when the leg is too short**, uphill and on stairs at the back foot, downstairs at the front one. How far the hip sinks is decided before that, or it would stay up. `anim/motion/heel.rs`
- **Steps get shorter on stairs.** The hip hangs between three steps otherwise. `anim/gait.rs`
- **At walls, on ropes and in water the poses come from keys, not from recordings.** Only the keys know holds for hands and feet and a body that is not upright. `anim/motion/hang.rs`
- **Distant figures get a new pose less often and glide in between**, always from the shown pose on. They are staggered, so that not all are due in the same frame. `anim/far.rs`
- **A muscle must not pull to where the shoulder cannot go.** It would turn the trunk. `anim/doll/catch.rs`
- **When a recording is chosen, the way and the push count more than the pose.** Who jumps from standing always has another speed in the first frame. `anim/acts/choose.rs`
- **Shoulders and hips on a wall come from the place of the body alone.** Several steps in one frame would all see the same old pose, and on the server another one. `traverse/apply.rs`
- **Looped recordings are compressed around the beginning.** The error grows with every round otherwise. `crates/skald-asset/src/motion/take.rs`
- **Before its first pose a figure has its bones at rest where it stands.** They would be at the origin of the world otherwise, and a lamp hung into a hand in `start()` with them, until the first step. `tick/attach.rs`
- **Cloth uses bundles of four threads that share no loose point**, in the order of the threads, so the pull of a seam still reaches the hem in one round. `crates/skald-body/src/cloth/quad.rs`
- **Wind never pushes cloth faster than the wind itself**, or small steps make light cloth swing up. `crates/skald-body/src/cloth/air.rs`

## Walking

- After a tile of the navigation mesh was rebuilt, polygons have other numbers. Remains of an older search lead a path in circles. `crates/skald-nav/src/build`
- A freed place gets another tile only after a number of changes. Until then everybody has noticed that the path is gone. `crates/skald-nav/src/lay.rs`
- A line that runs almost parallel to an edge does not count as crossing it. It would end at the wall beside it. `crates/skald-nav/src/find/ray.rs`
