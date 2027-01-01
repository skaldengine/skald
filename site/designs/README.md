# Drafts of the landing page

Third round: two directions, each only down to the editor. The draft of the second round is in `2/`, the first three are in the history, commit 757d4268f. None of them is part of the website: `scripts/site.py` does not build them.

```sh
python scripts/site.py && python scripts/site_designs.py
```

This writes `site/dist/designs/d/`, `e/` and `2/`.

## What they take from others

Only structure, sizes, spacing and motion. No text, picture, colour or brand.

| Draft | Model | What |
|---|---|---|
| `d`, dark | Linear | Headings on the left in two greys, where the second one is the sentence. The window of the program is cut by the edge of the screen. Hairlines instead of boxes |
| | Framer | The window as wide as the page. Choosing a part changes the picture beside it |
| `e`, light | Dia | The navigation is a bar that floats and gets its ground when you scroll. Large calm areas, heading of normal weight |
| | Unreal Engine | One large film with round corners, the name of what runs beside it, a button to stop it in the picture |

## What looked like a template or like 2011, and what changed

First look beside the models:

- `d`: the editor was a small picture in a column. It now runs off the right edge, and a part of it can be enlarged.
- `e`: a heavy shadow below the editor, the logo not in line with the heading, captions of two lines.
- Both, phone: the editor was too small to read. It is now cut instead of shrunk.

Second look:

- Both had the same head for every section, a large word on the left and two lines on the right. `d` now says it in one sentence, `e` puts the sentence below.
- `e`: letters too close, captions too small beside the headings, head of the editor not aligned.
- Both, 1440 by 900: the names of the kinds of games were below the edge of the screen, so nobody saw that there is a choice. In `d` the film fits the window, in `e` the names are above it.
- The change between two films went through grey. The new one now covers the old one.

Fourth round, only `e`, after the words of the user that the block on the right of the heading sits in the wrong place:

- Heading, sentence, buttons and version share one left edge with the kinds of games, the film and the sections below.
- The sentence about the film is below the film.
- The same in the middle: give `.hero` the class `middle`.
- Klamm shows the temple instead of the dragon.

## Films and pictures

The films are not in the repository. `river`, `castle`, `shoot-wide`, `flat-wide` and `town-wide` are new and not yet in `site-films.zip` of the release `v0.0.1`. The others are.

Missing:

- A recording of the editor. `d` shows a still at the top, and an old one: panels have other names today. Needed are 10 to 15 seconds of the editor of today with Klamm open, 2560 by 1440, without sound: select something, press Play, walk, stop.
- A film of Winterwacht without titles in the picture.
- The race in more than 1134 by 638, the fight in more than 1600 by 610.

## Before one of them goes online

- The version is written by hand. A release has to change it, as `newest_setup()` does for the Hub.
- The rest of the page: starter games, download table, licence, and the sentence that agents write most of the code.

The fonts are Hanken Grotesk and Host Grotesk, both under the SIL Open Font License, which lies beside them.
