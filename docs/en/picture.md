# Exposure, colour, lens

How the finished light becomes a picture: how bright, in which colours, and through which lens. Everything here belongs to `[env]` and `[camera]` of a scene, can be blended by place, script and cutscene, and can be tried live:

```sh
skald set env.regions.shadows 1.6
skald variants env.grade.temperature 5200,6500,8000
skald match reference.jpg --at gate
```

A look costs the same no matter how many of its values you use: all colour steps are calculated once into a table, and only when a value changes.

For a look that none of these values gives, write a [shader over the whole picture](shaders.md#the-whole-picture). And for a scene that is badly lit, this is the wrong page: set the sun, the sky and the [lamps](lights.md) first. Grading makes a good light better and a flat one only more colourful.

## First steps

A new scene begins as a winter night with northern lights, because that is what the defaults of `[env]` are. This is a complete neutral day to begin with. Everything that is not named keeps its default:

```toml
# scenes/start.toml
[env]
sun_angle = 140
sun_height = 34
sun_color = [1.0, 0.86, 0.70]
sun_strength = 8.0
sun_size = 1.0
moon = false                # these four are the winter night
aurora = 0
snowfall = 0
snow_cover = 0
sky = 1.0
zenith = [0.075, 0.180, 0.420]
horizon = [0.46, 0.54, 0.64]
fog = 0.006
exposure = 1.0
contrast = 1.08
vignette = 0.2
```

Then five steps, always in this order, because each one changes what the next has to do:

1. **`exposure`**. Look at something of middle brightness, a grey wall or the skin of a figure. Doubling the number is one stop, as on a camera. Try four at once: `skald variants env.exposure 0.7,1,1.4,2`.
2. **`contrast`**. 1.05 to 1.2 for most games. Above that the dark parts close up.
3. **Regions**. If the sky is white while the ground is right, raise `env.regions.highlights` to 1. If the shade is black while the sun is right, raise `env.regions.shadows` to 1.
4. **Colour of the shadows.** A cold tone in the shadows against a warm sun is what most film pictures have in common: `[env.grade]` with `shadows = { color = [0.90, 1.0, 1.12] }`.
5. **Glare and vignette** last and little. They are noticed at once and tire quickly.

As a file, the result of steps 3 to 5:

```toml
# scenes/start.toml, below [env]
[env.regions]
highlights = 0.9
shadows = 0.8
[env.grade]
temperature = 6900
shadows = { color = [0.90, 1.0, 1.12], saturation = 0.9 }
highlights = { color = [1.06, 1.0, 0.92] }
vibrance = 0.1
[env.glare]
bloom = 0.09
dirt = 0.2
```

The engine works in this order: lens blur, automatic exposure, local exposure, light in the lens, colours, and the colour table last.

## The values directly in `[env]`

| Key | Default | Meaning |
|---|---|---|
| `exposure` | 1.6 | Brightness of the picture. 2 is one stop brighter than 1 |
| `contrast` | 1.0 | Steepness of the tone curve |
| `saturation` | 1.05 | 0 = black and white, 1 = as the light is |
| `lift` | `[0.004, 0.006, 0.012]` | Colour added to the darkest tones, linear. `[0, 0, 0]` = true black |
| `vignette` | 0.55 | Darkening towards the corners, 0 = none |

## `[env.meter]`: automatic exposure

The camera measures the picture and sets a factor on top of `env.exposure`, like an eye that gets used to the light.

| Key | Default | Meaning |
|---|---|---|
| `strength` | 0.55 | 0 = fixed exposure, 1 = every view becomes equally bright |
| `min`, `max` | 0.72, 1.62 | Limits of the factor |
| `indoor` | 8 | Upper limit while the camera stands inside, that is in an [`[[indoor]]`](scene-format.md#indoor-houses-and-caves) box or with `env.indoor`. A room by day gets a small part of the light outside, and the eye gets used to it. 0 = the same as `max` |
| `to_light` | 3.2 | How fast it follows into the light, per second |
| `to_dark` | 1.3 | How fast it follows into the dark. Eyes take longer for this. |
| `skip` | `[0.05, 0.03]` | Darkest and brightest share of the picture that does not count |
| `zones` | `[0.55, 0.75, 0.55, 0.75, 1, 0.75, 0.55, 0.75, 0.55]` | Weight of nine fields of the picture, row by row from the top left |

After a cut, a jump of the camera or a scene change the factor is right at once.

The meter measures the light of the scene before `exposure`, on a grid of 64 × 36 points. It wants the average of the picture, in stops, to lie at 0.16, and `strength` says how much of the way it goes: `factor = (0.16 / average) ^ strength`, held between `min` and `max`. Two things follow. `exposure` always has its full effect, the meter does not work against it. And a game that should be dark stays dark only if `max` is low, for night scenes 1.2 to 1.4.

| You want | Set |
|---|---|
| Always the same brightness, for a puzzle or a picture comparison | `strength = 0` |
| An eye that is dazzled when it steps out of a cave | `to_light = 1.6`, and `max = 3.4` inside the cave |
| A bright sky that does not make the ground dark | Lower weights in the first row of `zones`: `[0.1, 0.2, 0.1, 0.75, 1, 0.75, 0.55, 0.75, 0.55]` |
| A small lamp that does not count at night | A larger second number in `skip`: `[0.05, 0.10]` |

`zones` of nothing but zeros count as all the same.

## `[env.regions]`: local exposure

Bright and dark regions of one picture get an exposure of their own, as if a photographer had combined several shots. The structure within a region stays.

| Key | Default | Meaning |
|---|---|---|
| `highlights` | 0.6 | How far bright regions may be darkened, in stops |
| `shadows` | 0.6 | How far dark regions may be brightened, in stops |
| `detail` | 1.0 | Fine differences: 1 = as they are, 1.3 = crisp |

0 for both turns it off. Above 2 a picture starts to look artificial. `highlights` and `shadows` go up to 5, `detail` up to 3.

The usual case is a doorway: a figure inside, a bright landscape outside. With both at 0 one of the two is lost. With `highlights = 2.2` and `shadows = 1.4` both can be read, and because each region is moved as a whole, the stones of the wall keep their contrast.

## `[env.grade]`: colours

| Key | Default | Meaning |
|---|---|---|
| `temperature` | 6500 | White balance in Kelvin as on a camera: more = warmer picture |
| `tint` | 0 | −1 = green, 1 = magenta |
| `shadows`, `mids`, `highlights` | | One table each: `{ color = [1, 1, 1], stops = 0, saturation = 1 }` |
| `split` | `[-2.5, 1.5]` | Where shadows end and highlights begin, in stops around middle grey |
| `vibrance` | 0 | Saturation for pale colours only |
| `curve`, `red`, `green`, `blue` | `[]` | Curves through points `[in, out]` from 0 to 1, for example `[[0, 0.02], [0.5, 0.46], [1, 1]]` |
| `lut` | `""` | Colour table `luts/<name>.cube` |
| `lut_strength` | 1 | |

`exposure`, `contrast`, `saturation` and `lift` stay directly in `[env]`.

`split` is what most of the others depend on. Middle grey is 0, one stop up is twice as much light. With the default everything darker than −2.5 stops counts as shadow, everything above 1.5 as highlight, and between them it goes over softly. In a night scene nearly all of the picture is shadow then. `split = [-4, 0]` moves both down.

A `color` of a range multiplies: `[1.1, 1, 0.9]` is a little warmer and about as bright. Stay between 0.8 and 1.2, more looks like a filter. `stops = 0.3` in the shadows lifts them without touching the rest.

A curve goes softly through its points. The first and the last value say what becomes of black and white. Three that are often needed:

```toml
[env.grade]
curve = [[0, 0], [0.22, 0.19], [0.75, 0.79], [1, 1]]   # a gentle S: more bite in the middle
# curve = [[0, 0.04], [0.5, 0.5], [1, 0.96]]           # faded, like old film
# blue  = [[0, 0.06], [0.5, 0.5], [1, 0.92]]           # blue shadows, yellow lights
```

A `.cube` file comes from any grading program. It is applied last, to the finished picture with values from 0 to 1 (sRGB). To make one, take a picture with `skald look`, grade it, and export the table with 17 to 65 steps.

Only three-dimensional tables with 2 to 65 steps and a range from 0 to 1 can be read. While one mood blends into another, both of their tables run at the same time, so the change is smooth even between two very different ones. The messages, if a file does not fit:

| Message | What to do |
|---|---|
| `grade.lut: there is no file luts/film.cube. Available: …` | The name without the ending, the file in `luts/` of the game |
| `this is a 1D table; export a 3D one` | The program exported curves only. Choose 3D LUT |
| `LUT_3D_SIZE has to be between 2 and 65, not 129` | Export with 33 steps |
| `35000 rows are missing or too many, 33³ = 35937 are needed` | The file was cut off or edited. The first number is how many rows were found |
| `only tables for finished colours from 0 to 1 are supported, this one is for … to …` | It was made for camera material (log). Export one for Rec. 709 or sRGB |

## `[env.glare]`: light in the lens

| Key | Default | Meaning |
|---|---|---|
| `bloom` | 0.075 | Share of all light that spreads around its source. There is no threshold: only what is really bright glows visibly. |
| `spread` | 0.62 | 0 = tight, 1 = wide |
| `dirt` | 0 | Dust and smears on the glass, visible against the light |
| `flares` | 0 | Reflections of bright lights between the lenses |
| `streak`, `streak_color` | 0, `[0.45, 0.65, 1]` | Horizontal streaks of an anamorphic lens |

If something should glow, do not raise `bloom`, raise the light that comes from it: `emissive` of the material, `glow` of the thing. `bloom` spreads a fixed share of everything, so with 0.3 the whole picture becomes milky and the lamp still does not stand out. 0.05 to 0.14 is the useful range. `dirt` and `flares` show only when a strong light looks into the camera, 0.2 to 0.5 is enough for both.

## `[camera.lens]`: blur

`camera.aperture` turns the blur on. Without it, the lens costs nothing.

| Key | Default | Meaning |
|---|---|---|
| `blades` | 0 | Shape of the discs: 0 = round, 5 to 9 = polygon |
| `turn` | 0 | Turns the polygon, in degrees |
| `cats_eye` | 0.35 | Discs become narrow towards the edge of the picture |
| `squeeze` | 1 | Anamorphic lens: 1.8 = tall, narrow discs |
| `blur` | 0.018 | Largest disc at `aperture = 1`, as a share of the picture height |
| `fstop` | 0 | f-number of a full-frame lens. Above 0 it replaces `aperture`, and distance and `fov` behave as on a real camera. |

`blur` is at most 0.05, `squeeze` lies between 0.5 and 3. Things very close to the camera may become twice as blurred as the distance.

In a scene the lens stands below the camera. This is a portrait: a long lens, wide open, the figure in focus and lights behind it as six-sided discs:

```toml
[camera]
pos = [0, 1.6, 2.0]
target = [0, 1.6, 0]
fov = 16                      # 85 mm on full frame
focus_on = "hero:head"
[camera.lens]
fstop = 1.8
blades = 6
```

`fov` is the vertical angle, so 50 mm is 27 degrees, 35 mm is 38 and 24 mm is 53. With `fstop` a wide lens has hardly any blur, as in reality. For a blur that does not care about the lens, use `aperture` between 0.2 and 1.

While somebody plays, use very little of it or none. Players look where they want, and a camera that decides for them what is sharp gets in the way. In a conversation, a menu or a cutscene it belongs.

`focus_on = "hero:head"` in `[camera]` keeps a thing or a bone in focus wherever it goes. In a script:

```lua
cam:focus_on("boss", 0.8)          -- pulls the focus in 0.8 seconds
cam:focus_on("hero:head")
cam:focus_on(nil)                  -- back to cam.focus or the target
cam.aperture = 0.8
cam.lens = { blades = 7, squeeze = 1.6 }
```

A table given to `cam.lens` changes only the keys that are in it. On a [split screen](building-blocks.md#skaldplayers) `focus_on` belongs to the first picture; for the others set `focus` in metres.

## `[key_light]`: light that follows a figure

On a film set every shot is lit for the actor. A character with this table gets three lamps that light nothing but the figure and what it carries: a key light from the side of the strongest real light, a rim light on its edge, and a fill light that opens the shadows. Direction, strength and colour come from the light that reaches the figure: sun, sky, fires and lamps. The engine also measures how far the figure stands out from what is behind it, and turns the rim or the fill up or down until it does.

```toml
# characters/hero.toml
[key_light]
rim = 1.2
```

| Key | Default | Meaning |
|---|---|---|
| `key` | 0.35 | Light from the side, as a share of the light that is already there |
| `rim` | 0.9 | Light from behind on the edge, as a share too |
| `fill` | 0.12 | Light from the camera into the shadows, as a share too |
| `key_color`, `rim_color`, `fill_color` | from the surroundings | For example `[0.5, 0.8, 1.0]` for a cold edge |
| `contrast` | 0.9 | By how many stops the figure should differ from its background |
| `adapt` | 1.5 | How many stops are added or taken away for that at most |
| `floor` | 0.02 | At least so much light is assumed in the dark |
| `far` | 22 | Metres from the camera at which it has faded out |

The same table in a scene changes single values for every character that has one, and gives none to the others. In a script `hero.key_light = 0` turns it off, and values in between dim it. The four figures nearest to the camera get it. Reflections, bounced light, fog, smoke and rain do not see these lamps, and they need none of the [light channels](lights.md#channels).

The light is a help and no replacement: a figure that nobody can see needs a lamp in the scene first.

## Moods

A mood is a file `moods/<name>.toml` that names only the `[env]` values it changes:

```toml
# moods/cave.toml
fog = 0.02
[meter]
max = 3
[grade]
temperature = 6000
shadows = { color = [0.9, 1.0, 1.15] }
```

Every key of `[env]` may stand in it, `sun_height` and `fog` as well as the tables of this page, which lose their `env.` here: `[meter]`, not `[env.meter]`. Files are read again as soon as they are saved.

Three things can bring a mood in. They blend every value, curves and colour tables included.

| By | How |
|---|---|
| place | `[[mood]]` in the scene. It follows the camera. |
| script | `world:mood("cave", 2)` in two seconds, `world:mood(nil, 2)` back. `world.mood_name` is the current one, `""` if none. |
| cutscene | `mood = "cave"` and `mood_time = 1` in a `[[shot]]` or a `key`. A shot gives back what it changed when the cutscene ends. |

```toml
[[mood]]
mood = "cave"
pos = [0, 2, 48]      # middle of a box
size = [18, 12, 26]   # inside, the mood holds completely
soft = 5              # metres until it has faded out, default 4
```

Several boxes may overlap; later ones lie on top. A script's mood lies above all of them. `world.env` reads and writes the values of the scene below the moods, `world:env_here("grade")` reads what the camera sees.

What happens in the details:

- Numbers, colours, curves and tables blend. What cannot be blended, like `moon = true` or `sky_image`, changes half way.
- `world:mood("night", 0)` is there at once. Calling it again with the same name does nothing, so it may stand in `tick`.
- A mood that a script has set stays when the scene changes. End it with `world:mood(nil, 0)` if the next place should not have it. It is also part of a [saved game](saving.md).
- `skald set env.fog 0.02` holds the value above all moods until you set it back to what it was or the file is loaded again. So you always see what you set. `world.env.fog = 0.02` in a script lies below them: if the present mood names `fog`, nothing seems to happen.
- [Landscapes](land.md) can bring moods of their own with their biomes.

### Day and night on a key

A complete example: a scene by day, a file for the night, and a key that changes between them in four seconds.

```toml
# moods/night.toml
sun_angle = 32
sun_height = 34
sun_color = [0.56, 0.70, 1.0]
sun_strength = 0.9
moon = true
sky = 0.32
zenith = [0.010, 0.018, 0.046]
horizon = [0.030, 0.046, 0.085]
exposure = 2.0
vignette = 0.42
[meter]
strength = 0.3              # night stays night
max = 1.3
[grade]
temperature = 5900
shadows = { color = [0.86, 0.98, 1.16], saturation = 0.8 }
highlights = { color = [1.06, 1.0, 0.90] }
```

```toml
# input.toml, at the end
[[action]]
name = "night"
keys = ["KeyN"]
```

```lua
-- scripts/start.luau, in tick(dt)
if input:pressed("night") then
    world:mood(if world.mood_name == "night" then nil else "night", 4)
end
```

The sun wanders during the blend, because `sun_angle` and `sun_height` are numbers like all others. If that looks wrong, leave both out of the mood, or change it in the dark of `fade_to(0, 0.5)`. For a sun that runs through a whole day use [`[sky]`](weather.md#sky) instead.

## `skald match`: like this picture

```sh
skald match film_still.jpg --at gate
```

Turns the values a little, measures what happens, and proposes the `[env]` that brings this view closest to the mood of the reference: brightness and contrast, colour cast in shadows, mids and highlights, saturation, haze. It writes one picture with reference, before and after, and prints the values ready to paste. Nothing in the game changes unless you add `--keep true`.

It compares moods, not contents. A reference with a similar share of sky helps. What light and materials cause, no grading can repair: when `distance.after` stays above 1, move the sun first.

What it may turn, and how far:

| Value | Limits |
|---|---|
| `exposure` | 0.05 to 30 |
| `contrast` | 0.85 to 1.4 |
| `saturation` | 0.3 to 1.4 |
| `grade.temperature`, `grade.tint` | 3500 to 11000, −0.4 to 0.4 |
| `grade.shadows.stops`, `grade.highlights.stops` | −1.5 to 1.5 |
| `vignette` | 0 to 0.6 |
| `fog` | 0.0001 to 0.2, left alone with `--fog false` |

| Option | Default | |
|---|---|---|
| `--rounds` | 3 | 1 to 8 rounds of measuring and correcting |
| `--fog` | true | May the fog change |
| `--keep` | false | Leave the values active until the file is loaded again |
| `--out` | `cache/dev/match.png` | Reference, before, after |
| `--at`, `--side`, `--dist`, `--cam`, `--target`, `--fov` | the present view | As for `skald look` |

The reference is a PNG or JPEG with at least 32 pixels on each side. The answer has this shape, with your own numbers:

```json
{
  "images": ["cache/dev/match.png"],
  "values": [{ "key": "env.exposure", "old": 1.0, "new": 1.38 }],
  "toml": "[env]\nexposure = 1.38\n…",
  "distance": { "before": 1.9, "after": 0.42 },
  "kept": false,
  "note": "distance: 0 = same mood, 1 = clearly different. What light and materials cause, these values cannot."
}
```

`reference` and `after` list what was measured in both pictures.

## See what you are doing

```sh
skald look --at hero                                  # the picture, in cache/dev/look.png
skald variants env.grade.temperature 5200,6500,8000   # several values side by side
skald set env.regions.shadows 1.6                     # one value, until the file is loaded again
skald set env.grade.shadows.color "0.9;1;1.12"        # a colour: with semicolons
skald inspect                                         # finds places that are black or burnt out
skald eval "return world:env_here('exposure')"        # what holds at the camera, with all moods
```

`skald inspect` reports `too_dark` when more than a quarter of the picture is black in one piece, or when a figure or a named thing is hardly brighter than black, `too_bright` when more than 3 % is burnt out in one piece, and `no_contrast` when the hero hardly differs from what is behind.

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| A dark, blue scene with green lights in the sky and snow, although nobody asked for it | The defaults of `[env]` | `moon = false`, `aurora = 0`, `snowfall = 0`, `snow_cover = 0`, and a sun |
| The picture breathes: brighter and darker while the camera turns | The meter follows the sky that comes and goes | Lower `strength`, a narrower `min` and `max`, less weight for the upper row of `zones` |
| Night is as bright as day | The same | `[env.meter]` with `strength = 0.3` and `max = 1.3` |
| A value in `[env]` seems to do nothing | A mood lies above it, or `skald set` holds it | `skald eval "return world.mood_name"`, `world:env_here(key)`; save the file once |
| Everything looks milky | Fog, a high `lift`, or much `bloom` | Try each at 0 with `skald set` |
| Colour noise in dark places | `exposure` or `shadows` lift what has hardly any light | Add light, see [Lights](lights.md) |
| Everything is blurred | `aperture` is on and the focus lies on the ground in front | `focus_on`, or `focus = 0` for the distance to `target` |
| `env.exposur: 'exposur' does not exist. Available: …` | A typing mistake in `skald set` | The list has the right one. In a file the message names the line |
| `there is no mood 'cavern'. Available in moods/: …` | The file is missing or has another name | |

Next: [Lights](lights.md), [Sky and weather](weather.md), [Cutscenes](cutscenes.md), [Comparing pictures as the eye does](seeing.md).
