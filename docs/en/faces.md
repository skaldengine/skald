# Faces

A character whose model has morph targets gets a face: it blinks, looks at things, breathes, shows expressions and speaks. Nothing has to be set up for that. Models without morph targets cost nothing.

```lua
monk:express("sad", 0.7, 0.8)                -- expression, strength, seconds to get there
monk:look(hero)                              -- the eyes go first, the head follows
local secs = monk:say("intro_1", { text = "They say the mountain sleeps." })
```

What you need is a model with morph targets, also called blend shapes or shape keys. A figure of `skald new` has none, so it has no face. For animals, monsters and people far away a turn of the head with `e:look` is often enough, and that works without a face.

## Step by step

A model `monk.glb` from Blender, Character Creator or a VRM program, with a head whose shapes have ARKit names.

**1. Bring it in.** `skald import monk.glb` writes the model, the textures and `characters/monk.toml`.

**2. Put it into a scene, with the camera close to it.**

```toml
# scenes/start.toml
[camera]
pos = [0.25, 1.68, -0.8]
target = [0, 1.62, 0]
fov = 35

[[object]]
name = "monk"
character = "monk"

[[object]]
pos = [0.8, 2.2, -1.2]
light = { color = [1.0, 0.9, 0.75], power = 12, range = 6 }
```

Start it. The monk blinks, the eyes make small jumps, brows and corners of the mouth are never completely still. Nobody has written a line for that.

**3. An expression.** Try it without a file:

```sh
skald eval "world:find('monk'):express('happy')"
skald look --at monk --side front
```

The corners of the mouth and the cheeks go up, the lids narrow a little.

**4. Somebody to look at.** In the script, the eyes follow the camera, and the head comes after them:

```lua
-- scripts/start.luau
local monk = world:find("monk")
function tick(dt)
    monk:look(cam.pos)
end
```

**5. A voice.** Write a placeholder and let it speak:

```sh
skald voice "They say the mountain sleeps." --name intro_1 --pitch 100
skald lips intro_1
```

```lua
-- scripts/start.luau
function start()
    go(function()
        wait(1)
        local secs = monk:say("intro_1", { text = "They say the mountain sleeps." })
        wait(secs + 0.3)
        monk:express("thinking", 0.6, 0.8)
    end)
end
```

You hear a machine speak, and the lips close at the m of "mountain". Later a recording with the same name takes the place of the file, and nothing else changes.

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

#### Names of shapes

`e:face`, `e:shape` and `shape = { … }` in a face file take these names. A name without a side sets both.

| Part | ARKit names |
|---|---|
| Brows | `browInnerUp`, `browDown*`, `browOuterUp*` |
| Eyes | `eyeBlink*`, `eyeSquint*`, `eyeWide*`, `eyeLookUp*`, `eyeLookDown*`, `eyeLookIn*`, `eyeLookOut*` |
| Cheeks, nose | `cheekPuff`, `cheekSquint*`, `noseSneer*` |
| Jaw | `jawOpen`, `jawForward`, `jawLeft`, `jawRight` |
| Mouth | `mouthClose`, `mouthFunnel`, `mouthPucker`, `mouthLeft`, `mouthRight`, `mouthRollLower`, `mouthRollUpper`, `mouthShrugLower`, `mouthShrugUpper`, `mouthSmile*`, `mouthFrown*`, `mouthDimple*`, `mouthStretch*`, `mouthPress*`, `mouthLowerDown*`, `mouthUpperUp*` |
| Tongue | `tongueOut`, in addition `tongueUp` |

`*` stands for `Left` or `Right`.

FACS units are what books about faces and anatomy use. The engine turns them into ARKit shapes:

| Unit | Moves | Unit | Moves |
|---|---|---|---|
| `AU1` | `browInnerUp` | `AU18` | `mouthPucker` |
| `AU2` | `browOuterUp` | `AU20` | `mouthStretch` |
| `AU4` | `browDown` | `AU22` | `mouthFunnel` |
| `AU5` | `eyeWide` | `AU23` | `mouthPress` 0.7, `mouthRollLower` 0.3, `mouthRollUpper` 0.3 |
| `AU6` | `cheekSquint` | `AU24` | `mouthPress` |
| `AU7` | `eyeSquint` | `AU25` | `mouthLowerDown` 0.4, `mouthUpperUp` 0.25, `jawOpen` 0.05 |
| `AU9` | `noseSneer` | `AU26` | `jawOpen` 0.4 |
| `AU10` | `mouthUpperUp` | `AU27` | `jawOpen` |
| `AU12` | `mouthSmile` | `AU28` | `mouthRollLower`, `mouthRollUpper` |
| `AU14` | `mouthDimple` | `AU29` | `jawForward` |
| `AU15` | `mouthFrown` | `AU34` | `cheekPuff` |
| `AU16` | `mouthLowerDown` | `AU43`, `AU45` | `eyeBlink` |
| `AU17` | `mouthShrugLower` 1, `mouthShrugUpper` 0.35 | | |

