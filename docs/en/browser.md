# A game in the browser

A 2D game can also be played on a web page: whoever opens the address plays, without a download. This is new and still a trial. 3D games do not run in a browser yet.

```sh
skald play --web      # try it on this computer
skald build --web     # the finished page
```

## Trying it

`skald play --web` packs the game, serves it at an address that only this computer can reach, such as `http://127.0.0.1:8470/`, and opens the browser there. When you change a file of the game, load the page again: it is packed anew, and an error of a scene stands on the page. Ctrl+C ends it.

It needs no graphics card for the packing, only for the playing.

## The finished page

`skald build --web` runs `check` and writes two things:

| | |
|---|---|
| `dist/<title> web/` | The folder for your own server |
| `dist/<title> web.zip` | The same as one file, for places such as itch.io, with `index.html` at the top |

Any server that hands out files will do. It needs no special headers, no program of its own and no database. The page fetches only files from its own folder and sends nothing anywhere.

| File | |
|---|---|
| `index.html` | The page. It names all others, so it is the only one whose content changes under the same name |
| `player-….` | The engine for browsers, the same for every game |
| `game-….json` | The list of the packs with their sizes and checksums |
| `packs/` | The game. `base` holds the start scene and what several scenes share, every other scene with models of its own gets a file. None is larger than 20 MB |
| `cover-….` | The picture behind the button *Play* |
| `skald.pack` | For the next build only. It is not in the zip file |

A part of the content is in the name of every file. So a browser never mixes an old version with a new one, however long it keeps files. Copy the new files over the old ones, `index.html` last.

At the end the command says how much a browser loads up to the first picture, how much of that is the engine, and how much all packs of the game have together. With packs above 200 MB it warns, above 1 GB it refuses. The other scenes are loaded while the game already runs.

```toml
# game.toml
[build.web]
about = "Bring three crystals to the stone circle"
picture = "art/cover.png"
download = "https://example.com/my-game"
```

| Key of `[build.web]` | Default | Meaning |
|---|---|---|
| `about` | – | One sentence under the title, also for search engines |
| `picture` | `cover.png`, `cover.jpg` or `cover.webp` in the folder of the game, if there is one | Picture behind the button. `skald shot -o cover.png` makes one |
| `download` | – | Address for people whose browser cannot show the game. It has to begin with `https://` |

`leave_out` of [`[build]`](shipping.md#ways-to-split) counts here too. `split`, `max_size` and `textures` do not.

## What a player needs

A browser with WebGPU, such as a current Chrome or Edge on a computer. Who has none reads that on the page, with the address of `download`.

## What does not work

| | |
|---|---|
| 3D scenes | `skald build --web` names them and stops |
| Shaders of the game | What wears one is a plain picture. The command names them |
| Playing together | A game with a `net.toml` is played alone |
| Phones | There are no buttons for fingers |

## Messages

| Message | |
|---|---|
| `The player for browsers is not here, … is missing` | Skald was not unpacked completely. With Skald [built from its sources](getting-started.md#build-from-source): run `tests/web/draw.sh`, then `python scripts/web/player.py` |
| `Only 2D games run in a browser so far, and these scenes are 3D: …` | A scene is 2D when it has a [`[canvas]`](2d.md). `leave_out` keeps a scene out that is not needed |
| `The page would have … files, and itch.io takes 1000` | Every scene with models of its own is a file. Put small ones together |
| `[build.web] picture: … is missing` | The path begins in the folder of the game |
