# TITLE

A short story made with the engine Skald. Start it with `skald play` in this folder.

Somebody at the stone circle needs help. Go and talk to her.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | W A S D or arrows | Left stick or D-pad |
| Look around | Mouse | Right stick |
| Run | Shift | Left stick pressed, or LT |
| Jump | Space | A |
| Talk, hold up the splinters | E | X |
| Journal | J or Tab | View |
| Pause, save, load, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| what is said | `dialogue/wren.talk`: `skald docs dialogue` |
| who speaks | `dialogue/cast.toml` |
| the quest | `quests/stone.toml`: `skald docs quests` |
| the cutscene | `cutscenes/kindle.toml`: `skald docs cutscenes` |
| what the story remembers | `facts.toml` |
| the valley | `scenes/start.toml` |
| other keys | `input.toml`. Players change them in the settings too |

`skald story` shows how far the story is, `skald text export` prepares it for translation: `skald docs texts`.
