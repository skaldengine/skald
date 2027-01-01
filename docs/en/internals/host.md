# Processor, window, tools

`crates/skald-work`, `crates/skald-cli`, `crates/skald-edit`, `crates/skald-editor`, `crates/skald-sound`. Measured numbers of whole scenes are in [Performance](../performance.md).

## Threads

- **Work of a frame has threads of its own, not those of rayon.** A frame would hang behind a texture that is being unpacked. Whoever shares work computes along, so without help it takes as long as alone. `skald-work/src/jobs.rs`
- **A helper stays awake for a moment.** Often something follows in the same frame, and waking up takes 10 to 50 µs on Windows. `jobs.rs`
- **Two cores stay free** for driver, sound and loading. More than seven helpers gained nothing in any scene. `jobs.rs`
- **Loading lets others go first**, or the frame waits for a core that cooks a texture. `skald-asset/src/room.rs`. The threads for ground and plants of a landscape stop doing so while a picture waits for them, after a start, a change of scene or a cut. `skald-render/src/land/team.rs`
- **The ground of a landscape can wait for other programs.** Once, 844 pieces took 90 s instead of 1.4 s. No piece touches a file or waits for a fixed time, but their threads and the one that uploads them had lower priority even while the picture waited for them, and hand over to each other for every upload, which waits for four answers of the graphics card where there are rays. A virus scanner and shader compilers ran beside it. What of this cost the time was not measured, so the log now says it: `What the ground took: …`. `skald-render/src/land/cost.rs`
- **With one thread long work is an `async` function that rests.** `rest().await` after each thing, file or tile hands the time back once 4 ms are over (`aside_in_pieces`, `spare`). There is no executor and nothing wakes anything: with several threads, and for whoever cannot wait, `through` runs the same function in one go, and `rest` costs one look at a thread-local value. A `part!` must not be open across a rest, or the time of the frame in between counts for it. The compiler refuses that where the work has to be `Send`. `within` opens the part again for each piece. `skald-work/src/rest.rs`, `aside.rs`
- **The zones of a jump are prepared side by side, but enter the world one after the other.** Numbers of things and all that follows from them stay the same as with a single thread. As many are under way as there are helpers and shares of 512 MB of free memory, at most eight. A zone that brings a height map changes the ground for those behind it. What was prepared on the old ground is made again, and from then on only one is under way, so such a world is as fast as before and not faster. While somebody drives nothing changes: there the zones have time, and more threads would only disturb the frames. `skald-core/src/world/zone/side.rs`
- **Large lists are kept from frame to frame.** A new list of 8 MB costs 2000 page faults, more than filling it. `skald-work/src/spare.rs`
- **Deep scripts and large scenes need more than the usual 2 MB of stack.** `skald-cli/src/tools/crew.rs`

## Measuring

- A section costs two looks at the clock, about 60 ns, and only while somebody watches. `skald-work/src/scope.rs`
- There are two clocks: the one on the wall, and one that only runs while the thread computes. The second stays useful on a busy computer. On Windows it counts in steps of 16 ms. `skald-work/src/clock.rs`, `lanes/sys.rs`
- On Windows memory can be used up although some is free: what programs were only promised counts as well. `skald-work/src/memory.rs`
- Compare only measurements with the same bot, size and quality. `skald-work/src/history.rs`
- `--bench` keeps every single frame, because means hide hitches. `skald-cli/src/window/bench.rs`
- `skald calm` blurs a little before it compares. Without that every edge that is a bit softer and moves counts as flicker. `skald-cli/src/calm/score.rs`

## Reloading a file

- **The pictures before and after took longer than the change.** In the demo *Klamm* on an Arc A750 a saved value needed 3.6 to 4.0 s until it was in the picture, 0.9 to 1.0 s of it for the picture before and 0.8 to 1.0 s for the one after. Nobody had asked for them. Measured with 0.3.23 on 2027-01-01. `skald-cli/src/dev/photos.rs`
- **A few reloads took 7 to 36 s, and nobody knows why.** The change itself took up to 28 s, but the pictures and even writing the PNG files were slower too, so the computer was held up and not one place in the code. Ruled out: a scene that starts from the beginning, a loop of reloads, a driver that started again, programs of the graphics card that were made anew. Nothing was written down that would tell memory, disk and other programs apart. Therefore each reload now says how long the processor worked and the card was waited for, and how much memory was free. `skald-cli/src/dev/took.rs`
- **The fog of *Klamm* makes the world again, and has to.** A script reads `world.env.fog` at the start and mixes its own values from it later. The new value would be overwritten or mixed twice. The line in the log names the key.
- **A thing counts as used as soon as a script has ever got its handle**, even if it let go of it. One bit per thing is enough for that. `skald-core/src/script/entity.rs`
- **The old game is kept for the picture before**, which needs the memory of a second world until the next change. The models and materials that only the old one has are asked for again with it, or the picture before would have holes.

