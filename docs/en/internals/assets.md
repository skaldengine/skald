# Meshes, textures, motion

`crates/skald-asset`, `crates/skald-files`, `crates/skald-read`. The formats are in [Architecture](../architecture.md#assets-and-formats).

## Simplifying meshes

The simplifier is good at closed surfaces and bad at everything else. Each of these rules exists because something disappeared, tore or grew spikes.

| Rule | Without it | Where |
|---|---|---|
| Corners at borders of materials are locked on all levels | Cracks | `mesh/cook.rs` |
| Each bone counts as a direction of its own in the error | A long straight body becomes triangles across many vertebrae, which stick out in every curve | `mesh/cook.rs` |
| Cloth gets an invisible wave as an attribute | Flat cloth becomes a few triangles and cannot fold | `mesh/cook.rs` |
| The normal weighs little for plants, but only for plants | Twigs keep too much. Icicles on a roof vanish on the street in front of it | `mesh/cook.rs` |
| Thin parts move outward until surface or volume are the same again | A round rod becomes a flat band inside of itself | `mesh/fill.rs` |
| Lost area of small loose parts counts as error | Scales, feathers and rings leave holes, and the simplifier reports hardly any error | `mesh/parts.rs` |
| A hole in a solid mesh counts as an error of three times its width, but never of more than half the radius of its group. Each group is looked at from six sides before and after. Only groups with open edges of the model are looked at, because a closed surface cannot tear, and it is a hole only where the same connected piece of surface remains on three sides of it, or where a piece is gone completely that goes on in the next group | A house whose wall pieces meet without common corners loses whole windows: from 400 m on dark ragged triangles stand on its facades, which look like shadows of a low sun. Without the condition of the remaining surface a lawn keeps thousands of blades far away, because one that is gone looks like a hole, and a rock because its outline shrinks. Without the piece that goes on, single windows stay dark: a group may hold a window whose wall lies in the next one, and there it looks like a loose piece. The simplifier reports an error of one window, and quality `high` allows two pixels of that | `mesh/holes.rs`, `mesh/hierarchy.rs` |
| Corners of a solid mesh that lie closer together than a millionth of its size are put onto the same place before anything else | Wall pieces of a house whose common corner was calculated in two ways differ in the last digit. For the simplifier and for the locks at the borders of groups they do not meet, and from afar a slit half a metre wide opens over the whole height of the facade | `mesh/clean.rs` |
| What is foliage is decided before corners are joined, and its corners stay where they are. A material is foliage if it falls into more than 200 loose parts, if more than half of them are still loose after joining, and if they are not set into another material | Two twigs that happen to touch become one part with more than 60 triangles, all 8,000 twigs of the tree count as solid, and from afar it is a bare trunk. Real leaves keep 99.9% of their parts, a wall of tiles becomes one | `mesh/leaves.rs` |
| After every step the corners of a triangle whose normal stands across its face take another corner at the same place, if one looks the right way | The simplifier joins a window pane with the side of its niche and keeps the normal of the niche. From 450 m on windows are dark in the sun and bright in the shade, in parts of triangles | `mesh/facing.rs` |
| More than 200 loose parts of one material are leaves, but not if most of them share all their corners with another material | The window panes of a large house are thinned out like the leaves of a tree, and from 450 m on one looks into the house | `mesh/cook.rs`, `mesh/parts.rs` |
| Hull and error only grow towards coarser levels | The cut is ambiguous, clusters overlap | `mesh/hierarchy.rs` |
| Hair keeps the direction of its width | Coarse hair stands on edge and the animal looks bald from afar | `mesh/foliage/blade.rs` |
| Fur and skin have separate budgets in ray meshes | Ten thousands of hairs take all triangles, nose and collar throw false shadows | `mesh/ray.rs` |
| Only a mesh whose triangles are leaves for more than a third gets the small budget of a plant for its rays | A house with more than 200 loose window panes counts as a tree, and its shadows come from the coarsest level at any distance | `mesh/cook.rs`, `mesh/rays/` |
| In the mesh of a plant for rays wood and leaves have an error of their own. Wood has no budget of triangles: its finest level always has the error of 2 mm, however many triangles that takes. Leaves get a quarter of the plant. The error that a model reports is that of the wood | The cards take the whole budget, and the error they need is allowed for the trunk too: 480 of 9,100 triangles are left, it stands up to 20 cm outside of the drawn one and shades it, a long black stripe in the sun. A budget of 8,000 for the wood was tried and failed: a bark of 9,144 was just above it, the next coarser step left half of it, 45 mm off, and the foot of the trunk was black all around. Every budget has such a hole just above it, so there is none. A larger limit for the error does not help either: the error of wood is halved in `cook.rs`, 6.1 mm by the numbers were 9.7 mm in truth. The finest level can have more triangles than the model: what crosses the border of a part is cut there. That is 6 to 23 % for two trees of a demo, and more when a card is as large as a part. The cards need no more triangles: a merged card is at least as large as both together. It is up to twice as large, because its box lies along the diagonal of the card | `mesh/rays/` |
| Cut-out textures keep their share of opaque points on every level | Trees get bald with distance | `texture/set.rs` |

`mesh/fill.rs` always computes from the original corners, never from the previous level, so nothing can grow from level to level. Three limits hold: no place gets thicker than 1.5 times, no part leaves the sphere around its original, nothing leaves the box of the mesh.

**Positions are rounded on one grid for the whole mesh**, and equal places give equal numbers in every cluster. That is what keeps seams closed. `mesh/paged/quant.rs`

**A page lists every page that holds something simplified from it.** Otherwise nobody there knows that something finer exists. `mesh/paged/build.rs`

## Memory while cooking

- A large picture needs ten times its finished size while it is cooked. On eight threads at once that was 10 GB. Who needs much waits in `room.rs` until others are done.
- That work runs on threads of its own. A thread of the shared pool that waits for parts of its work takes the next job meanwhile, and that one waits for the room the thread itself occupies: a deadlock.
- Two more ways into the same deadlock, both forced by tests in `room.rs`. If the system gave no threads for that pool, the work ran on the shared one after all; now it runs on one thread that is a pool of its own. And work that has room and asks for more would wait for itself: on the threads for cooking more room is counted, but nobody waits for it. This does not hold for threads that such work starts itself (`apart`): never ask for room there.
- On a busy machine the room is slow, not stuck. Every piece of work passes from thread to thread several times, and each time waits for its turn. Measured on Windows with 4 cores: 200 small pieces take 0.04 s alone; 64 take 9 s beside 8 programs that compute without a pause, 24 s beside 16, 55 s beside 32. So the tests in `room.rs` ask whether anything still moves, not how long it takes.
- Nothing inside of a room may take a lock that somebody holds who waits for room. Today nobody does: `Alone` and `Turn` are taken before the room and never inside.
- A `OnceLock` whose value is computed in parallel (`ways` in `mesh/fill.rs`) is safe only because a single group of a level holds a whole part. If two groups could ask for the same part, a thread that waits for its share could take the other group and wait for itself.
- One map of 4096 × 4096 takes 270 MB while computing, so colour, normal and ORM come one after the other. `texture/set.rs`
- 98 % of the packing time of a 4096 texture is in the levels above 512, so the small levels are made first and shown first. `texture/set.rs`
- Subdividing cloth has an upper limit. A model in centimetres instead of metres filled the whole memory. `weave/knots.rs`

## Reading files of others

- Nothing in a file is trusted. Numbers, references and materials are checked in `mesh/raw.rs`, or the cooking crashes much later.
- **A length in a file is compared with what is there before memory is taken for it.** A text file read as a mesh claimed a head of 1 GB and got it. Where the rest is compressed and its size unknown, the list grows with what arrives. `crates/skald-asset/src/packed.rs`, `crates/skald-files/src/lib.rs`
- Blender writes lamps in watts, a multiple of lumens. Others write per cent of something. `crates/skald-read`
- A take in which the figure really jumps must not be named `jump`: `skald/move` lifts the figure itself, and it would jump twice as high. `crates/skald-cli/src/import/motion/graph/mod.rs`
- Two imports at once, from Blender and the editor, would lose entries in `materials.toml`. The second waits. `crates/skald-cli/src/import/mod.rs`

## Files

- **A start opens no model only to learn its size.** A land of 16 km has 17,000 parts, and each of them was asked for three times, by the needs of the scene, by the world and by the list of all models. Every time six places were searched for a raw file that a part of a land never has, and the prepared file was opened twice. A virus scanner looks at every opening, not at the question for size and time. So `heads.index` keeps the heads with size and time of their files, and an entry counts only if both are still right. It is held only while a `Start` lives, `cooker/start.rs`. After that everything asks the disk as before, because the dev mode has to see each change.
- **During a start one list of `models/` answers which names have no raw file.** Only a "no" is believed, only for names of plain letters, and only if the prepared file is there. In every other case the disk is asked. Capital letters count as small ones, because Windows sees no difference, and a folder that cannot be listed switches the list off.
- **A file younger than two seconds does not enter the index.** Written twice within one tick of the clock of the disk, it could keep its size and its time. Two programs may write the index at once: each writes its own file and renames it, and whichever comes last is right, since no entry is believed without looking at the file.
- **A model is read through one opened file.** Every block used to open it again, about eight times for a small one. `crates/skald-files/src/grip.rs`
- **Windows lets one reader at a time into an open file**, so a pack is opened several times. A thread stays with its handle, because Windows reads ahead only for somebody who reads in order. `crates/skald-files/src/pack.rs`
- **A virus scanner holds a file that was just written.** Renaming over it is tried again for up to a third of a second. `crates/skald-files/src/replace.rs`
- **A cooked model says by which rules it was made.** They stand in the key beside it, `cooker/mesh.rs`. `mesh` compares the whole key, `mesh_info` only the version and the source, because it is asked for names and sizes and shall answer at once. What a build packs therefore goes through `mesh`, or a game ships the models of the version before an update. Far views of zones and the pieces of what breaks have no such words: `OUTLOOK_VERSION` and `SHATTER_VERSION` go up when a rule for solid models changes. Tiles and roads of a landscape have only `MESH_VERSION`.
- **Temporary names are unique.** With a fixed name two games that cook the same thing take the file away from each other. `crates/skald-files/src/lib.rs`
- **The mark of a build is written first, the table of contents last.** A build that was interrupted is recognised by the next one and cannot be read by mistake. `crates/skald-files/src/write.rs`
- **The text of a land is read again, but understood only once.** Every list of materials needs the `[[ground]]` of all lands, and each zone asks for that list about five times. A land with 22 MB of strokes cost a second per zone that way. Now the text is read and compared with a sum of what it said last time: size and time of a file would miss a change that keeps both, and an unsaved change in the editor has neither. Only the grounds, models and pictures it names are kept, not the strokes. Reading only `[[ground]]` gains nothing: the TOML reader has to walk through every row to find the next table, and a scene on that land needs the rest anyway. `land/known.rs`
- **All zones of one jump, and all scenes of one `skald check`, share one list of materials and shaders.** Comparing 22 MB for each of them would still take longer than building a small zone. Nobody else holds on to such a list, so a change of a file counts from the next frame on. `assets/steady.rs`
- **Asking for all drives must not touch them.** A missing network drive answers after seconds. `crates/skald-files/src/personal.rs`
- **A model may be there before its materials.** *Object › Figure to play* puts the figure into the scene as soon as its files are written, a moment before the materials are read again. An error there ended the whole editor. Now the model waits and is asked for again with every new list of materials. Whoever opens a scene still gets the error at once. `crates/skald-cli/src/engine/lacking.rs`
- **The films of the website are not in Git.** They are too large for it and lie next to the release `v0.0.1`. Without them the page shows stills. `.github/workflows/pages.yml`

## Examples of packages

- **What `example/` of a package has is lent for one scene.** `Assets::for_example` makes a copy of the assets whose packages have a stage, and only the world and the scripts of that scene get it. The assets of the game never change, so there is nothing to put back. `crates/skald-core/src/assets/example.rs`
- **Actions of an example stand after those of the game.** A pressed key is a bit at the place of its action, in recordings and over the network. Anything inserted before would press other keys. `crates/skald-ui/src/input/actions/example.rs`
- **The store of the game travels inside the store of the example**, as `_home`. Recordings, rewinding, reloading and a restart carry the store along anyway, a second field would have to be added to each of them. Only the store of the game is written to the disk. `crates/skald-core/src/save/home.rs`
- **What the graphics card or the sound output loads at the start is not lent.** It would have to be loaded and let go in the middle of a game. `ONLY_IN_A_GAME` in `crates/skald-packages/src/stage.rs` lists it, and a warning names the files.
