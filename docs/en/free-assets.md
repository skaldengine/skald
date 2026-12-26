# Free models, surfaces and skies

A chair, a brick wall, an evening sky: much of what a game needs has been made already, and some of it may be used for everything. `skald assets` searches [Poly Haven](https://polyhaven.com) and takes what you choose into your game, ready to use. In the [editor](editor.md#free-assets) the window *Free assets* does the same with pictures and one click.

```sh
skald assets search old chair
skald assets add ArmChair_01
skald assets add brown_mud --size 4k --name swamp
```

Everything there is given away under [CC0](https://creativecommons.org/publicdomain/zero/1.0/): you may use it, change it and sell games with it, and you need not name anybody. Naming the people who made it is still a kind thing to do, and your game knows them, see [Who made it](#who-made-it).

## Finding something

`skald assets search` looks for English words in the names, the tags and the descriptions, and all words have to fit. A word of up to three letters has to begin a word there, so that `arm` does not find `warm`. Without a word it shows what is loaded most.

| Option | |
|---|---|
| `--kind model` | Only models, only surfaces (`surface`) or only skies (`sky`) |
| `--limit 50` | How many are shown, 20 without it |
| `--picture` | Also lays the pictures of the first 24 side by side into `cache/assets.png`. An agent that searches over [MCP](agents.md#mcp-server) sees it at once |
| `--small` | Also says where the small picture of each lies on this computer |

## Into the game

| Kind | What `skald assets add` makes | How to use it |
|---|---|---|
| Model | `models/<name>.skraw` with its materials and textures, through the same way as [`skald import`](importing.md) | `model = "<name>"` at an object |
| Surface | `textures/<name>_*.png` and a [material](materials.md) in `materials/<name>.toml`, as large as the real thing in metres | `paint = { old = "<name>" }` at an object |
| Sky | `skies/<name>.hdr`, a photograph all around | `sky_image = "<name>"` in [`[env]`](scene-format.md#env-light-weather-look) |

`--size` says how large the pictures are: `1k` loads quickly and is enough for small things, `2k` is the default, `4k` is for what stands right before the camera. If a thing does not come in that size, the next smaller one is taken. `--name` gives it another name. `--dry` only says what would be loaded, from whom and how many bytes.

Nothing of yours is written over. If a file or a material with that name is there already, the command says so and proposes another name. Adding the same thing again loads it only if it has changed or if you ask for another size. What you wrote into its material stays.

A sky brings its light along, but the sun of the scene still shines from where `sun_angle` and `sun_height` put it. Turn the picture with `sky_turn` until both fit.

## Who made it

`assets.toml` in the folder of the game says for each thing where it is from. Keep it in your version control. It is not part of the finished game.

```toml
[model.armchair_01]
id = "ArmChair_01"
title = "Arm Chair 01"
by = ["Kirill Sannikov"]
source = "Poly Haven"
page = "https://polyhaven.com/a/ArmChair_01"
licence = "CC0 1.0"
size = "2k"
```

`skald assets list` shows all of it, for the credits of your game for example.

## What goes over the network

Skald asks Poly Haven only when you search or add something, in the editor also only then. A game never does. It sends the name of the thing and that it is Skald, and nothing about you or your game. The list of everything there is loaded at most twice a day, and your words are looked for on your own computer. Without a connection the last list is used.

Each file is checked against the size and the checksum of the list, and what does not fit is thrown away. More than 500 MB at once are refused. The list and the small pictures lie outside of your game, in the folder `assets` beside the [loaded packages](packages.md#where-packages-are), and you may delete it at any time.

## When something is wrong

| Message | What helps |
|---|---|
| `nothing has all of these words` | Fewer or other words. The names are English |
| `… is already there and is something else` | `--name` with another name |
| `it was loaded, but the import failed` | The reason stands behind it. [Models from other programs](importing.md#when-something-is-wrong) explains the messages |
| `… is not the file that the list describes` | Something on the way changed the file. Try again |

## See also

- [Models in stock](models.md) and [Materials](materials.md): made from rules, without a download
- [Models from other programs](importing.md): your own files and those from shops
- [Packages](packages.md): whole systems, with scripts
