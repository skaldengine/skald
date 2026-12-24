# TITLE

Football three against three in a cage, with two keepers, made with the engine Skald. Start it with `skald play` in this folder.

A match takes three minutes. The boards keep the ball inside, so it never stops but for a goal. If it is a draw, the next goal wins. You play one man at a time: always the one who has the ball, or who is about to get it. The computer plays all others and both keepers.

| | Keyboard | Second person at it | Gamepad |
|---|---|---|---|
| Run | W A S D | Arrows | Left stick |
| Sprint | Shift | Right Ctrl | RT |
| Pass where you look. Without the ball: take over the man nearest to it | Space | Enter | A |
| Shoot: hold, let go. Up or down chooses the corner | F or left mouse button | Right Shift | X |
| Without the ball: tackle. When it comes through the air: volley | F | Right Shift | X |
| Join or leave at this screen | | P | Select |
| Pause, change sides, settings | Esc | | Start |

The longer a shot is held, the harder and the higher it gets. In the red it goes over the goal. Who has the ball is a little slower than who runs after it.

## With other people

Up to four people play at one screen: press P for the second half of the keyboard, or Select on a gamepad. *Play against the computer* puts all of them into one team, *Play against each other* fills both.

Over the network one of you chooses *Host a game*, the others *Join a game*, up to six people altogether. All need the same files of the game. More: `skald docs networking`.

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| how long a match takes, how fast they run, how hard they shoot | `balance.toml` |
| how good the computer is | `LEVEL` in `scripts/start.luau`, `[level.…]` in `balance.toml` |
| what the computer thinks | `scripts/mind.luau`, `scripts/keeper.luau` |
| the shirts | `[shirt_blue]` and the others in `materials.toml` |
| the evening | `[env]` in `scenes/start.toml`, the masts in `scenes/start/lights.toml` |
| the camera | `look` in `scripts/show.luau` |
| other keys | `input.toml`. Players change them in the settings too |

For another sport begin with `scripts/ball.luau`, which says how the ball flies and bounces, and `scripts/touch.luau`, which says what one may do with it.