## Pace of the frames

- **A frame is sent just before the card is done with the last one.** Earlier it only stands in line and gets older. `skald-cli/src/engine/aside.rs`
- **Drawing while the next step is computed helps only when the processor is the limit.** Otherwise the input just takes longer. `skald-cli/src/engine/aside.rs`, `session/regulate.rs`
- **Outliers upward count at once, going down is slow.** `skald-cli/src/window/app.rs`
- **Pictures of the window are fetched before the input is read**, so nothing waits between input and picture. `skald-gpu/src/swapchain/acquire.rs`
- **Large windows start with a smaller share of the resolution** and work their way up. `skald-cli/src/window/loading.rs`
- **The loading screen is drawn by the processor**, there are no shaders yet. `skald-cli/src/window/canvas.rs`

## Work behind the editor

- **The result is laid down before the window is woken.** A thread that asks for a new picture and then ends can lose the race on a slow computer: the picture looks for the result a moment too early, and an editor at rest draws no second one until the mouse moves. `Later` keeps the order. `skald-editor/src/job.rs`
- **After a deed the windows *Versions* and *Packages* wait for a look that began later.** Git and `skald package list` need seconds on a slow computer. Until then the old state would contradict the message, such as "This game keeps no versions yet" beside "Kept: The first version", with a button that can only fail. `versions/work.rs`, `packages/work.rs`
- **What somebody waits for runs with normal priority**, films, imports and the bots of a check below it. Windows gives a program of lower priority next to nothing while others keep all cores busy.
- Two tests of these windows were red on Windows on 2026-12-26 because the machine stood nearly still: less than 210 pictures in at least 45 seconds, a message of 3.5 seconds was still there. In the same minute a test of the shaders started about 80 compilers at once.

## Windows and Linux

