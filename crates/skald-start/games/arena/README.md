# TITLE

A shooter for two teams made with the engine Skald. Start it with `skald play` in this folder.

*Play* begins a match at once, with bots in every place that nobody takes. In *Clash* the team wins that first beats 25 opponents, in *Hold the deck* the one that stands on the deck in the middle for 80 seconds. After one match the other one begins.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk, look around | W A S D or arrows, mouse | Left stick, right stick |
| Shoot, aim | Left and right mouse button | RT, LT |
| Run | Shift | Press the left stick |
| Jump | Space | A |
| Reload | R | X |
| Change the gun | 1 2 3 or mouse wheel | Y |
| First or third person | V | Press the right stick |
| Show a place to the team | X or middle mouse button | D-pad up |
| Table of players | Tab | Select |
| Join or leave at this screen | | D-pad right |
| Pause, start again, next match, settings | Esc | Start |

## With other people

One of you chooses *Host a game*, the others *Join a game*. All need the same files of the game. At one screen choose *Split screen*, then everybody with a gamepad presses D-pad right. More about both: `skald docs networking`.

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| points, time, players per team | `matches/clash.toml`, `matches/hold.toml` |
| the guns | `weapons/*.toml` |
| the yard | `scenes/start/walls.toml`, `scenes/start/things.toml` |
| how good the bots are | `LEVEL` in `scripts/start.luau` |
| the title | `scripts/title.luau` |
| how many may join | `players` in `net.toml` |
| other keys | `input.toml`. Players change them in the settings too |

Other kinds of match: `skald docs matches`. More about guns: `skald docs weapons`.
