# TITLE

A kart race made with the engine Skald. Start it with `skald play` in this folder.

| | Keyboard | Gamepad |
|---|---|---|
| Steer | A D or arrows | Left stick |
| Throttle, brake and reverse | W S or arrows | Right and left trigger |
| Handbrake | Space | A |
| Camera | C | Y |
| Back on the road | R | B |
| Pause, start again, settings | Esc | Start |

A steering wheel works too: the pedals are throttle and brake, button 1 is the handbrake. Triggers and pedals count as
far as they are pressed: `analog = true` in `input.toml`.

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| more laps, more, better or slower rivals | `LAPS`, `RIVALS` and `SKILLS` at the top of `scripts/start.luau` |
| another course | the `points` in `tracks/loop.toml`, then `skald track check loop` and `skald track show loop` |
| another car | `preset` in `cars/kart.toml`, and its numbers: `skald docs cars` |
| a second car and a second track beside these | `skald docs cars`, *Your first car on your own track* |
| what helps the player at first: brakes, traction, the ideal line on the road | `drive.aids.default` in `scripts/start.luau`. Players choose for themselves in the pause menu |
| no ghost of the best lap | take out the lines with `race.ghost` and `delta` |
| another time of day | `[env]` in `scenes/start.toml` |
| other keys | `input.toml`. Players change them in the settings too |

Pit stops, replays, a split screen and races over the network are a few lines each: `skald docs racing`. A workshop with parts, championships, liveries, weather in the race and points for drifting: `skald docs racing-game`.
