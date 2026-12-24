# TITLE

A small role-playing game in pixels, seen from above, made with the engine Skald. Start it with `skald play` in this folder.

Somebody has taken the light out of the great lamp of Tallow and left a receipt. Every other light in the village was lit from that one, so now it is dark. Talk to people, go under the hill, and bring it back. A goose is involved.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | W A S D or arrows | Left stick or D-pad |
| Talk, read, open | E or Enter | A |
| Strike, also ink that flies towards you | Space, J or left mouse button | X or RB |
| Roll, nothing hurts you meanwhile | Shift or K | B or RT |
| Drink a red bottle | Q or R | Y |
| Bag and quests | Tab or I | Select |
| Pause, save, settings | Esc | Start |

The game saves by itself when you enter the village, the vault and the long hall. After a defeat you wake at the last of these places with everything you found.

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| what people say | `dialogue/`, one file per person. `dialogue/cast.toml` has names, portraits and the pitch of their voices |
| the quests | `quests/`, and what they ask about in `facts.toml` |
| what there is to carry, to wear and to buy | `items.toml`, `shops/odo.toml`, `loot.toml` for the chests |
| hearts, foes, the collector | `balance.toml`, experience in `experience.toml` |
| the village and the vault | the maps in `scenes/start/ground.toml` and `scenes/vault/rooms.toml`, one sign per tile |
| who stands where | `scenes/start.toml`, `scenes/start/things.toml`, `scenes/vault/` |
| doors between the scenes, names of rooms, where one wakes | `places.toml` |
| what clerks and coffers do | `move` in `scripts/foes.luau` |
| what the collector does | `ACT` and `PLAN` in `scripts/collector.luau` |
| the pictures | `sprites/`, `tiles/`, portraits in `ui/`: paint over them, the size stays. `_n` is the relief of a picture, `_g` what shines |
| other keys | `input.toml`. Players change them in the settings too |

A new person is an entity with `parts.use` in `scenes/start.toml`, a line in `TALK` in `scripts/people.luau`, an entry in `dialogue/cast.toml` and a file in `dialogue/`.
