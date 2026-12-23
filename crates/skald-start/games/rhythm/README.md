# TITLE

A game with music made with the engine Skald. Start it with `skald play` in this folder.

Press a key when its note crosses the line, and you play the melody. Missed notes cost spirit, and without spirit the song is over.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| The four lanes | D F J K or arrows | D-pad left and right, X, B |
| Go on | Enter or Space | A |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| the songs | `songs.toml`: notes as text, explained at the top of the file |
| the sound comes late, as with wireless headphones | `late` in the same file |
| speed, points | the top of `scripts/play.luau` |
| how the figure dances | `anims/dance.toml` |
| other keys | `input.toml`. Players change them in the settings too |

Bars, beats and hits: `skald docs skald/beat`.
