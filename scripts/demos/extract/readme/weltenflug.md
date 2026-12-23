# Weltenflug

ABOUT. Nothing to play: the camera flies for 100 seconds.

COMMON

## Where the models come from

The scripts in `art/` make most of them. They need Python 3.11 or newer with `numpy`, `scipy` and `pillow`. Texts of the scripts are German.

| Script | Makes |
|---|---|
| `art/tal.py` | The valley, the frozen river, the mountains and the height map |
| `art/dorf.py`, `art/markt.py`, `art/deko.py`, `art/burg.py` | Village, market, props, castle |
| `art/pflanzen.py` | Trees and bushes |
| `art/textures.py [name …]` | Texture sets |
| `art/welt.py` | The scene: where everything stands |
| `art/trailer.py` | A trailer from films of the flight |

Some files are finished products from elsewhere, no script here makes them:

- The arena on the hill, the sword, the campfire, rocks, plants, the people and most sounds come from the game Winterwacht. `art/vorlage/` holds its scene, because `art/welt.py` builds the temple from it.
- The dragon was modelled in a separate project. `art/drache.py` only converts it.

## Licence

Code, texts and everything the scripts compute: [Apache 2.0](LICENSE).
