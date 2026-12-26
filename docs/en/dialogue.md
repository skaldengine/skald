# Dialogue

Conversations are text files in `dialogue/<name>.talk`. The engine turns them into subtitles, camera shots, looks and gestures. `skald check` finds unknown nodes, speakers, facts, commands and sounds.

Use a conversation wherever somebody says something that depends on what happened before, or where the player answers. For a scene with fixed shots and no answers, take a [cutscene](cutscenes.md). For a single line without a file, `subtitles.show` is enough, see [Subtitles](#subtitles). A guide that builds a whole small story from nothing is [Your first story game](first-story-game.md).

## The smallest conversation

Three files. The first says who speaks:

```toml
# dialogue/cast.toml
[Mara]
entity = "mara"
[Hero]
name = "You"
entity = "hero"
player = true
```

The second is the conversation:

```c
// dialogue/mara.talk
== start
Mara: You are late.
* I got lost.
    Mara: Everybody does.
* Am I?
    Mara: By a year.
-> end
```

The third starts it. This is the script of the scene, and the scene has two things named `mara` and `hero`:

```lua
-- scripts/start.luau
local dialogue = require("skald/dialogue")
local parts = require("skald/parts")

function start()
    parts.add(world:find("mara"), "use", {
        text = "Talk",
        reach = 2.2,
        run = function() dialogue.start("mara") end,
    })
end
```

Within 2.2 metres of Mara the word *Talk* appears with the key for it. After the key the camera moves over the shoulder of the hero, the line stands at the bottom, and two answers follow. The hero has to stand still meanwhile. With [`skald/player`](building-blocks.md#skaldplayer) that is one line in `tick`: `me.active = not dialogue.active`.

A cast entry without `name` speaks without a name above the line: `Mara` above has none, so only the text is shown.

## A longer one

```c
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

### Rules of the format

- Indentation shows what belongs to an answer or an `if`. Only spaces count, tabs are an error. All lines of one block have to be indented equally.
- A name in front of a colon has to be in `cast.toml`. Upper and lower case do not matter, and a space, `-` or `'` in the name counts as `_`: `Old Tom:` is the entry `[old_tom]`. A sentence with a colon in it is written as narration, with `:` in front.
- Answers that stand one after the other belong together. The picture shows them in this order. A line between two answers makes two questions of them.
- An answer either ends with `-> node` or has indented lines below it, not both. Without either, the conversation goes on after the last answer.
- If no answer is left, because all `*` were chosen and no condition holds, the conversation goes on below them, and it ends if nothing stands there.
- The part after `|` may name a speaker (`* Ask her | Hero (sad): Why?`). Without a name the entry with `player = true` speaks.
- The engine remembers a chosen `*` by its text (or by `#id`). If you change the text, the answer is offered once more, also in old saves.
- `//` begins a comment at the start of a line or after a space, so `https://` stays text.

`random:`, `cycle:` and `sequence:` remember where they were. Each `- ` line may have more lines indented below it:

```c
== greeting
sequence:
    - Mara: You again.
    - Mara: Still here?
        Hero: Still here.
    - Mara (sad): I have nothing left to say.
-> ask
```

The first visit shows the first entry, the second the second, and from the third on it stays at the last. `cycle:` begins again after the last one, `random:` never takes the same one twice in a row.

### Conditions

Conditions are Luau expressions. They see all [facts](quests.md#facts), and `has`, `count`, `quest`, `step`, `done`, `seen("node")`, `visits("node")`, `knows`, `skill`, and for what people think of the player `opinion("ada")`, `standing("village")`, `wanted()` and `fine_of("village")`, see [Likes and dislikes](residents.md#likes-and-dislikes). Your own come from `require("skald/logic").add("name", f)`.

All words a condition or a `~` line may use:

| Word | Meaning |
|---|---|
| `beacon.lit`, `ketil.trust` | A [fact](quests.md#facts). `~ beacon.lit = true` changes it |
| `seen("node")`, `visits("node")` | Was this node of the same conversation reached, how often. `seen("camp/ask")` asks about another file |
| `has("wood")`, `has("wood", 3)`, `count("wood")` | [Belongings](quests.md#belongings) |
| `give("wood", 2)`, `take("wood", 2)`, `worn("body")` | Gives, takes away, what is worn in this place |
| `quest("beacon")` | `"none"`, `"active"`, `"done"` or `"failed"` |
| `step("beacon", "wood")`, `done("beacon", "wood")`, `done("beacon")` | State of a step, is a step or a whole quest done |
| `begin("beacon")`, `fail_quest("beacon")` | Begins a [quest](quests.md#quests), lets it fail |
| `learn("runa")`, `knows("runa")` | Discovers an entry of the [codex](quests.md#codex-and-skills), asks for it |
| `skill("climbing")`, `points(1)` | Level of a skill, gives points for skills |
| `level()`, `xp(20)` | Level of the player, gives [experience](quests.md#experience-and-levels) |
| `recipe("torch")` | Teaches a secret [recipe](quests.md#crafting) |
| `status("poison", 5)`, `cure("poison")`, `suffers("poison")` | [States](abilities.md) of the own figure |
| `discover("mill")`, `discovered("mill")` | [Places on the map](quests.md#maps) |
| `hint("climb")`, `knows_hint("climb")` | [Hints](quests.md#hints) |
| `feat("friend")`, `has_feat("friend")` | [Achievements](quests.md#achievements) |
| `opinion`, `standing`, `wanted`, `fine_of`, `settle` | [Likes and dislikes](residents.md#likes-and-dislikes) |

A word is loaded when a text first needs it, so a game does not pay for the others. `level`, `xp`, `recipe`, `status`, `cure`, `hint` and `feat` give way to a fact of the same name in `facts.toml`. Everything else of Luau works too: `and`, `or`, `not`, `==`, `math.random(6)`.

A function of your own:

```lua
-- scripts/start.luau
local save = require("skald/save")
require("skald/logic").add("late", function() return save.played > 1800 end)
```

```c
* {late()} Can I sleep here?
```

`skald check` knows it as soon as the script contains the call with the name written out.

### Values in a text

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
| `#hold` | Waits for a key, also if there is a recording |
| `#sound:name`, `#event:name` | A sound, an event for `on(name, f)` |
| `#note:text` | A small note beside an answer. One word: `#note:lie`. It is translated under the key `choice.lie` |

An unknown tag is an error that lists the possible ones, so a `#` in front of a word at the end of a line cannot slip through. `#3` or `# 3` is text.

How long a line without a recording stands: 0.7 seconds and one more second for every 15 letters, at least 1.4 seconds. `pace` in the cast changes the 15 for one person. A Chinese, Japanese or Korean sign counts as 2.4 letters. With a recording the line lasts as long as the recording and 0.25 seconds more.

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

Whoever speaks looks at the listener, and the others look at whoever speaks. After the conversation all of them look ahead again. About half of the lines get one of the `gestures`, never the same twice in a row. A word in brackets that the [face](faces.md) knows as an expression (`angry`, `sad`, `happy`, `afraid`, `surprised`, `calm`, …) changes the face, every other word is looked up in `anim`. A word that is in neither has no effect.

A speaker without a thing in the scene (`entity` names nothing) is a voice: the line appears, and the camera stays where it is.

## Camera

The camera cuts to the first shot and from shot to shot: over the shoulder of the listener, nearer for a tense line (`angry`, `afraid`, `sad`, `whisper`), now and then both. It stays on one side of the two, avoids what stands in the way, and keeps the eyes in focus.

`over`, `medium`, `close`, `two`, `wide` in brackets or as `#cam:` choose a shot. `dialogue.start("camp", { camera = false })` leaves the game camera alone, `back = 2` takes two seconds back to it, `blend = 1.1` glides to the first shot in that many seconds instead of cutting.

| Shot | What it shows | Vertical angle |
|---|---|---|
| `over` | The speaker over the shoulder of the listener | 34° |
| `medium` | The speaker alone, down to the chest | 32° |
| `close` | The face | 26° |
| `two` | Both | 36° |
| `wide` | Both and the place around them | 46° |

`require("skald/dialogue/camera").kinds.close.fov = 30` changes a shot for the whole game.

In a [2D game](2d.md) and in a conversation in which nobody but the player has a thing in the scene, the camera of the game stays.

## Stage directions

| Command | |
|---|---|
| `@ wait 1.5` | Seconds, 1 without a number |
| `@ anim who clip [hold]`, `@ base who clip` | Play once (`hold`: stay in the last pose), new basic pose |
| `@ look who [target]`, `@ face who target` | Turn the head (without a target: ahead again), turn the body. `face` takes at most 1.5 seconds |
| `@ walk who target [speed] [distance]` | Walks there, the conversation waits. A target is an entity or `x,y,z`. 1.5 m/s, and it stops 0.9 m away. It gives up after 12 seconds or when something is in the way |
| `@ cam shot [who] [other]` | A [shot](#camera), without names of whoever spoke last |
| `@ sound name [volume]`, `@ music name [volume]` | Volume 1 and 0.6 without a number. `@ music` alone ends the music |
| `@ fade out 1`, `@ fade in 1`, `@ shake 0.3` | Seconds (0.8) and strength (0.3) |
| `@ cutscene name` | Plays it and goes on afterwards |
| `@ event name …` | `on(name, function(e) … e.args end)`. `e.args[1]` is the name itself, the words after it follow |

`who` is an entry of the cast or the name of a thing in the scene. Words are separated by spaces, `"` holds several together: `@ event say "two words"`. The space after `@` may be left out.

`require("skald/dialogue/stage").add("rain", function(args) … end)` adds your own. If the function waits (`wait_real(1)`), the conversation waits with it:

```lua
-- scripts/start.luau
require("skald/dialogue/stage").add("rain", function(args)
    world.weather:set("storm", tonumber(args[1]) or 30)
end)
```

`@ rain 10` then lets a [storm](weather.md) rise in ten seconds.

`@ walk` moves the body in a straight line and does not look for a way around things. For a longer way send an [event](#in-scripts) and let the script lead the figure.

## In scripts

| | |
|---|---|
| `dialogue.start(file, o)` | Begins at `start`, or at a node: `"camp/ask"`. Returns the conversation, its `over` is true at the end. A running one is broken off. `o`: `with` = the thing that listens (the player), `camera` = false leaves the camera alone, `back` = seconds back to the camera of the game (1.1), `blend` = seconds the camera takes to the first shot (0, it cuts) |
| `dialogue.play(file, o)` | The same in `go()`, and waits for the end |
| `dialogue.active` | A conversation is running. Let the hero stand still meanwhile. |
| `dialogue.stop()` | Break off, for example because a fight begins |
| `dialogue.bark("guard/greet")` | A line in passing: no camera, dropped while a conversation runs |
| `dialogue.banter("road/talk")` | A conversation on the way. Pauses for a real one and repeats the interrupted line afterwards. |
| `dialogue.choices()`, `dialogue.choose(1)`, `dialogue.next()` | For bots and your own displays. `choose` also takes the beginning of the text. |
| `dialogue.history` | Everything said: `{ who, name, text, choice }`, the last 200 lines |
| `dialogue.options` | `auto` (false: every line waits for a key), `camera`, `next` (actions), `skip` |
| `dialogue.skip` | 0 to 1: how far the skip key is held down, for a ring of your own |
| `dialogue.visits("camp/ask")` | How often a node was reached |
| `on("line", f)`, `on("choice", f)`, `on("talk", f)`, `on("talk_end", f)` | See below |

| Event | Values | When |
|---|---|---|
| `talk` | `talk` (file), `node` | A conversation begins |
| `line` | `who`, `name`, `text`, `key`, `talk` | Somebody begins to speak |
| `choice` | `text`, `key`, `talk` | The player has answered |
| `talk_end` | `talk` | It is over, also when it was broken off |

```lua
-- scripts/start.luau
on("choice", function(e) print(e.talk, e.text) end)
on("talk_end", function(e)
    if e.talk == "mara" then parts.of(world:find("gate"), "door"):open() end
end)
```

| Key of `dialogue.options` | Default | |
|---|---|---|
| `auto` | true | A line goes on by itself when its time is over |
| `camera` | true | Shots during conversations |
| `next` | `{ "use", "jump", "attack" }` | Actions that go on to the next line |
| `skip` | `"skip"` | Action that winds forward while it is held, from 0.45 seconds on. A shorter press goes on by one line |

While a conversation runs, the game gets no keys, and the automatic [save](saving.md#slots) waits. Time goes on: whoever is dangerous has to know that the hero is talking. Set `time.scale = 0` before and back after it if the world should stand still, the conversation runs in real time.

`use` goes on to the next line, holding `skip` winds forward to the next answer. A [save](saving.md) in the middle of a conversation goes on with the same line. If the text of the file has changed since, its node starts again.

The look of the answers: replace `row(entry, i, pick)` or `box(rows, left)` in `require("skald/dialogue/choices")` with functions that return [ui blocks](ui.md). `entry` has `text`, `old` (was chosen before) and `choice.tags`, `left` is the share of the time that is left, or nil. `place()` returns the options for [`U.show`](ui.md#layers), by default the lower edge with a distance of 70.

```lua
-- scripts/start.luau
local U = require("skald/ui")
local choices = require("skald/dialogue/choices")
function choices.row(entry, i, pick)
    return U.button(`{i}  {entry.text}`, pick, { id = tostring(i), first = i == 1, w = "grow" })
end
function choices.place() return { anchor = "right", margin = 80 } end
```

### A display of your own

`dialogue.display` replaces the subtitles in conversations. It is a table with these functions:

| Function | |
|---|---|
| `show(line)` | A line begins. `line` has `who` (the name shown), `key` (entry of the cast), `text`, `secs`, `color`, `quiet` (said in passing), `voiced` (there is a recording). Returns the table that `clear` gets back |
| `clear(line)` | This line is over, without a line everything goes |
| `rush(line)` | Optional. A key was pressed. Return true if it only showed the rest of the text |
| `ask(on)` | Optional. Answers begin or end. Without it `clear()` is called before answers |

`hold` of the table is set after `show` and is true if the line waits for a key. [The talk window](#a-talk-window) is made this way.

## Subtitles

`require("skald/subtitles")` shows lines of conversations and cutscenes. Long texts come in several parts, each as long as its share of the text.

```lua
subtitles.set({ rows = 3, bottom = 120 })
subtitles.show({ who = "Ketil", text = "Mind the wall.", secs = 3 })
```

| Option | Default | |
|---|---|---|
| `width` | 1000 | Of 1080 lines |
| `rows` | 2 | Lines at once |
| `pace` | 15 | Letters per second without a recording |
| `bottom` | 96 | Distance from the lower edge |

| Function | |
|---|---|
| `subtitles.show(line)` | `who` = name shown above it, `text`, `secs` (from the length of the text), `color` of the name, `quiet = true` gives way to a line that is not quiet, `hold = true` stays until `clear`, `view` = only in this picture of a split screen. Returns the line |
| `subtitles.clear(line)` | Takes this line away, without one all of them |
| `subtitles.current()` | The line that is shown |
| `subtitles.time(text, pace)` | Seconds it takes to read the text |
| `subtitles.lift(y)` | Moves them up by so many points, to make room for something below |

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

Colours and border are [`[box.talk]`](ui.md#colours-and-boxes) in `ui.toml`, the letters `[style.talk]`. The player's option for subtitles does not hide it. Lines now wait for a key, `dialogue.options.auto = true` lets them go on by themselves. Replace `box.build(line)` with a function that returns [ui blocks](ui.md) for a window of your own.

## Voices

A recording has the key of its line as its name: `voice/<language>/<conversation>/<key>.ogg` (or `.wav`), for cutscenes `voice/<language>/cutscene/<key>.ogg`. Then the line lasts as long as the recording. A language without its own recordings uses those of the first one. `require("skald/voice").volume = 0.8` makes all of them quieter, the player has an own [option](settings.md#what-the-game-has-to-do-itself) for it if the game lists it.

The way to a recorded conversation:

1. Write the text and run `skald text ids`. Every line now ends with a fixed `#id:…`, so a corrected comma does not change the name of its recording.
2. Name the recordings after the ids: the line `Ketil: Back already. #id:ketil_back` of `dialogue/camp.talk` is `voice/en/camp/ketil_back.ogg`.
3. For a first try without a microphone, [`skald voice`](cli.md#skald-voice-text) speaks a text with a computed voice.

A character with a [face](faces.md) moves the lips to the recording. The text of the line helps to find the sounds, in German and English. Without a recording the lips follow the text alone, in any language. Expressions from the brackets, `Ketil (sad): …`, last until the next line of the same character. Characters without a face do not move the mouth.

`skald text export` lists the keys.

## Example: a merchant who remembers

One file, no script beside the start. It uses a [fact](quests.md#facts), [belongings](quests.md#belongings), a condition on an answer, a question under time pressure, and a node that several others visit and leave again:

```toml
# facts.toml
[tomas]
cheated = false
price = { value = 5, min = 1, max = 9, note = "What he asks for the map" }
```

```c
// dialogue/tomas.talk
== start
if tomas.cheated:
    Tomas (angry): You. Out.
    -> end
if not seen("offer"): -> offer
Tomas: Changed your mind?
-> ask

== offer
Tomas: A map of the pass. {tomas.price, plural, one {# coin} other {# coins}}.
-> ask

== ask
* {tomas.price > 3} That is too much. | For that? It has a hole in it.
    -> haggle ->
    Tomas: {tomas.price}. Last word.
    -> ask
+ {has("coin", tomas.price)} Buy it #note:trade
    ~ take("coin", tomas.price)
    ~ give("map")
    Tomas (happy): Mind the hole.
    -> end
+ {not has("map")} Take it and run
    @timer 3 -> caught
    * Now!
        ~ give("map")
        ~ tomas.cheated = true
        -> end
+ Another time.
    -> end

== haggle
Tomas (sad): That hole was made by a wolf. It is a part of the map.
~ tomas.price -= 2
<-

== caught
Tomas (angry): I count my maps.
~ tomas.cheated = true
-> end
```

`-> haggle ->` visits the node and comes back at `<-`. The price in the text is always the present one, because `{…}` reads the fact when the line is spoken.

## Checking

```sh
skald check          # nodes, speakers, words in conditions, quests, items, commands, sounds
skald story          # facts, quests, the running conversation with its last line and the answers offered
skald eval "require('skald/dialogue').start('tomas/ask')"
skald eval "require('skald/dialogue').choose('Buy')"
skald story --filter tomas
```

`skald story` answers with everything that is true at the moment. During a conversation `conversation` is `{ "talk": "tomas", "line": { … }, "choices": ["Buy it", "Another time."] }`, otherwise null. `visited` lists the nodes that were reached, with their number of visits.

A [bot](testing.md#bots) plays a conversation like this:

```lua
-- bots/tomas.luau
local dialogue = require("skald/dialogue")
local bag = require("skald/bag")
bag.give("coin", 9)
dialogue.start("tomas")
return function(dt)
    if dialogue.active then
        dialogue.next()
        dialogue.choose("Buy it")
    elseif bag.has("map") then
        pass("bought the map")
    else
        fail("the conversation is over and there is no map")
    end
    return {}
end
```

## When something is wrong

| What one sees | Why, and what to do |
|---|---|
| `'Bob' is not in dialogue/cast.toml. Available: … Narration starts with ':'` | A word with a colon after it is a speaker. Add the entry, or put `:` in front of the line |
| `text before the first node. Start with a line like '== start'` | A line stands above the first `==` |
| `there is no node 'b'. Available: …` | A jump to a name that does not exist in this file. Another file: `-> file/node` |
| `indented by 5 spaces, the lines above by 3` | Lines of one block begin at the same column |
| `indent with spaces, not with tabs` | Set the editor to spaces for `.talk` files |
| `either '-> …' at the end of the choice or lines indented below it, not both` | Move the jump to the end of the indented lines |
| `'@timer' without choices after it` | `@timer` stands directly in front of the answers |
| `facts.toml does not declare 'mara.trsut'. Did you mean 'mara.trust'?` | A typing mistake, or a fact that is missing in `facts.toml` |
| `dialogue/x.talk runs in circles without a line` | Two nodes jump to each other and nobody speaks |
| `the scene has no entity '…'` | A command names somebody who does not stand in this scene. `entity` in the cast has to be the name of the thing |
| An answer never appears | It is a `*` and was chosen before, or its condition does not hold: `skald eval "return require('skald/logic').check('has(\"coin\", 5)')"` |
| The camera does not move | Nobody who speaks has a thing in the scene, the game is 2D, or `camera = false` |
| The hero walks on while talking | Your `tick` moves the hero itself. Leave that out while `dialogue.active` is true |
| Text such as `{tomas.pirce}` stands in the line | No fact and no word has this name |
| The wrong line after loading | The file was changed since the save, so the node began again. That is intended |

## Limits

- One conversation runs at a time, and one `banter` beside it.
- With several players at one computer the conversation belongs to the whole game: the lines stand in every picture. There is no vote between players.
- The camera knows two people: whoever speaks and whoever listens. A round of five works, with shots of two of them at a time.

Next: [Quests, facts and belongings](quests.md), [Texts and languages](texts.md), [Faces](faces.md), [Cutscenes](cutscenes.md).
