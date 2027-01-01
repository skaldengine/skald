# Known limitations

Skald 0.3.21 is an early version. Formats, script functions and commands can still change without notice.

Read this page before you plan a game, not after half a year. It says what does not work, what has never been tried, and what works differently from what one expects. What the engine can do is on the other pages, and what costs time is under [performance](performance.md).

## Does your plan fit?

| You want | How it stands |
|---|---|
| A 3D game for players with a graphics card that traces rays, on Windows | This is what Skald is made for |
| A 3D game for everybody's computer | No. Without mesh shaders and ray queries a 3D scene has water without swell |
| A 2D game | Yes, on many more cards. Hardly tried on older ones |
| A browser | Only 2D games, as [a trial](browser.md) |
| Phones | Only 2D games in a [browser](browser.md#on-a-phone), tried with an imitated phone only |
| Consoles, a Mac, VR | No |
| Linux | There is a [package](getting-started.md#on-linux). It is tried without a graphics card and with one that the processor imitates, never with a real one |
| A game for one player, or two to four at one computer | Yes |
| A game for a few friends over the network | Yes, tried on one computer only |
| A game for 64 players at once | Built for it, tried with simulated players only |
| A world of 100 km | No, landscapes reach 8 km from the origin |
| A project of several years that needs a stable base | Early. Names can change with every version until 1.0 |

## Hardware

- Tested on one machine: Intel Arc A750, Windows 11. NVIDIA and AMD cards are untested. If you have one, a [report](graphics-cards.md#a-report-from-somebody-elses-computer) helps.
- Required for all of 3D: Vulkan 1.3 with mesh shaders, ray queries and acceleration structures. Older cards draw it in a [simple way](architecture.md#drawing-without-mesh-shaders) that we tried only on a new card with these features switched off, nobody has reported it from a real older one yet. [2D games](2d.md) need only Vulkan 1.3. One real card of this kind has been reported so far, in a laptop with Intel UHD Graphics: the editor and 2D games run there, the games at 60 frames per second in battery saver mode. That is what somebody saw, not a measurement of ours. [`SKALD_AS`](graphics-cards.md#play-an-old-card) hides more, but does not replace the real card.
- Now and then a single frame takes twice as long as the others, although neither the processor nor the graphics card has more to do: about ten in ten seconds in a new third person game. `skald perf` and `--bench` count such frames as `stutters`. With `display.low_latency = false` there are fewer. Low latency has a [new rule](upscaling.md#latency) against that since, which nobody has measured in a game yet.
- On Linux nobody has run Skald with a real graphics card. A machine tries every step of [getting started](getting-started.md#on-linux) there, with a card that the processor imitates. A finished game has no icon there and leaves no [crash report](graphics-cards.md#after-a-crash) when it dies inside the driver, and `skald build` makes a game only for the system it runs on, a server also for others, see [Linux](shipping.md#linux).
- On Wayland a window that is completely hidden gets no pictures from the desktop. With an older driver the game can stand still until it is visible again, also as the host of others. For that there is the [server by itself](shipping.md#a-server-by-itself).
- macOS is not supported: the engine does not come for it and nobody has tried to build it. 3D cannot work there, because Vulkan on a Mac is MoltenVK, which has neither mesh shaders nor ray queries. For 2D there would have to be a shader compiler in `scripts/setup.sh`, a bundle with a signature, and somebody with a Mac.
- The engine's own [upscaler](upscaling.md), FSR 3.1 and frame generation work. DLSS and XeSS are connected, but have never run with the real libraries.

## Language

- The documentation, the messages and the editor are English only. A finished game speaks whatever its [texts](texts.md) say.

## World

- Models of characters have to fit into graphics memory as a whole. Everything else is streamed in pages, textures by size.
- Worlds reach about 4 km from the origin, [landscapes](land.md) 8 km.
- In a landscape, water is drawn within 500 m of the camera. Further away the ground is painted like water. Things and characters swim there all the same, with the same level and swell, but without [`sim`](scene-format.md#water-that-rises-and-runs).
- Only the ground of a [landscape](land.md#digging) can be dug, not a height map. Water does not flow into a hole, puddles stay where the hollows of the land were, and a thing without `mass` or `falls` keeps its height when the ground below it goes.
- Tracks in snow and mud are drawn within 24 m of the camera and come back with it. Every program of a [network game](networking.md) remembers those it saw itself, so who joins later finds none.
- A navigation mesh that [travels](ai.md#a-mesh-that-travels) only knows what is around cameras, players and characters. Whoever walks further follows a rough plan of the landscape, in steps of 32 m: a gap or a ford narrower than that may be missed, and walls, houses and dug ground are not in it. Without a landscape they go in the direction of the goal.
- A zone that leaves forgets what happened in it, unless the game asks for more with [`remember`](saving.md) or the script writes it into `store`.
- Characters [walk on fixed colliders](scene-format.md#what-characters-walk-on) and on loose bodies [from 25 kg on](physics.md), but not on each other. Ladders, ledges, ropes and water need the module [`skald/traverse`](traversal.md).
- A [simulation](simulation.md) draws what is in view up to the limit above. People in it walk on streets and in straight lines beside them, they do not use the navigation mesh, and entities do not collide with them.
- [Traffic](traffic.md) keeps its lane between two junctions and drives round what stands there, but does not overtake a slower car. Drivers see cars and characters, not crates, fallen trees or walls on the road. A saved game does not remember them.
- [Racing games](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md) burn fuel that weighs nothing. The line that dries first in the rain is on tracks only, not on the roads of a landscape and not in network games, and a saved game does not remember it.
- At most 32,768 entities with a model at once. What `far` hides does not count. The tiles of a [landscape](land.md) do and always have their place. The farthest entities are left out, and `skald perf` says how many are missing in the picture. Copies from [`[[scatter]]`](scene-format.md#scatter-many-copies) without `collide` do not count.
- [`relief`](scene-format.md#materials) is not visible to rays: it casts no shadow of its own and does not appear in reflections. Characters stand on the mesh below it.
- [Glass and veils](transparency.md) are traced by rays: no more than 4,096 things with them at once, and only 16 surfaces along one look. Glass in reflections of rough surfaces only colours what is behind it, without bending it. Ghosts and glass do not throw patterns of light from more than 16 bodies near the camera, and copies from [`[[scatter]]`](scene-format.md#scatter-many-copies) without `collide` throw none.
- [Decals](transparency.md#decal) do not lie on water, plants of `[[scatter]]` keep theirs only as long as they do not sway.
- Water with [`sim`](scene-format.md#water-that-rises-and-runs) is one surface per place: a breaking wave gets steep and foams, but does not roll over and enclose air. Loose bodies are carried by it but do not dam it up, fixed colliders do. At most 1024 cells per edge.
- Waves of a [`sea`](scene-format.md#a-sea-made-by-the-wind) lose height in shallow water, but do not bend towards the shore and do not roll over. Behind an island they are as high as in front of it. Ground further than 500 m from the camera does not calm them in the picture, although boats there feel it.
- Only water next to the camera gets foam that stays on the shore, wet shores and spray, within 48 m.
- The current of rivers with a `path` is computed for rivers within about 20 m of the view, further away it follows the path.
- [Clouds](weather.md) can be flown through, but nothing stirs them: a plane leaves no hole and no trail in them. They do not show up in ray traced reflections one by one: mirrors see them as part of the sky.
- There is one weather around the camera. [Regions of a landscape](land.md#regions) can have their own, which begins when the camera enters: standing in the sun you do not see the rain in the next valley. Only the front that passes when the weather changes is seen from afar.
- On cards without rays and with `graphics.reflections` at `low` or `off`, puddles mirror only the sky, so they are bright under trees and in gorges too.
- Reflections made with rays show things as dry as their material, except for glass: a wet road looks dry in a mirror.
- Lamps reach about 1 km from the camera. Beyond the distance `env.fog_far` they do not light the fog.
- Rays for reflections and glass see [`fog`](scene-format.md#env-light-weather-look) and [`[[mist]]`](scene-format.md#mist-spray-and-haze) along their own way, but simplified: the fog is even instead of patchy, a mist is looked up in three places and shows its wisps only where the ray is in it for less than 6 m, and one ray asks for the light in it. In glass the wisps, this ray and the glow of lamps in the fog are left out. The fog bank of the [weather](weather.md) and the blue of distant air are missing there. Surfaces too rough for rays of their own mirror the sky without fog. On [cards without rays](graphics-cards.md#optional-features) all reflections ignore the fog on their way.
- [Projector pictures and profiles](lights.md#pictures-and-profiles) are loaded once at the start.

## 2D

- A [2D scene](2d.md) is flat all the way: no models, no characters with bones, no cutscenes with 3D cameras.
- [Sprites in a 3D scene](2d.md#sprites-in-a-3d-scene) cast no shadow and are missing in reflections made with rays.
- Pictures are drawn as rectangles. [Figures of parts](2d.md#figures-of-parts-and-bones) turn and stretch each part as a whole, no picture bends. There is no import from Spine or DragonBones.
- Maps of rhombs and hexagons are for games seen from above: with gravity their slanted edges count as boxes.
- Shadows come from the outlines of bodies and tiles, not from the pictures.
- The camera does not turn.
- In the pixel style all layers share one grid of points, and only the picture as a whole moves by less than a point. So a figure that the camera follows trembles by up to one point against the gliding background, and layers with a `parallax` other than 1 by up to half a point. Rounding camera and figure together would only move the tremble to the background; without any, every layer and the figure would need a picture of its own.

## Game code

- In a [split screen](building-blocks.md#skaldplayers) the echo of the room, `world.weather`, the wind that moves cloth and the grip of roads follow the first picture, and there is no frame generation. Every picture costs about what a whole one of its size costs.
- [Playing together](networking.md) has only been tried on one computer, over simulated bad lines and between programs on it. Nobody has played it over the internet yet, neither directly nor through a [relay](networking.md#rooms).
- A [world that stays](worlds.md) runs in one program and shows one scene at a time. It was tried with simulated players only, never with 60 real ones.
- A [relay](networking.md#rooms) is needed for a room, and nobody runs one for you. Relays and all connections use IPv4. Where both routers give every connection a new port, everything stays on the relay, which makes the way longer.
- On a server, [simulated water](scene-format.md#water-that-rises-and-runs) of a [landscape](land.md) lies only around its own camera, not around players far away from it. With `rollback` a lake of a landscape with `sim` is flat for whatever swims in it.
- A game with a server computes walking, [climbing and swimming](traversal.md#with-a-server) figures, [mounts](riding.md#with-several-players) and [cars](cars.md) ahead. Carts, boats and loose bodies answer after one round trip.
- A [building](physics.md#buildings) does not feel the weight of characters and cars, and wind and earthquakes do not load it. What it can carry is worked out for the building at rest, so nothing sways before it breaks.
- That a figure falls is not shared. Rubble that knocks somebody over (`knock` in [`[ragdoll]`](physics.md#ragdolls)) can do so on one computer and miss on another, because every program lets its own rubble fly. Where it matters, leave `knock` out, let the server decide, share a field such as `down` and call `e:fall` where it changes. With `rollback` everybody sees the same.
- With `rollback` every program is one player: two people at one computer in a [split screen](building-blocks.md#skaldplayers) can only join a [server](networking.md#two-people-at-one-computer) together. A [simulation](simulation.md#several-players) is not shared with it either.
- Rules are Luau. A script that runs for three seconds without yielding is stopped with an error, and one that computes for thousands of things in every frame belongs into Rust, into a [simulation](simulation.md) or into a [`[[compute]]`](shaders.md#memory).
- A script reads the files of its game with [`data`](scripting.md#maths-and-helpers) and keeps things in [`store`](scripting.md#store). It writes no files of its own and knows neither the date nor the clock of the computer: `os.clock` is the time of the world, so that a recording plays again exactly.
- One [conversation](dialogue.md#limits) runs at a time, and a [quest](quests.md#limits) runs once. Quests and facts are not shared in a network game by themselves.
- Bots of [matches](matches.md) drive a [vehicle](weapons.md#vehicles) to places and never chase anybody with one. They do not give way to each other: where two meet on a road for one, both stop, and the one who loses patience gets out.
- If the player who hosts leaves, the game ends for the others, unless the game sets [`hand_over`](networking.md#when-the-host-leaves). With `model = "rollback"` nobody takes over, not even in a room.
- [Talking](networking.md#talking) has no echo cancellation and no noise suppression: with loudspeakers instead of headphones the others hear themselves. It does not exist with `model = "rollback"`.
- The settings menu speaks English and German. Other languages need [translated words](settings.md#skaldmenu).
- Camera obstruction tests do not include characters.
- The sound engine knows colliders, not models: what has no collider neither reflects nor muffles. Sound goes round one or two corners, not through a whole maze.
- 5.1 and 7.1 mix all sounds in the plane of the loudspeakers. Height is only audible with headphones.

## Tools

- Only one dev mode per project at a time.
- An open editor counts as that dev mode. The commands of the terminal then talk to it, see [working beside others](editor.md#working-beside-others).
- The [debugger](debugging.md) for scripts makes them several times slower while it is on, and it has no step backwards: `skald rewind` goes back in time instead. In VS Code it was only tested through the protocol both speak.
- The panel for scripts in the [editor](editor.md#scripts) completes words of the engine and of the script. Names of the game, such as objects, models and sounds, it does not, and in TOML files nothing. [VS Code](completion.md) also explains a word one points at. The [nodes](editor.md#nodes) are for surfaces only.
- `skald film` needs `ffmpeg` on the `PATH`.
- `skald playtest` and [bots](testing.md) find where somebody gets stuck, falls out of the world or cannot win. Whether a game is fun they do not know.
- Neither `skald.exe` nor a finished game is signed. Windows may warn at the first start.
- Finished games know no shop: achievements from [`skald/feats`](building-blocks.md#skaldmap-skaldhints-skaldfeats-skaldcodex-skaldquick) stay in the profile on the computer of the player, and there is no overlay, cloud save or list of friends of a platform.
- Pack files are not encrypted. Whoever has Skald can see the names of what is inside, see [Shipping](shipping.md#what-comes-along-and-what-does-not).
- The list of [packages](packages.md) holds only those of Skald so far. Others come from Git or from a folder, and no command puts your own into the list yet.

## Assets

- `skald import` reads models as glTF 2.0, VRM, FBX, [USD](importing.md#usd) and OBJ, and scenes of [Godot](importing.md#from-a-godot-project) and [Unity](importing.md#from-a-unity-project), no `.blend` or other project files. Transparency that varies from place to place becomes even. Animations of objects without a skeleton only arrive with a [whole scene](importing.md#things-that-move). [What becomes of a file](importing.md#what-becomes-of-it) has the full list.
- Characters need a human skeleton, or legs that reach the ground for an [animal](beasts.md). Everything else is a rigid model or a bone chain.
- [Animals](beasts.md) walk, swim and fly, but do not climb, unless a [recording](beasts.md#an-animal-from-an-asset-pack) shows it. Recorded gaits do not place their feet on steps and stones. Flying creatures are bone chains [moved by a script](scripting.md#skaldcreature) or animals with [wings](beasts.md#wings). There is no ready behaviour for birds that take off and land by themselves.
- [Riders](riding.md) show clips with key poses, no recordings. Strokes from the saddle are not computed ahead with a server.
- Rays do not see single hairs, neither those of the model nor [grown ones](hair.md#limits): fur casts the shadow of the skin below, and mirrors show the skin.
- [Films](ui.md#films) have to be converted first and are larger than an mp4, at most 1 GB each. They have no subtitles and no transparency, and a script can pause or stop one, but not jump in it. One has been played on a graphics card, an Intel Arc A750, without a window. Whether it runs without stutter in real time, and whether sound and picture stay together, nobody has checked yet.

## Numbers

What exceeds one of these is left out or refused with a message. The full table of what the renderer can hold is under [fixed limits](performance.md#fixed-limits).

| | At most |
|---|---|
| Things with a model at once | 32,768 |
| Things with glass or a veil at once | 4,096 |
| Decals in the world | 8,192, on one thing 24 |
| Particles at once | 262,144 |
| Trails at once | 4,096 |
| Lamps from particles | 32 |
| Pictures on a split screen | 4 |
| Distance from the origin | about 4 km, in a landscape 8 km |
| Cells along one edge of simulated water | 1,024 |
| Players on a server | 64 |
| Voices of the sound engine | 160, of which a game sets 56 as its own limit unless it says otherwise |
| Length of one script call without yielding | 3 seconds |

## Limits on other pages

These pages have a section of their own about what does not work:

- [Animation](animation.md#cost-and-limits) and [faces](faces.md#limits)
- [Dialogue](dialogue.md#limits) and [quests](quests.md#limits)
- [Effects](effects.md#limits) and [shaders](shaders.md#how-it-works-and-its-limits)
- [Hair](hair.md#limits)
- [Settings](settings.md#limits)
- [Sound](sound.md#cost-and-limits)
- [Traversal](traversal.md#limits)
- What is missing compared with [Unity](from-unity.md#what-is-missing), [Unreal](from-unreal.md#what-is-missing) and [Godot](from-godot.md#what-is-missing)

## Something is missing here

If you find a limit that is not on this page, it belongs here. How to report it is in [CONTRIBUTING](../../CONTRIBUTING.md). A [report](graphics-cards.md#a-report-from-somebody-elses-computer) from a card that is not an Arc A750 is worth the most at the moment, also if everything worked.

## Steering wheels

- [Steering wheels](settings.md#steering-wheels) are read with force on Windows only. On Linux a wheel arrives the way it did before, as a gamepad whose buttons may be in the wrong place, and without force. In a browser there are none.
- Nobody has tried it on a real device yet. What is proven is the way from a made-up wheel to the car and back. Not proven are: which devices are found, the order of the pedals, whether the push that finds out the direction of the force moves every wheel, whether 40 % feels right, and what happens when the program of the maker holds the device at the same time.
- One wheel at a time gets the force. With a split screen it takes the place of a gamepad.
- Force needs the wheel for the game alone. If another program holds it, the wheel steers but does not pull.
- Gears of an H shifter are buttons, no gear is chosen from them by itself. Displays and lights on a wheel stay dark.
