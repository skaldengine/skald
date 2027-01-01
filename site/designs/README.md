# Draft of the landing page

Second round. The first three drafts (cinema, the line, the wall) are in the history, commit 757d4268f. The draft is not part of the website: `scripts/site.py` does not build it.

```sh
python scripts/site.py && python scripts/site_designs.py
```

This writes `site/dist/designs/2/` and one page of the documentation in the same look, `site/dist/docs/draft-2.html`.
The films are not in the repository: unpack `site-films.zip` of the release `v0.0.1` into `docs/media/films`.

## What it takes from other tools

| Page | What | Why |
|---|---|---|
| SQLite | One sentence that says what it is. Version and date beside the download. Blue, underlined links | You know in ten seconds whether it is for you and whether it is alive |
| LÖVE | A list of the real files, by system. Two columns of text where there is only text. Links in the footer by topic | Who needs the other file finds it without a second page |
| Godot, Krita | News with a date. The name of the game or the painter below its picture | A picture with a name is a fact, one without is decoration |
| Blockbench | The whole window of the program, large | Nothing explains an editor better |
| Aseprite | Titles of 24 to 28 pixels, text of 16, many small pictures with a name | More to see on one screen, and nothing has to shout |

Not taken: rows of icons with a sentence each (Defold), darkened pictures with text on them (Godot, Blockbench).
Bevy gave nothing that the others do not have, and Blender showed only its check for robots.

## Before it goes online

- Versions, dates and sizes in `2/index.html` are written by hand. A release has to change them, as `newest_setup()` does for the Hub.
- The page of today still has the example with the weather. It goes when this draft takes its place.

The pictures of Klamm, Winterwacht and Weltenflug come from the repositories of these games, those of the starter games from `docs/media/kinds`.
