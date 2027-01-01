# A game in the browser

A 2D game can also be played on a web page: whoever opens the address plays, without a download. This is new and still a trial. 3D games do not run in a browser yet.

![The web page of Meadow: a pixel forest, in front of it a card with the button Play and the keys to walk, strike, roll and pause](../media/site/meadow.webp)

This is [Meadow](https://skaldengine.github.io/play/meadow/), a new game of the kind `topdown2d`. Open it to see what your players would get, or [Jumper](https://skaldengine.github.io/play/jumper/), one of the kind `platformer2d`. Both stand on the page with [all browser games](https://skaldengine.github.io/play/).

```sh
skald play --web      # try it on this computer
skald build --web     # the finished page
```

## Trying it

`skald play --web` packs the game, serves it at an address that only this computer can reach, such as `http://127.0.0.1:8470/`, and opens the browser there. When you change a file of the game, load the page again: it is packed anew, and an error of a scene stands on the page. Ctrl+C ends it.

It needs no graphics card for the packing, only for the playing.

## On a phone

On a device without a mouse the page shows a stick, buttons and a sign for the pause. You have nothing to do for that. Held upright, the picture lies on top and the buttons below it, held sideways they lie over the picture. A key that is pressed hides them, a finger on the picture brings them back.

| Finger | What the game gets |
|---|---|
| On the left side | A stick begins under the finger: `input.x`, `input.y`, and `left`, `right`, `up`, `down` |
| On a button | The action of the button, as long as the finger stays |
| On *II* | `pause`, in a menu `menu_back` |
| On the picture while the mouse pointer is shown, so in every menu | A tap is a click, a finger that moves sideways drags, in menus one that moves up or down scrolls |
| On the picture otherwise | `skip` and `menu_ok`, for cutscenes and dialogues |

Buttons go to the first six actions that the game lists in its [`input.toml`](settings.md#keys-inputtoml), in this order. The first one is the largest, right under the thumb. Give them short words with `touch`:

```toml
[[action]]
name = "attack"
keys = ["Space", "KeyJ"]
touch = "Strike"           # "" = no button
```

A game that lists none gets `jump`, `attack`, `dodge` and `use`. A game without walking says `touch = ""` for `left`, `right`, `up` and `down`, then there is no stick.

Hints from [`board.keys` and `board.press`](building-blocks.md) name these buttons, and they and the menus are larger. In a script `input.touch` is true. To see that without a phone, press F12 in Chrome and turn on the view for devices.

## Settings

The [settings of the game](settings.md) show only what does something on a page. The window, the choice of the speakers and the microphone, the gamepad and the mouse are missing there, and so is everything about 3D graphics, which no 2D game shows on a computer either. A page without a single option disappears. Keys can be changed as on a computer.

## The finished page

In the editor it is the result *A web page* in the panel [*Build*](editor.md#building-the-finished-game). `skald build --web` runs `check` and writes two things:

| | |
|---|---|
| `dist/<title> web/` | The folder for your own server |
| `dist/<title> web.zip` | The same as one file, for places such as itch.io, with `index.html` at the top |

Any server that hands out files will do. It needs no special headers, no program of its own and no database. The page fetches only files from its own folder and sends nothing anywhere.

| File | |
|---|---|
| `index.html` | The page. It names all others, so it is the only one whose content changes under the same name |
| `player-….` | The engine for browsers, the same for every game. In it `licences.txt` with the licences of everything it contains |
| `game-….json` | The list of the packs with their sizes and checksums |
| `packs/` | The game. `base` holds all texts, sounds and pictures, also `sprites/` and `tiles/` of every scene. Only models that a single later scene uses get a file of their own. None is larger than 20 MB |
| `cover-….` | The picture behind the button *Play* |
| `skald.pack` | For the next build only. It is not in the zip file |

At the bottom of the page is a small link, *Licences*. It opens the licences of the engine and of the packages in it. They ask that their texts come along, so leave the link there. Your game and what you put into it, such as a font or music of others, is not in that text.

A part of the content is in the name of every file. So a browser never mixes an old version with a new one, however long it keeps files. Copy the new files over the old ones, `index.html` last.

At the end the command says how much a browser loads up to the first picture, how much of that is the engine, and how much all packs of the game have together. With packs above 200 MB it warns, above 1 GB it refuses.

Packs of later scenes are loaded while the game already runs. Who enters such a scene too early reads *Loading …* until its pack is there. If it cannot be loaded, the game waits there, says why, and asks for the pack again every few seconds.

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

## Saved games

The browser keeps the saved games, for this page and on this computer only. Under *Play* are two buttons: *Save to a file* and *Load from a file*, for a copy, another browser or another computer. Loading a file replaces the saved games that are there.

| What happens | |
|---|---|
| The browser has no room left | The page says so while you play, with the button *Save to a file*. The game goes on and tries again by itself. What was saved before stays |
| The file does not fit in, or belongs to another game | The page says so and changes nothing |
| The game is open in a second tab | Only the first one saves, the second one says so |
| A private window | Many browsers forget everything when it is closed. Save to a file first |

## What a player needs

A browser with WebGPU, such as a current Chrome or Edge on a computer or a phone with Android. Who has none reads on the page what to do, with a button to the address of `download`, and before anything large is loaded. The same goes for a page without `https://`, for a file opened by a double click and for a page that was not uploaded completely.

| | Needs at least |
|---|---|
| Chrome and Edge on a computer | 137 |
| Chrome on Android | 137, on Android 12 or newer |
| Safari on a Mac | macOS 26 |
| iPhone and iPad, in every browser | iOS 26 or iPadOS 26. All browsers there draw with the parts of the system, so another one does not help |
| Firefox | 141 on Windows, 145 on a Mac with a processor from Apple. Not on Android |

These numbers are from the [tables of the browser makers](https://github.com/mdn/browser-compat-data), only Chrome was tried. An iPhone and an iPad have two rules of their own:

- **No full screen.** Safari on an iPhone does not offer it to games, and on an iPad a swipe ends it, so the page does not ask for it there. Who wants the bars gone puts the page on the home screen: *Share*, *Add to Home Screen*, and starts it from there. Saved games there are separate from those in Safari, *Save to a file* carries them over.
- **The switch for silence counts.** When the ring switch is off, a page makes no sound.

What was tried, and what was not:

| | |
|---|---|
| Chrome on a computer | Tested by a machine on GitHub: playing, saving, full storage, packs that come late, WebGPU turned off |
| Chrome on a phone | Only its view for phones, on a computer and with imitated fingers: stick, buttons, menus, upright and sideways. No real phone yet |
| Firefox and Safari, so also iPhones | Never tried. A version from the table above may play the game, an older one shows a sentence that says what to update. We know these sentences from Chrome without WebGPU only |
| itch.io | Never tried. `index.html` is at the top of the zip file as itch.io asks for it. A page there runs in a frame of another site, so check for yourself that your game is saved and that *Save to a file* works |

## What does not work

| | |
|---|---|
| 3D scenes | `skald build --web` names them and stops |
| Shaders of the game | What wears one is a plain picture. The command names them |
| Playing together | A game with a `net.toml` is played alone |
| Gamepads | The page does not read them yet |
| Large [films](ui.md#films) | Everything runs on one thread there, so unpacking a film takes time from the game. Nobody has tried one in a browser yet: keep it small, such as 640 × 360 at 30 pictures per second |
| Shaking a phone | `input:rumble` does nothing |

## Messages

| Message | |
|---|---|
| `The player for browsers is not here, … is missing` | Skald was not unpacked completely. With Skald [built from its sources](getting-started.md#build-from-source): run `tests/web/draw.sh`, then `python scripts/web/player.py` |
| `Only 2D games run in a browser so far, and these scenes are 3D: …` | A scene is 2D when it has a [`[canvas]`](2d.md). `leave_out` keeps a scene out that is not needed |
| `The page would have … files, and itch.io takes 1000` | Every scene with models of its own is a file. Put small ones together |
| `[build.web] picture: … is missing` | The path begins in the folder of the game |
