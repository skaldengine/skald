# Texts and languages

Every text has a key and stands where it is written: conversations in `dialogue/`, quests in `quests/`, words of scripts in `tr`. `texts/<language>.toml` holds the translations.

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

A finished game starts in the language of the player's computer if the game has it. `language:set` and the [settings menu](settings.md) change the same option, `game.language`, and `on("language", function(e) … end)` reports it. Bots, `skald dev` and pictures use the first language until something else is chosen. The menus have their own words, see [`menu.words`](settings.md#skaldmenu).

The words of the engine's own modules (journal, messages, compass) are English. A game written in another language puts its own into `texts/<first language>.toml`, `skald text export` lists the keys (`ui.quest_new`, `ui.back`, …). That file can also hold the texts of your scripts, then `tr("menu.resume")` is enough.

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

`#:` says who speaks, `#=` is the text it was translated from. If that text changes, `export` adds `#>` with the new one, and `check` calls the translation outdated until the `#=` line is gone. Your own remarks start with `# ` and stay.

`check` also finds unknown or missing placeholders, missing plural forms, broken markup, letters no font has, and translations that are too long:

```toml
# texts/limits.toml
"ui.*" = { width = 340, style = "button", lines = 1 }
```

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

Letters are shaped (Arabic, ligatures, accents), and text from right to left runs that way, with rows and lists mirrored. `skald build` packs the fonts that `ui.toml` names. A large font that only one language needs is loaded when that language is chosen, not at the start.

Check the licence of a font before you give it away. The SIL Open Font License allows it.

## Pseudo languages

`language:set("xx")` shows every text longer and with accents: what stays plain English is not translated, what is cut off has too little room. `xr` also runs from right to left. Both are always there.
