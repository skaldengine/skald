# Texts and languages

A game is written in one language. Its texts stay where they belong, and one file per language holds the translations. You never collect texts by hand: a command finds them all, writes the files, and later says what is missing, outdated or too long.

Every text has a key and stands where it is written: conversations in `dialogue/`, quests in `quests/`, words of scripts in `tr`. `texts/<language>.toml` holds the translations.

A game in one language needs nothing of this page except [Fonts](#fonts). Only write `tr` around the words of your scripts from the beginning: that costs nothing, and a later translation finds them.

```toml
# game.toml
language = "en"                       # the game is written in, default "en"
languages = ["en", "de", "ar", "zh"]  # to choose from
```

```lua
tr("menu.resume", nil, "Resume")            -- key, values, text in the first language
tr("wolves", { n = 3 }, "{n, plural, one {# wolf} other {# wolves}}")
language:set("de")                          -- applies at once
language.now, language.all, language.source
```

| | |
|---|---|
| `tr(key, values, text)` | The text of this key in the language that is chosen. `values` is a table for the places in braces, nil if there are none. `text` is the text in the first language |
| `language.now`, `language.source` | The language chosen, such as `"de"`, and the one the game is written in |
| `language.all` | List of all in `languages` |
| `language:set(code)` | Changes it at once and for good, like the menu does |

`tr` looks in this order: the translation, the text of the first language in `texts/<first language>.toml`, and then `text`. If there is none of them it returns the key and warns: `texts/en.toml has no text 'menu.resume'`.

## Example: from one language to two

1. Name the languages.

```toml
# game.toml
language = "en"
languages = ["en", "de"]
```

2. Write the words of the script with `tr`:

```lua
-- scripts/start.luau
function draw()
    ui:label(60, 60, tr("start.apples", { n = store.apples or 0 }, "{n, plural, one {# apple} other {# apples}}"))
end
```

3. Let the engine find all texts:

```sh
skald text export
```

It prints how far each language is, such as `texts/de.toml: 0 of 14 texts are translated`, and the file has an empty entry for each text:

```toml
## ---- start ----
#= "{n, plural, one {# apple} other {# apples}}"
"start.apples" = ""
```

4. Fill it in: `"start.apples" = "{n, plural, one {# Apfel} other {# Äpfel}}"`. Then look at it:

```sh
skald text check
skald eval "language:set('de')"
```

In dev mode the file is read again as soon as it is saved.

A finished game starts in the language of the player's computer if the game has it, or in the one that `"game.language"` under `[defaults]` in `settings.toml` names. `language:set` and the [settings menu](settings.md) change the same option, `game.language`, and `on("language", function(e) … end)` reports it. Bots, `skald dev` and pictures use the first language until something else is chosen. The menus have their own words, see [`menu.words`](settings.md#skaldmenu).

The words of the engine's own modules (journal, messages, compass) and of the [loading screen](ui.md#the-loading-screen) are English. A game written in another language puts its own into `texts/<first language>.toml`, `skald text export` lists the keys (`ui.quest_new`, `ui.back`, …). That file can also hold the texts of your scripts, then `tr("menu.resume")` is enough.

### Where the texts come from

`export` collects:

| Key | Text |
|---|---|
| `talk.<file>.<name>` | Lines and answers of [conversations](dialogue.md) |
| `cast.<name>` | Names in `dialogue/cast.toml` |
| `cutscene.<name>.…` | Subtitles and titles of [cutscenes](cutscenes.md) |
| `quest.<id>.…` | Title, text, steps, hints and notes of [quests](quests.md) |
| `item.<id>.name`, `item.<id>.text` | Belongings, in the same way `skill.…`, `codex.…`, `recipe.…`, `shop.…`, `box.…`, `hint.…`, `feat.…`, `level.…`, `map.…` |
| `screen.<file>.<block>` | Texts of [screens](screens.md). With `key` in the block, that key |
| `ui.…` | Words of the engine's modules that the game loads |
| the key you gave | `tr` in `scripts/` |

`tr` is found only if key and text are written out: `tr("start.apples", …, "…")`. With `tr("door." .. name)` the engine cannot know the keys. Write them into `texts/<first language>.toml`, one line each, and they are exported from there. The same is true for the word beside the key of the part [`use`](building-blocks.md#use): `parts.use = { text = "Talk" }` asks for `use.Talk`, which `export` does not find by itself.

```toml
# texts/en.toml
"use.Talk" = "Talk"
```

The name of a line in a conversation is made from its words. If the words change, `export` carries the old translation along to the changed line and marks it as outdated. A fixed name with `#id:name`, written by `skald text ids`, keeps the key whatever happens to the words. Recordings need that, see [Voices](dialogue.md#voices).

Entries can also stand in tables, both mean the same:

```toml
"menu.resume" = "Weiter"
[menu]
resume = "Weiter"
```

An empty text means "not translated yet".

## Translating

```sh
skald text export                 # writes texts/<language>.toml for every language, keeps what is done
skald text export de --csv        # a table for spreadsheets in cache/texts/
skald text import cache/texts/de.csv
skald text check                  # --strict: missing ones are errors too
skald text ids                    # a fixed #id for every line in dialogue/
```

An entry of the file:

```toml
#: Ketil
#= "You're letting the cold in."
"talk.camp.k3f9a2" = "Du lässt die Kälte rein."
```

`#:` says who speaks, `#=` is the text it was translated from. If that text changes, `export` adds `#>` with the new one, and `check` calls the translation outdated until the `#=` line is gone. Your own remarks start with `# ` and stay. Entries nobody uses any more go to the end, below `## ---- No longer used, can be deleted ----`.

A table for a translator who works with a spreadsheet:

```sh
skald text export de --csv                    # writes cache/texts/de.csv
skald text import cache/texts/de.csv          # reads it again, the language comes from the name
skald text import from_ana.csv --language de
```

Its columns are `key`, `note` (who speaks, what it is), `source`, `translation` and `state`, which is `missing`, `changed` or empty. The file opens in spreadsheets with all its accents. Comma, semicolon and tab are understood when it comes back. `import` needs the columns `key` and `translation`, says how many texts changed, and leaves out keys the game does not have.

`check` also finds unknown or missing placeholders, missing plural forms, broken markup, letters no font has, and translations that are too long:

```toml
# texts/limits.toml
"ui.*" = { width = 340, style = "button", lines = 1 }
```

| Key of `texts/limits.toml` | Default | Meaning |
|---|---|---|
| the name | | A key, or the beginning of keys with `*` at its end. The most exact one counts |
| `width` | required | Room in units of a picture 1080 lines high |
| `style` | `""` | Style from [`ui.toml`](ui.md#text) in which it is measured |
| `lines` | 1 | So many lines fit |

What `check` prints and what it means:

| Message | Meaning |
|---|---|
| `de: 120 of 134 texts are translated` | How far it is |
| `is missing: …` | No translation. An error only with `--strict` |
| `the source changed to …` | Outdated. An error only with `--strict` |
| `is no longer used` | Can be deleted |
| `lacks {name}` | A value of the source is not in the translation |
| `uses {x}, which the game does not fill in` | A misspelled value: the player would see the braces |
| `lacks the plural form(s) few, many` | The language needs more forms than the first one |
| `has the markup <gold>, the source <b>` | Styles, icons or keys differ |
| `no font has the letters …` | Add a font that has them, see [Fonts](#fonts) |
| `needs 2 lines, 1 fit`, `is 400 wide, 340 fit` | Longer than `limits.toml` allows |
| `is 60 characters long, the source 25: does it fit?` | More than twice as long, and no limit is given. An error only with `--strict` |

The last line counts the problems. `skald check` reports only what would be wrong on the screen, such as a missing value or form. It lets missing translations pass, so a game can be tested before it is translated.

A missing translation shows the text of the first language.

## Numbers and forms

A part of ICU MessageFormat:

| | |
|---|---|
| `{name}` | A value |
| `{n, number}` | A number the way the language writes it |
| `{n, plural, =0 {none} one {# wolf} other {# wolves}}` | Forms of the language: Arabic has six, Russian three, Chinese one |
| `{n, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}` | |
| `{who, select, she {her} he {his} other {their}}` | |

`{{` is a brace.

`#` is the number inside of a form. `=0`, `=1` and so on are exact numbers and go before the forms of the language. `other` is always needed. A form may contain further places, also of the same kind.

Values come from the table in `tr`. In conversations, quests and hints they are the names of [facts](quests.md#facts): `{beacon.wood}`. A value that is missing stays visible as `{name}`.

Numbers have at most three decimals. Thousands are grouped from five digits on, the way the language does it:

| Language | 12000.5 |
|---|---|
| `en` and all not named here | 12,000.5 |
| `de`, `es`, `it`, `nl`, `pt`, `id`, `tr`, `da`, `el`, `sl`, `hr`, `sr`, `ro` | 12.000,5 |
| `fr`, `ru`, `uk`, `pl`, `cs`, `sk`, `sv`, `fi`, `nb`, `hu`, `bg`, `lt`, `lv` | 12 000,5 |

Which forms a language needs in `plural`:

| Language | Forms |
|---|---|
| `ja`, `zh`, `ko`, `vi`, `th`, `id`, `ms` | `other` |
| `en`, `de`, `nl` and all not named here | `one`, `other` |
| `fr`, `es`, `it`, `pt`, `ca` | `one`, `many` (for millions), `other` |
| `ru`, `uk`, `be`, `pl` | `one`, `few`, `many`, `other` (for fractions) |
| `cs`, `sk` | `one`, `few`, `many` (for fractions), `other` |
| `hr`, `sr`, `bs`, `ro` | `one`, `few`, `other` |
| `sl` | `one`, `two`, `few`, `other` |
| `lt` | `one`, `few`, `many`, `other` |
| `lv` | `zero`, `one`, `other` |
| `he` | `one`, `two`, `other` |
| `ar` | `zero`, `one`, `two`, `few`, `many`, `other` |

`selectordinal` (1st, 2nd) has forms for `en`, `fr`, `sv` and `it`. All others have `other` alone.

## Fonts

Fonts are files in `fonts/`, named in `ui.toml`. Each letter comes from the first file that has it.

```toml
[font.text]                                    # used where nothing else is named
files = ["EBGaramond.ttf", "Amiri.ttf", "NotoSerifSC.ttf"]
weight = 500                                   # of a variable font
language = { ja = ["EBGaramond.ttf", "NotoSerifJP.ttf"] }
[font.title]
files = ["Cinzel.ttf"]
```

| Key of `[font.<name>]` | Default | Meaning |
|---|---|---|
| `files` | required | In `fonts/`. Each letter comes from the first one that has it. |
| `weight` | – | Of a variable font, 400 is normal |
| `language` | `{}` | Other files for a language, they come first |

A game without a font of its own shows the built-in one, which has capitals only and no Arabic, Greek or Chinese letters. So the first step to a readable game is one file in `fonts/` and three lines:

```toml
# ui.toml
[font.text]
files = ["EBGaramond.ttf"]
```

TTF and OTF files work. The other fonts are used by [styles](ui.md#text): `font = "title"` in `[style.title]`. `fonts/` is looked up in the game folder first and then in `cache/art`.

Letters are shaped (Arabic, ligatures, accents), and text from right to left runs that way, with rows and lists mirrored. `skald build` packs the fonts that `ui.toml` names. A large font that only one language needs is loaded when that language is chosen, not at the start.

Check the licence of a font before you give it away. The SIL Open Font License allows it.

## Pseudo languages

`language:set("xx")` shows every text longer and with accents: what stays plain English is not translated, what is cut off has too little room. `xr` also runs from right to left. Both are always there.

```sh
skald eval "language:set('xx')"      # in brackets, with accents, about 40 % longer
skald eval "language:set('xr')"
skald eval "language:set('en')"
```

A look at the settings, the journal and one conversation in `xx` shows nearly all places that are too narrow, before anybody has translated a word.

## Recordings in several languages

A recording lies in `voice/<language>/<conversation>/<key>.ogg` or `.wav`. A line without a recording in the chosen language uses the one of the first language. How to name and record them is under [Voices](dialogue.md#voices).

## When something is wrong

| Message or what one sees | Why, and what to do |
|---|---|
| `game.toml names no other language. Example: languages = ["en", "de"]` | `skald text export` has nothing to write |
| `'x' is not a language to translate into. Available in game.toml: …` | Add it to `languages` first |
| `the game has no language 'x'. Available: …, and for tests xx, xr` | `language:set` with a language that is not in `languages` |
| `text 'x' has to be a string or a table of strings` | A number or a list stands in `texts/<language>.toml` |
| `a '{' without a name after it at character 5, write '{{' for the sign` | A brace that is meant as a sign |
| `a '}' too many` | |
| `unknown kind 'x' for {n}. Available: number, plural, selectordinal, select` | |
| `{n, …} needs the case 'other'` | |
| `the column 'key' is missing` | The first line of the CSV was changed or removed |
| `'x' is not a text of this game and was skipped` | The key was renamed since the table was made. Export again |
| A text stays in the first language | It is not translated, or it is not in `tr`. `xx` shows which: what has no accents is not in `tr` |
| Empty boxes or missing letters | No font has them. `skald text check` names the letters |
| The menus are half in English | They have their own words, see [`menu.words`](settings.md#skaldmenu) |

Next: [Dialogue](dialogue.md), [Interface](ui.md), [Settings, menus and input](settings.md), [Shipping](shipping.md).
