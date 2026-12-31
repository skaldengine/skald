# The same result everywhere

Rewinding, rollback, replays and simulations on several computers only work when the same input gives the same bits. These are the places where that was lost once.

## What to avoid

| Source of difference | What the engine does | Where |
|---|---|---|
| `sin` and relatives: the C library of Windows computes them differently on newer processors (FMA3) than on old ones | `_set_FMA3_enable(0)`, as soon as a game uses rollback | `crates/skald-core/src/net/roll/mod.rs` |
| A multiplication and an addition in one go (FMA) round once instead of twice. On ARM the C++ compiler joins them by itself, machine code of a script only for `lerp` | Luau is built with `-ffp-contract=off`. `math.lerp` and `vector.lerp` are ordinary calls. So a function gives the same bits before and after it becomes machine code | `.cargo/config.toml`, `crates/skald-core/src/script/code.rs`, test in `script/hot.rs` |
| The order in which a search tree returns things | Results are sorted by their number | `crates/skald-core/src/phys/capsule.rs`, `phys/wall.rs` |
| Which thread reports a contact first | Contacts are sorted after the step | `crates/skald-core/src/phys/hits.rs` |
| Rapier keeps the order of its joints as long as it works, so it depends on the past | The order is made anew in every step | `crates/skald-core/src/phys/keep.rs` |
| A Luau table does not count its fields in the same order everywhere | Fields are sorted before they are used | `crates/skald-core/src/script/sim.rs` |
| Cameras: they stand somewhere else on every computer | In a shared round nothing counts as distant, and daylight for guards does not depend on the camera | `crates/skald-core/src/world/keep.rs`, `weather/day.rs`, `cars/streets/watch.rs` |
| Tiles of the navigation mesh that are finished at different times | What it still waits for and works on is part of the saved state | `crates/skald-core/src/ai/keep.rs` |
| The number of a thing. It counts everything that was there before, so one more stone far away gives every car that a script brings another one. A parked car took its number to choose the frame in which it looks at the ground again. The step changes the car a little, too little to see, but a spin makes much of little, and the drive goes on in another way | What spreads work over the frames comes from the thing itself, here from the place where the car came to rest | `crates/skald-core/src/cars/rest.rs`, test in `crates/skald-core/tests/steady_drive.rs` |
| Random numbers with a state | A number from seed, step, purpose and row. All cores may roll at once | `crates/skald-sim` |
| Things without a model on a server | They exist anyway, or everything after them has other numbers | `crates/skald-core/src/world/zone/face.rs` |

The number of cores must never change a result. For physics the test `threads` in the physics tests of `skald-core` proves it, for the simulation the checksums do. Whether several cores are worth it may depend on the clock, the outcome may not.

`crates/skald-core/src/net/roll/facts.rs` compares checksums between players and names what differs first. Begin there when a game drifts apart.

## Orders that matter

- **Water in block worlds, sand and grass** are always computed in the same order, or a recording ends differently. `crates/skald-blocks/src/play/flow.rs`
- **Traffic decides from the state before the step**, so the order of the cars does not matter. `crates/skald-drive/src/street/flow.rs`
- **Droplets of erosion run on all cores**, but only those at once that cannot touch each other. `crates/skald-land/src/shape/drops.rs`
- **What is counted every hour in a simulation stays valid until the next full hour after loading.** Otherwise a loaded game goes another way. `crates/skald-sim`
- **Commands are the only way into a simulation.** Steps and commands in the same order give the same result everywhere. `crates/skald-sim`
- **Every road finds its height alone.** Where two crossed, the later one cut a notch of a metre into the earlier one, and a fast car took off there. The later one is now pulled to the height of the earlier one over a long way. `crates/skald-land/src/way/meet.rs`
- **At a crossing the earlier road decides about the ground.** The two surfaces never have quite the same slope. When the later one shaped the ground last, the earlier one stood 20 cm above it on one side and was below the gravel on the other. `Line::yields` names the roads a line gives way to. Its own surface follows the ground there and lies 3 cm below theirs, so that they do not flicker. `Bed::sink` is taken off at the very end, or the blend of the second road would lift the ground through the first. Beside the first road its embankment already falls away, so mixing the two grounds there left a dip of up to 40 cm in the second. Its target height is mixed instead (`Hold`): it starts at the edge of the first road and reaches its own height 3 m behind the shoulder. `crates/skald-land/src/land/bank.rs`
- **Caves that touch are one field on one lattice**, cut into a shell per cave only at the end (`Land::shells`). Two shells from two lattices never meet exactly, however fine they are. Bricks of 4 × 4 × 4 cells lie only near the walls and the mouths, each cave with its own size of cell, a power of two times the finest: a dense grid with 1 m for a tunnel of 2.5 km would have been over a gigabyte because of a ramp of 30 m beside it. An edge belongs to the smallest of the four cells around it, which keeps the surface closed where sizes meet. A large cell that only its small neighbours see cut gets its point from their edges. The caves are joined with a hard `min`: a soft one pulls the floor down by 20 cm where two tunnels run into each other. It is also the same answer that `Volume::opens` gives to feet and plants. The mouths are looked for every 0.35 m however long the cave is, in windows of 128 m along it and only below its own width (`mouth.rs`): one grid over the whole cave had steps of 4 m with a tunnel of 2 km, and where the slope at the entrance was steeper than that, ground stayed in the tube. A slope that rises by the height of the tube within less than 0.35 m, about 87° with 8 m, can still be missed. `crates/skald-land/src/volume/`
- **A road that a layer of the land asks for** needs the finished ground, and the ground needs the road. The road is searched on the ground without these layers, after that it is fixed. `crates/skald-land/src/land/scout.rs`
- **The order of things that plants grow on is part of the random numbers.** The editor keeps it when it splits a scene. `crates/skald-edit/src/project/divide.rs`
- **Triangulation works on whole numbers**, so that a rounding error never decides. `crates/skald-nav/src/build/triangles.rs`

## Rewinding

- A game that is rewound a few steps has to be the same in every frame, not only at the end.
- A script gets the same answers in every pass. What the card answers in this one does not count. `crates/skald-cli/src/upscale/tape.rs`
- Values for the display of the menu are no part of the game, they differ when it is played again.
- After an error in a script the step did not reach the saving. It is due anyway. `crates/skald-core/src/script/net/lasting.rs`
