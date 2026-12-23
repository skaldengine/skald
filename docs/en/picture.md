# Exposure, colour, lens

How the finished light becomes a picture: how bright, in which colours, and through which lens. Everything here belongs to `[env]` and `[camera]` of a scene, can be blended by place, script and cutscene, and can be tried live:

```sh
skald set env.regions.shadows 1.6
skald variants env.grade.temperature 5200,6500,8000
skald match reference.jpg --at gate
```

A look costs the same no matter how many of its values you use: all colour steps are calculated once into a table, and only when a value changes.

For a look that none of these values gives, write a [shader over the whole picture](shaders.md#the-whole-picture).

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

## `[env.regions]`: local exposure

Bright and dark regions of one picture get an exposure of their own, as if a photographer had combined several shots. The structure within a region stays.

| Key | Default | Meaning |
|---|---|---|
| `highlights` | 0.6 | How far bright regions may be darkened, in stops |
| `shadows` | 0.6 | How far dark regions may be brightened, in stops |
| `detail` | 1.0 | Fine differences: 1 = as they are, 1.3 = crisp |

0 for both turns it off. Above 2 a picture starts to look artificial.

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

A `.cube` file comes from any grading program. It is applied last, to the finished picture with values from 0 to 1 (sRGB). To make one, take a picture with `skald look`, grade it, and export the table with 17 to 65 steps.

## `[env.glare]`: light in the lens

| Key | Default | Meaning |
|---|---|---|
| `bloom` | 0.075 | Share of all light that spreads around its source. There is no threshold: only what is really bright glows visibly. |
| `spread` | 0.62 | 0 = tight, 1 = wide |
| `dirt` | 0 | Dust and smears on the glass, visible against the light |
| `flares` | 0 | Reflections of bright lights between the lenses |
| `streak`, `streak_color` | 0, `[0.45, 0.65, 1]` | Horizontal streaks of an anamorphic lens |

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

`focus_on = "hero:head"` in `[camera]` keeps a thing or a bone in focus wherever it goes. In a script:

```lua
cam:focus_on("boss", 0.8)          -- pulls the focus in 0.8 seconds
cam:focus_on("hero:head")
cam:focus_on(nil)                  -- back to cam.focus or the target
cam.aperture = 0.8
cam.lens = { blades = 7, squeeze = 1.6 }
```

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

## `skald match`: like this picture

```sh
skald match film_still.jpg --at gate
```

Turns the values a little, measures what happens, and proposes the `[env]` that brings this view closest to the mood of the reference: brightness and contrast, colour cast in shadows, mids and highlights, saturation, haze. It writes one picture with reference, before and after, and prints the values ready to paste. Nothing in the game changes unless you add `--keep true`.

It compares moods, not contents. A reference with a similar share of sky helps. What light and materials cause, no grading can repair: when `distance.after` stays above 1, move the sun first.
