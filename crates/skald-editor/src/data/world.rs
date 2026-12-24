//! Dateien, aus denen eine Szene neben ihrer eigenen besteht: Landschaft, Bewuchs, Strecke. Und 2D-Szenen.
use super::kinds::{Kind, part};
use crate::theme::icons;

pub const LAND: Kind = Kind {
    at: "lands/",
    title: "Lands",
    icon: icons::MOUNTAINS,
    page: "land",
    parts: &[
        part("", "land#the land file"),
        part("[[layer]]", "land#layers"),
        part("[[spline]]", "land#splines"),
        part("[[volume]]", "land#volumes"),
        part("[[ground]]", "land#ground"),
        part("[[biome]]", "land#biome"),
        part("[[region]]", "land#regions"),
    ],
    own: None,
};
pub const BIOME: Kind = Kind {
    at: "biomes/",
    title: "Biomes",
    icon: icons::PLANT,
    page: "land",
    parts: &[part("[[plant]]", "land#plant"), part("[[grass]]", "land#grass")],
    own: None,
};
pub const TRACK: Kind = Kind {
    at: "tracks/",
    title: "Tracks",
    icon: icons::FLAG_CHECKERED,
    page: "racing",
    parts: &[
        part("", "racing#tracks/<name>.toml"),
        part("[grid]", "racing#grid"),
        part("[lines]", "racing#lines"),
        part("[materials]", ""),
        part("[[kerb]]", "racing#kerb"),
        part("[[wall]]", "racing#wall"),
        part("[[patch]]", "racing#patch"),
    ],
    own: None,
};
/// Szenen haben eigene Bereiche. Hier steht nur, was der Inspektor nicht aus den Typen der Engine kennt
pub const FLAT: Kind = Kind {
    at: "scenes/",
    title: "Scenes",
    icon: icons::FILM_SLATE,
    page: "2d",
    parts: &[
        part("[canvas]", "2d#canvas"),
        part("[[layer]]", "2d#layer"),
        part("[[map]]", "2d#map"),
        part("[[pool]]", "2d#pool"),
        part("[[air]]", "2d#air"),
        part("[[link]]", "2d#link"),
    ],
    own: None,
};
