# Known limitations

Skald 0.0.1 is the first public version. Formats, script functions and commands can still change without notice.

## Hardware

- Tested on one machine: Intel Arc A750, Windows 11. NVIDIA and AMD cards are untested. If you have one, a [report](graphics-cards.md#a-report-from-somebody-elses-computer) helps.
- Required: Vulkan 1.3 with mesh shaders, ray queries and acceleration structures. There is no fallback for older cards.
- Linux compiles in the automatic build, but nobody has run it there with a graphics card.
- The engine's own [upscaler](upscaling.md), FSR 3.1 and frame generation work. DLSS and XeSS are connected, but have never run with the real libraries.

## Language

- The source comments are German.
- Keys in the files and functions in scripts are mostly English. Easing names, combat markers, particle kinds and the keys of `skald/crowd` are German. They are listed under [German words you will meet](getting-started.md#german-words-you-will-meet).

## World

- Models have to fit into graphics memory for the current scene and its nearby [zones](scene-format.md#zone-parts-of-a-large-world). Only textures are streamed by size.
- Worlds reach about 4 km from the origin.
- A zone that leaves forgets what happened in it, unless the game asks for more with [`remember`](saving.md) or the script writes it into `store`.
- Characters [walk on fixed colliders](scene-format.md#what-characters-walk-on) and on loose bodies [from 25 kg on](physics.md), but not on each other. Ladders, ledges, ropes and water need the module [`skald/traverse`](traversal.md).
- At most 32,768 instances at once. The farthest ones are left out, `skald perf` warns about it.
- No clear glass and no blending: you cannot look through a surface. A [`pane`](scene-format.md#materials) lets light through, but no picture. Leaves can be cut out of a texture with `cutout`, water is a thing of its own.
- Water with [`sim`](scene-format.md#water-that-rises-and-runs) is one surface per place: a breaking wave gets steep and foams, but does not roll over and enclose air. Loose bodies are carried by it but do not dam it up, fixed colliders do. At most 1024 cells per edge.
- Only the computed water next to the camera gets foam that stays, wet shores and spray, within 48 m.
- The current of rivers with a `path` is computed for rivers within about 20 m of the view, further away it follows the path.
- [Clouds](weather.md) can be flown through, but nothing stirs them: a plane leaves no hole and no trail in them. They do not show up in ray traced reflections one by one: mirrors see them as part of the sky.
- One weather for the whole scene. There is no rain in one valley and sun in the next, apart from the front that passes when the weather changes.
- Lamps reach about 1 km from the camera. Beyond the distance `env.fog_far` they do not light the fog.
- [Projector pictures and profiles](lights.md#pictures-and-profiles) are loaded once at the start.

## Game code

- [Playing together](networking.md) has only been tried on one computer, over simulated bad lines and between programs on it. Nobody has played it over the internet yet.
- A game with a server computes only walking figures ahead. Vehicles, climbing and loose bodies answer after one round trip.
- If the player who hosts leaves, the game ends for the others. Nobody takes over.
- The settings menu speaks English and German. Other languages need [translated words](settings.md#skaldmenu).
- Camera obstruction tests do not include characters.
- The sound engine knows colliders, not models: what has no collider neither reflects nor muffles. Sound goes round one or two corners, not through a whole maze.
- 5.1 and 7.1 mix all sounds in the plane of the loudspeakers. Height is only audible with headphones.

## Tools

- Only one dev mode per project at a time.

## Assets

- `skald import` reads models as glTF 2.0 only, no FBX. Animations come in [separately](motion.md#import), from glTF and BVH. It draws transparent materials opaque and refuses compressed meshes. The [full list](cli.md#skald-import-file) is on the command line page.
- Characters need a human skeleton, or legs that reach the ground for an [animal](beasts.md). Everything else is a rigid model or a bone chain.
- [Animals](beasts.md) walk, but do not climb or swim. Flying creatures are bone chains [moved by a script](scripting.md#skaldcreature) or models that a script moves, there is no ready behaviour for birds that take off and land.
- Rays do not see single hairs: fur casts the shadow of the skin below, and mirrors show the skin.
- The flame of [`[fire]`](scene-format.md#fire) comes from the volume `fire.vol`, which an installed engine does not contain yet. Without it only the light of the fire is there.
