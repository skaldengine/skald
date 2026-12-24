# Dialogue

Conversations are text files in `dialogue/<name>.talk`. The engine turns them into subtitles, camera shots, looks and gestures. `skald check` finds unknown nodes, speakers, facts, commands and sounds.

```
// dialogue/camp.talk
== start
if beacon.lit: -> after
Ketil: Come closer. You're letting the cold in.
Hero: There is no door.
Ketil (close, point): You saw no light on your way up. #look:beacon
-> ask

== ask
+ Why haven't you gone up? | Two nights. And you haven't gone up?
    Ketil (sad): With this knee?
    ~ ketil.knee = true
    -> ask
* {has("lantern")} Show him the lantern
    -> lantern
+ I'll light it.
    -> end
```

```lua
local dialogue = require("skald/dialogue")
dialogue.start("camp")        -- runs beside the script. dialogue.active is true until it is over
dialogue.play("camp/ask")     -- in go(): starts at a node and waits for the end
```

## The format

| Line | Meaning |
|---|---|
| `== name` | Begins a node. A conversation starts at `start`. |
| `Speaker: text` | Someone speaks. The name is an entry of `cast.toml`. |
| `Speaker (mood, shot): text` | With an expression (`sad`, `angry`, … or an entry of `anim` in the cast) and a shot (see [Camera](#camera)) |
| `: text` | Narration without a speaker |
| `* text` | An answer that disappears once it was chosen |
| `+ text` | An answer that stays |
| `* {condition} Short \| What is said -> node` | Only offered if the condition holds. The list shows `Short`, the hero says the rest. |
| `-> node`, `-> file/node` | Go there. `-> end` ends the conversation. |
| `-> node ->` | Go there and come back at its end or at `<-`. If the node was reached with `-> node`, `<-` has no effect and the lines below it follow. |
| `if x:`, `elif x:`, `else:` | The indented lines below, or one jump on the same line |
| `~ statement` | Changes a fact or calls a function: `~ ketil.trust += 1`, `~ begin("beacon")` |
| `random:`, `cycle:`, `sequence:` | One of the `- ` lines below: any but the last one, in turn, or one after the other until the last one stays |
| `@ command` | A [stage direction](#stage-directions) |
| `@timer 6 -> node` | Before answers: six seconds to choose, then `node` |
| `// text` | A comment |

Indentation (spaces) shows what belongs to an answer or an `if`. Conditions are Luau expressions. They see all [facts](quests.md#facts), and `has`, `count`, `quest`, `step`, `done`, `seen("node")`, `visits("node")`, `knows`, `skill`, and for what people think of the player `opinion("ada")`, `standing("village")`, `wanted()` and `fine_of("village")`, see [Likes and dislikes](residents.md#likes-and-dislikes). Your own come from `require("skald/logic").add("name", f)`.

`{name}` puts a fact into the text, `{n, plural, one {# bundle} other {# bundles}}` chooses by number, see [Texts](texts.md#numbers-and-forms). `<b>`, `<gold>`, `<icon:star>` and `<key:use>` work as [everywhere](ui.md#text).

Tags at the end of a line, `#tag` or `#tag:value`:

| Tag | Meaning |
|---|---|
| `#id:name` | Fixed key for translation and recording. Without it the key comes from the text. `skald text ids` writes one into every line. |
| `#voice:file` | Another recording than the one named like the key |
| `#cam:close` | Shot. `keep` stays with the current one, `listener` shows the other person |
| `#anim:clip` | Animation of the speaker |
| `#look:entity` | Where the speaker looks |
| `#cut`, `#cut:0.6` | The next line interrupts this one 0.35 (or 0.6) seconds before its end |
| `#time:2` | Seconds, if there is no recording |
| `#hold` | Waits for a key |
| `#sound:name`, `#event:name` | A sound, an event for `on(name, f)` |
| `#note:text` | A small note beside an answer |

## The cast

`dialogue/cast.toml` says who speaks. All keys are optional.

```toml
[Ketil]
name = "Ketil"                      # shown above the subtitle, can be translated
entity = "ketil"                    # default: the name of the entry
color = [0.93, 0.74, 0.44, 1]       # of the name
gestures = ["talk", "warm_hands"]   # some lines get one of these
anim = { nod = "nod_twice" }        # word in brackets → animation
pace = 14                           # letters per second without a recording
head = "head"                       # bone the camera looks at
[Hero]
player = true                       # speaks the answers
```

| Key of `cast.toml` | Default | Meaning |
|---|---|---|
| `name` | `""` | Shown above the subtitle |
| `entity` | – | Thing in the scene, if it is not called like the entry |
| `player` | false | Speaks the answers |
| `color` | – | Of the name, red, green, blue and opacity |
| `head` | – | Bone the camera looks at |
| `anim` | `{}` | Word in brackets and its animation |
| `gestures` | `[]` | Animations, some lines get one of these |
| `pace` | – | Letters per second without a recording |
| `picture` | – | Portrait from `ui/` for the [talk window](#a-talk-window) |
| `pitch` | 1 | Of its sound for the letters |

## Camera

The first shot moves softly out of the game, after that the camera cuts: over the shoulder of the listener, nearer for a tense line (`angry`, `afraid`, `sad`, `whisper`), now and then both. It stays on one side of the two, avoids what stands in the way, and keeps the eyes in focus.

`over`, `medium`, `close`, `two`, `wide` in brackets or as `#cam:` choose a shot. `dialogue.start("camp", { camera = false })` leaves the game camera alone, `back = 2` takes two seconds back to it.

## Stage directions

| Command | |
|---|---|
| `@ wait 1.5` | |
| `@ anim who clip [hold]`, `@ base who clip` | Play once, new basic pose |
| `@ look who [target]`, `@ face who target` | Turn the head, turn the body |
| `@ walk who target [speed] [distance]` | Walks there, the conversation waits. A target is an entity or `x,y,z`. |
| `@ cam shot [who] [other]` | |
| `@ sound name [volume]`, `@ music name [volume]` | |
| `@ fade out 1`, `@ fade in 1`, `@ shake 0.3` | |
| `@ cutscene name` | Plays it and goes on afterwards |
| `@ event name …` | `on(name, function(e) … e.args end)` |

`require("skald/dialogue/stage").add("rain", function(args) … end)` adds your own.

## In scripts

| | |
|---|---|
| `dialogue.active` | A conversation is running. Let the hero stand still meanwhile. |
| `dialogue.stop()` | Break off, for example because a fight begins |
| `dialogue.bark("guard/greet")` | A line in passing: no camera, dropped while a conversation runs |
| `dialogue.banter("road/talk")` | A conversation on the way. Pauses for a real one and repeats the interrupted line afterwards. |
| `dialogue.choices()`, `dialogue.choose(1)`, `dialogue.next()` | For bots and your own displays. `choose` also takes the beginning of the text. |
| `dialogue.history` | Everything said: `{ who, name, text, choice }` |
| `dialogue.options` | `auto` (false: every line waits for a key), `camera`, `next` (actions), `skip` |
| `on("line", f)`, `on("choice", f)`, `on("talk", f)`, `on("talk_end", f)` | |

`use` goes on to the next line, holding `skip` winds forward to the next answer. A [save](saving.md) in the middle of a conversation goes on with the same line. If the text of the file has changed since, its node starts again.

The look of the answers: replace `row(entry, i, pick)` or `box(rows, left)` in `require("skald/dialogue/choices")` with functions that return [ui blocks](ui.md).

## Subtitles

`require("skald/subtitles")` shows lines of conversations and cutscenes. Long texts come in several parts, each as long as its share of the text.

```lua
subtitles.set({ rows = 3, bottom = 120 })
subtitles.show({ who = "Ketil", text = "Mind the wall.", secs = 3 })
```

| Option | Default | |
|---|---|---|
| `width` | 1000 | Of 1080 lines |
| `rows` | 2 | |
| `pace` | 15 | Letters per second without a recording |
| `bottom` | 96 | |

On a split screen every player sees the line in the own picture. `view = 2` in `show` keeps it to the second one.

`subtitles.set({ on, size, background, names })` changes the player's own options. Whether subtitles appear, how large they are, the box behind them and the name of the speaker belong to the player: [`access.subtitles`](settings.md#options-a-game-gets-for-free) and the options after it.

## A talk window

Instead of subtitles, a window as in role-playing games: a portrait, the name, and the text letter by letter. One line in the script of the scene is enough:

```lua
local box = require("skald/dialogue/box")
box.options.sound = "click"      -- a short sound for the letters, "" = none
```

```toml
[Marrit]                         # dialogue/cast.toml
name = "Marrit"
picture = "marrit"               # ui/marrit.png
pitch = 1.2
```

A key first shows the rest of a line that is still being written, then goes on. While answers are offered, they stand above the window and the question stays in it. What is said in passing (`bark`, `banter`) remains a subtitle.

| Key of `box.options` | Default | |
|---|---|---|
| `w`, `bottom` | 1180, 48 | Width, distance from the lower edge |
| `rows` | 3 | So many lines it has at least, longer texts make it higher |
| `portrait` | 180 | Size of the picture |
| `pace` | 46 | Letters per second |
| `sound`, `volume` | `""`, 0.25 | With a [recording](#voices) the letters are silent |

Colours and border are `[box.talk]` in `ui.toml`, the letters `[style.talk]`. The player's option for subtitles does not hide it. Lines now wait for a key, `dialogue.options.auto = true` lets them go on by themselves. Replace `box.build(line)` with a function that returns [ui blocks](ui.md) for a window of your own.

## Voices

A recording has the key of its line as its name: `voice/<language>/<conversation>/<key>.ogg` (or `.wav`), for cutscenes `voice/<language>/cutscene/<key>.ogg`. Then the line lasts as long as the recording. A language without its own recordings uses those of the first one. 

A character with a [face](faces.md) moves the lips to the recording. The text of the line helps to find the sounds, in German and English. Without a recording the lips follow the text alone, in any language. Expressions from the brackets, `Ketil (sad): …`, last until the next line of the same character. Characters without a face just do not move the mouth.

`skald text export` lists the keys.
