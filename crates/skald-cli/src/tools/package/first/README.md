# NAME

Lanterns that light up when somebody comes near.

```toml
# game.toml
[packages]
NAME = "1.0"
```

| | |
|---|---|
| `prefab = "NAME/post"` | A lantern with its light |
| `NAME_glow = { reach = 5, power = 40 }` | Makes any object with a `light` do the same |

`skald package check NAME` plays the example in `scenes/demo.toml`.