#### What the built-in expressions do besides

| Expression | Head: turn, raise, tilt | Else |
|---|---|---|
| `happy` | 0, 3, 2 | `flush` 0.15 |
| `warm` | 0, −1, 4 | |
| `angry` | 0, −5, 0 | `flush` 0.45, `blink` 0.5 |
| `afraid` | 0, 5, 0 | `flush` −0.5, `pupil` 1.35, `restless` 2.2 |
| `sad` | 0, −8, 3 | `gaze` 0, −10; `flush` 0.1, `blink` 1.4 |
| `surprised` | 0, 4, 0 | `pupil` 1.2, `blink` 0.4 |
| `disgusted` | 8, 4, −3 | |
| `contempt` | −6, 5, −3 | Only the right brow and corner of the mouth |
| `pain` | 0, 7, 5 | `flush` 0.3, `restless` 1.6 |
| `thinking` | 10, 3, 4 | `gaze` 16, 12 |
| `tired` | 0, −5, 2 | `blink` 1.9, `restless` 0.5 |
| `stern` | 0, −3, 0 | `blink` 0.6 |
| `mournful` | 0, −6, 5 | `gaze` 0, −8; `flush` 0.35, `blink` 1.8 |

`calm` closes the lids by 6 % and does nothing else. `blink` is the time between two blinks: 0.5 means twice as often.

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

The defaults of `[speech]`. Name one of the tables to replace it. Less is often better: lower `strength` for a mumbler, raise it for somebody who has to be understood from afar.

| Key | Default | Moves with |
|---|---|---|
| `strength` | 1 | Everything together |
| `stress` | 1 | Brows and head on stressed syllables |
| `jaw` | `jawOpen` 0.62 | Open vowels |
| `wide` | `mouthStretch` 0.32, `mouthSmile` 0.16 | ee, i |
| `round` | `mouthPucker` 0.72, `mouthFunnel` 0.34 | oo, o, w |
| `press` | `mouthClose` 0.5, `mouthPress` 0.45, `mouthRollLower` 0.32, `mouthRollUpper` 0.26 | m, b, p |
| `bite` | `mouthRollLower` 0.6, `mouthUpperUp` 0.26, `mouthShrugLower` 0.25 | f, v |
| `show` | `mouthUpperUp` 0.24, `mouthLowerDown` 0.42 | The teeth |
| `tip` | `tongueUp` 1 | The tip of the tongue behind the teeth |
| `out` | `tongueOut` 0.55 | The tongue between the teeth |