- Full paths begin with `\\?\` on Windows. Other programs cannot read that, so it is taken off. `skald-cli/src/place/mod.rs`
- A finished game belongs to no console. For help and errors it borrows the one of its caller. `skald-cli/src/packaged.rs`
- An error at a start without a console gets a window of its own. `skald-cli/src/alert.rs`
- Linux finds the icon through a `.desktop` file named like the program, with Wayland and with X11. `skald-cli/src/window/mod.rs`
- A finished program stays in the list of Linux until somebody asks for it. `skald-editor/src/files.rs`
- Files from a web page may not start on Linux until one allows it. `skald-cli/src/tools/build/mod.rs`
- A folder on the network that does not answer would stop the window every three seconds, so it is asked beside. `skald-editor/src/projects/mod.rs`
- **Windows does not rename a folder while a file in it is open**, and a virus scanner opens every new one. Three seconds were too short for a package of 20 files and a slow scanner, so the finished folder is tried for 30. Whoever loads it can stop meanwhile. `skald-fetch/src/disk.rs`
- **Windows reports a change of a file with two names (a hard link) late.** Written through one name, the folder of the other hears nothing until the file is next opened there, and that was the engine cooking the model: the dev mode took it for a change and started the scene again. So it remembers size and time of what was read, and a report without a difference counts for nothing. Reading an ordinary file reports nothing. `skald-core/src/assets/cooker/known.rs`
- Git may check files out with `\r\n`. They are always written with `\n`. `skald-edit/src/effect.rs`
- The C++ parts are compiled with `NDEBUG`. Without it they run all inner checks, and every check carries the path of its source file. `.cargo/config.toml`

## Crashes

- The recording always runs, because who crashes can no longer collect anything. Nothing leaves the computer by itself. `skald-cli/src/crash/mod.rs`
- Reading the last messages must not wait: the crash can have happened in the middle of one. `skald-cli/src/logger.rs`
- Each run of `skald doctor --report` is a process of its own. When the driver crashes, the report survives and says at which picture. `skald-cli/src/doctor/trial.rs`
- A decoder that crashes ends only its own sound. If it took the thread along, no later sound would ever come. `skald-sound/src/clip`
- A crash while loading is an answer as well. The game would wait for that piece forever. `skald-cli/src/engine/supply.rs`
- After a crash a foreign program can have the port of the dev mode. It is asked who it is. `skald-cli/src/dev/lock.rs`

## Sound

- Without a device everything goes on silently. Orders would pile up otherwise, and later all sounds would come at once. `skald-sound`
- Peaks are taken back from 1.5 ms before they come. `skald-tones`
- The filters for headphones come from the SADIE II database (Apache-2.0), computed by `art/hrtf.py`.

## Films

- A film is Motion JPEG in an AVI file, `skald-video/src/avi.rs`. AV1 was tried first, because it is small and nobody has to pay for it. `rav1d` 1.1 without assembler manages a trailer in 1920 × 1080 with 17 to 25 pictures per second on one thread and 40 to 61 on all of a GitHub runner, with single gaps of 0.15 to 0.47 s. That is too slow for 60. Its assembler needs `nasm`, which neither every computer nor the Linux runner has. `rav1d-safe` is under the AGPL. H.264 can cost its seller money.
- `zune-jpeg`, which reads the pictures of a game anyway, manages 190 to 316 pictures of the same trailer per second on one thread, so the program hardly grows. Every picture stands alone: leaving some out or going back costs nothing. The price is the size, about 85 KB for a picture of that size.
- The decoder gives red, green and blue at once, so a film is a picture of the interface like any other (`Sheet::swap`) and needs no shader. It works in every way the interface is drawn. JPEG always means the matrix BT.601 with the full range, whatever the film had: `skald video` has to ask for it, otherwise ffmpeg keeps BT.709 and red turns orange.
- Only `Sheet::edition` tells the way that paints the interface on the processor that a film went on: places and order of the drawing stay the same. `skald-render/src/frame/ui/painted.rs`
- The time of a film is the time of the game, never that of the sound, or a recording would end it in another tick. In a window the picture is shifted by what the sound is ahead or behind. A frame longer than 0.05 s counts as 0.05 s in the game, so after a hitch `ended` comes that much later than the end of the sound.
- `ended` waits one tick after the time is over, so that the last picture was on the screen.
- Pictures in `ui/` are no way to play a film: all of them are unpacked at the start and stay, with their smaller levels, in memory and on the card. In 1920 × 1080 that is 11 MB each, 4.2 GB for 380. `skald-ui/src/text/mod.rs`

## Editing files

- Before saving, the editor looks whether somebody else changed the file, and takes those changes in. If one file cannot be written, the others still arrive. `skald-edit/src/project/disk.rs`
- Settings that cannot be read are copied aside before the editor writes its own. A typing error must not cost them. `skald-editor/src/files.rs`
- A field gives its text when it loses the focus, and that takes a frame of its window. So a window that owes a text is drawn before the others once another one gets the focus, or *Save* there would miss it. A minimised window draws nothing, its text stays in the field. `skald-editor/src/shell/leave.rs`
- Values that equal the default are not written. `skald-edit/src/project/structure.rs`
- A slider follows the way of the mouse, not the rounded value, or it sticks. `skald-editor/src/inspector/slide.rs`

## Profiles in `Cargo.toml`

Every line is measured, see [Compile time](../architecture.md#compile-time). `lto = "off"` switches off inlining across code units: with it, one changed line compiled the whole core again. There are many small units, because rustc mixes a few large ones by size, and differently after every change. Foreign crates are compiled once and thoroughly: physics, fonts and unpacking run in every frame. Small hot crates of the engine are compiled in one piece.

## Upgrading a game

`crates/skald-upgrade/src/words/` replaces the names from before 0.3.0 and runs before the conversion to objects.

- It runs for every game without `engine`, or with one below 0.3.0. That can also be a game that already has the new names, so the step has to change nothing in it.
- A word is replaced only where its meaning is certain: `"an"` is a marker after `ev.name ==`, and part of a German sentence elsewhere. `place.rs` finds out what a text in a script is for. What stays unclear goes into `look_at`.
- `held` as the name of the main figure is replaced everywhere or nowhere. In real games the same word is also a module, a model, a team, a motion library and the English "held", and half a renaming breaks the game.
- `<name>_waffe` is replaced only if there is a figure `<name>` and no thing that the game itself calls so.
- The old and the new files wait in `.upgrade/` of the game until the last one is swapped, with `journal.json` as the list. The copy in `cache/upgrade/` is not enough: people move a game or empty the cache after a crash. `skald-upgrade/src/disk.rs`
- `upgrade.json` beside the kept files says what `--undo` may take back. It holds a hash of every new file, and is written before the first swap and removed when the upgrade fails, so that a failed one never counts as the last.
- Taking back is an upgrade in the other direction and goes the same way, so a power cut in the middle of it leaves the upgraded game.
- `crates/skald-cli/tests/old/` is a game with every one of the words. A test upgrades it and lets its bot play.
