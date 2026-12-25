# Faces

A character whose model has morph targets gets a face: it blinks, looks at things, breathes, shows expressions and speaks. Nothing has to be set up for that. Models without morph targets cost nothing.

```lua
monk:express("sad", 0.7, 0.8)                -- expression, strength, seconds to get there
monk:look(hero)                              -- the eyes go first, the head follows
local secs = monk:say("intro_1", { text = "They say the mountain sleeps." })
```

## The model

`skald import` keeps the morph targets of a file. A thing without a skeleton gets one with two bones and a character file, so that its shapes can move as well. The engine controls them by name:

- **ARKit names**, the 52 of Apple's face tracking: `jawOpen`, `mouthSmileLeft`, `browInnerUp` … `mouthSmile_L` is understood as well. Most character tools can export them.
- **Everything else in the model** keeps its own name and can be used like any other shape. `tongueUp` and `tongueOut` are used for speech if they exist. If a model calls its closed eyes `Shut`, tell the engine with [`[shapes]`](#shapes-with-other-names), so that it blinks.

Not every shape has to exist. What the model lacks is left out. A model can have several hundred targets: only those that move cost time.

The eyes are bones, `eye_l` and `eye_r`, below `head`. Without them, the shapes `eyeLook…` move the eyes.

## Expressions

| Method | Effect |
|---|---|
| `e:express(name, strength, fade)` | Blend to an expression. Defaults 1 and 0.4 s. Several mix: each keeps its strength until it is changed. |
| `e:express(nil, 0, fade)` | Let go of all expressions |
| `e:face{ jawOpen = 0.3, tears = 1 }` | Set single shapes, FACS units or skin values. They are added to everything else until they are set to 0. |
| `e:shape(name)` | Current value of a shape, with everything mixed |

Built in are `calm`, `happy`, `warm`, `angry`, `afraid`, `sad`, `surprised`, `disgusted`, `contempt`, `pain`, `thinking`, `tired`, `stern` and `mournful`.

Skin values for `e:face`:

| Name | Range | |
|---|---|---|
| `wet` | 0–1 | Sweat or rain on the skin |
| `tears` | 0–1 | How far tears have run down the cheeks |
| `flush` | −1–1 | Blushing, below 0 pale |
| `pupil` | 0.4–1.8 | Size of the pupils, 1 = normal. They also react by themselves to expressions. |

An expression is more than its shapes. It tilts the head, moves the gaze, changes how often the eyes blink, how restless they are, and the colour of the skin.

### A face of its own

`face = "monk"` in the character file reads `faces/monk.toml`. The file starts from the built-in face and names only what differs. An expression that it names is replaced as a whole.

```toml
[life]
blink = 3.6                     # seconds between two blinks on average

[expressions.memory]
shape = { AU1 = 0.55, AU4 = 0.28, mouthFrownLeft = 0.2 }
head = [9, 2, 3]
gaze = [14, 5]
```

`[expressions.<name>]`

| Key | Default | Meaning |
|---|---|---|
| `shape` | `{}` | Shapes and how strong. A name without a side, `mouthSmile`, means both. FACS units work too: `AU12`, or `AU12L` for one side. |
| `head` | `[0, 0, 0]` | Turn, raise and tilt the head, in degrees |
| `gaze` | `[0, 0]` | Look past the target: right, up, in degrees |
| `flush` | 0 | Redder up to 1, paler down to −1 |
| `pupil`, `blink`, `restless` | – | Factors: 1.5 = one and a half times as wide, as rarely, as restless |
| `talk` | 1 | How much of the shapes stays while the character speaks. Lower it if a grin and the lips together tear the mouth open. |

`[life]`

| Key | Default | Meaning |
|---|---|---|
| `blink` | 4.2 | Seconds between two blinks on average, 0 = never |
| `saccades` | 1 | How much the eyes jump about while they rest on something |
| `micro` | 1 | Small movements that never stop |
| `breath` | 1 | |

`[eyes]`

| Key | Default | Meaning |
|---|---|---|
| `bones` | `["eye_l", "eye_r"]` | |
| `yaw`, `up`, `down` | 38, 24, 30 | How far the eyes turn, in degrees |
| `head` | 0.7 | Share of a gaze that the head takes over |
| `lids` | 1 | How far the lids follow the eyes |

`[speech]` has `strength`, `stress` (brows and head on stressed syllables) and one table of shapes for each movement of the mouth: `jaw`, `wide`, `round`, `press` (m, b, p), `bite` (f, v), `show`, `tip` and `out` (tongue). `[folds]` says which shapes fold the skin, see [below](#skin).

### Shapes with other names

The built-in expressions, the blinking and the lips use ARKit names. `[shapes]` says what they move in a model that has its own:

```toml
[shapes]
eyeBlink = { Shut = 1 }                   # one shape for both eyes
jawOpen = { Mouth_A = 0.9, Teeth_A = 0.9 }
mouthPucker = { Mouth_U = 1 }
```

On the left is the ARKit name, on the right are morph targets of the model and how far they go. A name without a side moves its shape by one half for each side. For a VRM figure [the import writes all this](own-characters.md#vrm-figures).

## Speech

Put a recording into `speech/<name>.wav` or `.ogg`, and what is said into `speech/<name>.txt`. The engine finds out offline which sound is heard when, and moves jaw, lips and tongue. No service on the internet is involved.

- German and English. The language is recognised. `[de]` or `[en]` at the beginning of the text file settles it.
- Without a text file the engine listens only to the sound. That is enough for the distance. With the text it is much more accurate.
- One speaker, no music in the recording. Mix that separately.
- Results are kept in `cache/cooked/` and are part of the finished game.

| | |
|---|---|
| `e:say(name, { text, vol, pitch, range, time, sound })` | Speak. Returns the duration in seconds. Defaults of `vol`, `pitch` and `range`: 1, 1 and 30 m. |
| `e:hush()` | Stop moving the lips |
| `e.speaking` | Name of the running recording, or nil |
| `on("say", function(e) … end)` | Someone begins: `e.who`, `e.sound`, `e.text`, `e.secs`. For subtitles. |

`name` is a recording from `speech/`, or the key of a line, `camp/ketil_1a2b3c4`, for a [recording of a conversation](dialogue.md#voices). If there is no recording but a `text`, the lips move to the text alone, so a conversation looks right before anybody has been in the studio. `time` says how many seconds the line stands; the lips fit into it. `sound = false` moves only the lips. A character without a face is only heard.

[Conversations](dialogue.md) and the lines of [cutscenes](cutscenes.md) do all this by themselves.

`skald lips NAME` prints what was recognised. If words come too early or too late, compare the text file with what is really said.

`skald voice "Text" --name NAME` writes a placeholder until there is a recording: a synthetic voice that sounds like a machine, with its text file. It never writes over a recording unless you add `--replace`. German and English.

## In cutscenes

```toml
[[shot]]
time = 6
from = [0.4, 1.7, -1.1]
look = "monk:head"
face = [
  { who = "monk", express = "stern", strength = 0.6 },
  { who = "monk", t = 0.5, say = "intro_1", text = "They say the mountain sleeps." },
  { who = "monk", t = 3.4, set = { tears = 1 } },
]
```

All keys are in [Cutscenes](cutscenes.md#what-happens-during-a-shot).

## Materials

`special` in `materials.toml` makes a surface part of a living being. It works for any model, with or without a face.

### Skin

```toml
[monk_skin]
special = "skin"
a = { set = "monk_face", uv = true }
b = { set = "monk_folds_a", uv = true }    # optional, together with c
c = { set = "monk_folds_b", uv = true }
sss = 1.0
```

Light enters the skin, spreads and comes out again next to where it went in, red farthest. Thin places such as ears let light through from behind. `sss` scales how far: 1 is human. The colour picture should contain no light and no shine.

`<set>_mask.png` says how thin the skin is: white = ear, black = thick. Without it the engine measures the thickness with rays only.

The layers `b` and `c` contain the face with all folds pressed in as relief, `_norm` and the occlusion in `_orm`. Where and when a fold shows is decided by four masks per layer, stored in the colour picture (red, green, blue) and in `_height`:

| Layer | Red | Green | Blue | `_height` | `_mask` |
|---|---|---|---|---|---|
| `b` | Forehead | Crow's feet | Cheeks | Chin | Path of a tear, 1 at the eye to 0 at the jaw |
| `c` | Between the brows | Nose | Mouth | Neck | Where the skin blushes |

A table `skin` adds what a texture seldom has the detail for. It is computed from the place on the model, so it has no seams, and works on hands, a chest or an animal's nose as well as on a face:

```toml
[monk_skin.skin]
pores = 0.6
sweat = 0.12
```

| Key of `skin` | Default | Meaning |
|---|---|---|
| `pores` | 0.5 | 0–1: depth of the pores. They are wider on some parts than on others |
| `pore_size` | 0.0009 | Distance from one pore to the next in metres. An orc or a giant wants more |
| `lines` | 0.35 | 0–1: fine lines that cross between the pores, strong on hands and lips |
| `mottle` | 0.35 | 0–1: blood shines through unevenly, some places are redder, some paler |
| `oil` | 0.25 | 0–1: patches that shine more than others |
| `sweat` | 0 | 0–1: a film with beads that is always there. With a face, `e:face{ wet = … }` can ask for more |

Close up all this is relief. Where a pore gets smaller than about a pixel, it turns into roughness, so skin neither flickers nor becomes plastic from afar. A texture that has pores already needs only `skin = { pores = 0, lines = 0 }` or no table at all. Without the table nothing changes and nothing is computed.

Rain and water make every skin wet, whether it belongs to a face or not, see [Weather](weather.md).

The left half of a face has to lie at u > 0.5, so that both halves fold separately.

### Eyes

`special = "eye"`: a clear cornea, under it the iris as a hollow bowl with its own light, a pupil that changes its size, a dark rim and a wet edge. The mesh is one ball with the bulge of the cornea. Its UVs look at the eye from the front, 36 mm to the edge of the picture. Iris 5.9 mm in radius, pupil 1.9 mm. The picture shows the eye without reflections.

The same `special` with an evenly grey picture serves as the line of moisture on the lower lid.

### Hair

A scalp, a beard or stubble can also [grow from the material](hair.md), without anything in the model. For cards and strands that belong to it:

`special = "hair"` for cards and strands: light runs along the hair in two shifted bands, one of them coloured, and shines through from behind. `v` has to run along the hair. The shape comes from `<set>_alpha.png` with `cutout = true`. Colour comes from the picture and `tint`. The blue vertex colour varies strands.

### Teeth

`special = "teeth"`: enamel over a body in which light spreads.

## Cost

Measured on an Intel Arc A750 at 1920 × 1080: see [Performance](performance.md). The passes for skin run only while something with skin is in the scene.