The defaults of `[folds]`. Each key is one of the eight masks of the [skin material](#skin), and its table says which shapes press this fold:

| Key | Mask | Default |
|---|---|---|
| `forehead` | `b` red | `browInnerUp` 0.75, `browOuterUp` 0.7 |
| `crow` | `b` green | `cheekSquint` 0.65, `eyeSquint` 0.4, `mouthSmile` 0.35, `eyeBlink` 0.14 |
| `cheek` | `b` blue | `mouthSmile` 0.85, `mouthUpperUp` 0.5, `noseSneer` 0.45, `cheekSquint` 0.3 |
| `chin` | `b` `_height` | `mouthShrugLower` 0.9, `mouthFrown` 0.45, `mouthPress` 0.3 |
| `brow` | `c` red | `browDown` 1, `noseSneer` 0.3 |
| `nose` | `c` green | `noseSneer` 1, `browDown` 0.2 |
| `mouth` | `c` blue | `mouthPucker` 0.8, `mouthFunnel` 0.4, `mouthRollLower` 0.35, `mouthPress` 0.3 |
| `neck` | `c` `_height` | `mouthStretch` 0.7, `mouthFrown` 0.5, `jawForward` 0.4 |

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

The output of `skald lips` begins with the name and the length. Then there is one line for each sound: from, to, both in seconds, and the sound.

```console
intro_1: 2.12 s
  0.000   0.080  _
  0.080   0.140  D
  0.140   0.260  e:
  0.260   0.330  I
```

(Shortened. The times are an example.) The signs are X-SAMPA, a way to write sounds with ordinary letters: `D` is the th of "they", `@` the e of "the", `_` a pause. `skald voice` prints the path of the file and its length. Besides `--name` it takes the pitch of the voice in Hz with `--pitch` (105), `--speed`, `--size` (below 1 a large person), `--breath`, `--rough`, `--tune` and `--lang de` or `en`, see [Commands](cli.md#skald-voice-text). Give each character a pitch and a size of its own, then a conversation can be followed long before it is recorded.

## Worked example: somebody who remembers

A monk tells of the mountain. When the hero comes near, the monk looks up, speaks, and the memory comes over the face in the middle of the sentence.

```toml
# characters/monk.toml, one more line at the top
face = "monk"
```

```toml
# faces/monk.toml
[life]
blink = 3.6
saccades = 0.85
micro = 1.25

[expressions.memory]
shape = { AU1 = 0.55, AU4 = 0.28, mouthFrownLeft = 0.2 }
head = [9, 2, 3]
gaze = [14, 5]
talk = 0.6
```

```lua
-- scripts/start.luau
local monk, hero = world:find("monk"), world:find("hero")
local told = false

local function tell()
    monk:express("stern", 0.4, 0.6)
    local secs = monk:say("intro_1", { text = "They say the mountain sleeps." })
    wait(secs * 0.5)
    monk:express("stern", 0, 1.2)
    monk:express("memory", 1, 1.2)               -- the two mix while one goes and the other comes
    wait(secs * 0.5 + 0.6)
    tween(4, function(k) monk:face({ tears = k }) end)
    monk:express(nil, 0, 2)
end

function tick(dt)
    local near = dist(hero.pos, monk.pos) < 3
    monk:look(if near then hero else nil)
    if near and not told then
        told = true
        go(tell)
    end
end
on("say", function(ev) print(`{ev.who.name}: {ev.text}`) end)
```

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

## Check it

```sh
skald eval "return world:find('monk'):shape('jawOpen')"     # what a shape is right now
skald eval "return world:find('monk').speaking"             # name of the recording, or nil
skald look --at monk --side front
skald strip 0.1,0.3,0.5,0.7 --code "world:find('monk'):say('intro_1')" --at monk
```

The strip shows the mouth at four moments of the sentence. `skald check` lets every scene run for 3 seconds and with that reports the wrong names in the face files of all characters who stand in one. When you save a file in `faces/`, the running game takes it over, and the expressions of the moment go on.

The blinking is random but always the same for the same scene and figure, so that recordings and [reference pictures](testing.md) stay valid.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| The face does not move at all | The model came in without morph targets. Many exporters have to be told to write them, in Blender `Shape Keys` in the export of glTF |
| It blinks, but does not smile | The model has other names for the mouth. Write them under [`[shapes]`](#shapes-with-other-names) |
| It does not blink | `eyeBlinkLeft` and `eyeBlinkRight` are missing, or `[life]` has `blink = 0` |
| The eyes stare ahead | The bones are not called `eye_l` and `eye_r`: name them in `[eyes] bones` |
| The mouth tears open when it speaks with a grin | Lower `talk` of the expression to about 0.5 |
| An expression stays forever | Each keeps its strength until it changes: `e:express("angry", 0)` or `e:express(nil, 0)` |
| The mouth moves too little | `strength` in `[speech]`, for one line a clearer recording |
| The lips run ahead or behind | The text file says something else than the recording. Compare with `skald lips` |
| The voice is heard and the lips stand still | The character has no face, or `[speech] strength = 0` |

| Message | What to do |
|---|---|
| `'monk' has no face. Its model needs morph targets, or characters/<name>.toml needs face = "…"` | `express` and `face` need one. `say` works without |
| `'rock' is not a character` | The entity has `model` instead of `character` |
| `the face has no expression 'joy'. Available: […]` | Take one of the list or write `[expressions.joy]` |
| `the face has no shape 'smile'. Known are ARKit names such as jawOpen or mouthSmileLeft, FACS units such as AU12 or AU12L, and the morph targets of the model` | See [the names](#names-of-shapes) |
| `the face has no shape 'Blink' that could move others. Use an ARKit name such as eyeBlink or jawOpen` | In `[shapes]` the ARKit name stands on the left |
| `monk: the model has no morph target 'Shut'` | A name on the right side of `[shapes]` is not in the model |
| `there is no speech 'intro_1'. Put intro_1.wav or intro_1.ogg into the folder speech/ of the game, or pass a text` | |
| `There is no recording speech/x.wav or .ogg. Known: …` | From `skald lips`. It lists the recordings there are |
| `speed, size and pitch must be larger` | From `skald voice`: `--speed` above 0.2, `--size` above 0.4, `--pitch` above 30 |
| `Material 'monk_skin': the table skin describes pores and sweat and needs special = "skin"` | |

## Cost

Measured on an Intel Arc A750 at 1920 × 1080: see [Performance](performance.md). The passes for skin run only while something with skin is in the scene.

## Limits

- The engine moves the shapes a model has, it does not make any. A model without morph targets only turns its head.
- Lips are read in German and English. Other languages work from the sound alone, less exactly.
- One recording holds one speaker.
- A character says one thing at a time. A new `e:say` takes the lips over from the one before.
- Skin, eyes and hair as materials work without a face. Folds and tears need one.
