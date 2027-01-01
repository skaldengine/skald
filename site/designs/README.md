# Drafts of the landing page

Three designs to choose from. They are not part of the website: `scripts/site.py` does not build them.

```sh
python scripts/site.py && python scripts/site_designs.py    # site/dist/designs/a, b, c
```

| | Idea | The documentation later |
|---|---|---|
| `a` Cinema | Dark. Pictures from edge to edge, titles like a film poster (League Gothic), code as subtitles, features as closing credits | Dark pages in Archivo, only the title of a page in League Gothic, one wide picture at the top where a guide has one |
| `b` The line | Light. Text on the left, the game on the right, orange marks the values. Choose the weather and the valley changes, without a script | Two columns on wide screens: text and its picture. Titles and code in Martian Mono, changed lines of an example marked orange |
| `c` The wall | Colour. Pictures and blocks of colour without gaps, wide letters (Anybody), colours out of the pictures | Calm white pages, each chapter of the navigation has one of the colours for its title block, titles in Anybody |

The films are not in the repository: unpack `site-films.zip` of the release `v0.0.1` into `docs/media/films`.
The evening and the storm in `b` are reference pictures of the engine, `tests/lab/pictures/sky_dusk.png` and `sky_storm.png`.
