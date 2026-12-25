# Changed names in 0.3.0

The engine began in German, and some names in files and scripts stayed that way until 0.3.0. Now all of them are English. The engine no longer knows the old ones, with a single exception: a saved game of a player is found under its old name and goes on under the new one.

A game from before is converted with one command:

```sh
python scripts/plain/games.py path/to/game
```

It changes only places where the word has the meaning below, says which lines it was not sure about, and renames files in `effects/` and `sounds/`. Commit your game first, then look at the difference and run `skald check`.

| Where | Old | New |
|---|---|---|
| `ease` of a key in `anims/` | `weich`, `rein`, `raus`, `halt` | `smooth`, `in`, `out`, `hold` |
| Markers of a clip, `name` in `event`, also `until` and `clip:` | `an`, `aus`, `frei`, `drehen_aus` | `on`, `off`, `free`, `turn_off` |
| `state` of a fighter in `skald/combat` | `frei`, `angriff`, `taumeln`, `tot`, `szene` | `free`, `attack`, `stagger`, `dead`, `scene` |
| Effects, `kind` in `fx:burst` and `fx:emitter` | `staub`, `glut`, `brocken`, `funke`, `flamme`, `gischt` | `dust`, `cinders`, `chunks`, `sparks`, `flames`, `spray` |
| Sound of a blow where a script names none | `hieb` | `swing` |
| `entity:attach`, bone of a thing in the hand | `hand_links` | `hand_left` |
| Name of the weapon in a hand | `<name>_waffe` | `<name>_weapon` |
| `crowd.walk` | `punkte`, `halt`, `blick`, `ende` | `points`, `stops`, `look`, `done` |
| `skald/crowd` | `crowd.linse` | `crowd.lens` |
| First lines of a bot | `-- szene:`, `-- zeit:` | `-- scene:`, `-- time:` |
| `skald look --side` | `drei` | `oblique` |
| File with the saved game of a player | `spielstand.json` | `save.json` |

A mistake shows itself: an unknown `ease` or `side` is an error that lists the allowed words, and `skald check` names effects and sounds that do not exist. Only a marker is a free word. If blows stop hurting after the change, look for `name = "an"` in `anims/`.
