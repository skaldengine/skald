//! Welche Textdateien es gibt: Ordner, Zeichen, und wo die Anleitung ihre Tabellen erklärt.
//! Ein neuer Ordner braucht hier eine Zeile. Fehlt sie, zeigt der Bereich trotzdem jeden Schlüssel, der dasteht.
use super::{figure, tiles, world};
use crate::theme::icons;

/// Eine Tabelle, die in der Datei stehen darf
pub struct Part {
    /// Wie im Text: `` für die Schlüssel oben, `[weapon]`, `[bus.*]`, `[[goal]]`
    pub shape: &'static str,
    /// Seite und Tabelle der Anleitung: `sound#bus.<name>`. `env`: dieselben Felder wie die Umgebung
    pub at: &'static str,
}
pub(super) const fn part(shape: &'static str, at: &'static str) -> Part {
    Part { shape, at }
}
pub struct Kind {
    /// `characters/` oder eine einzelne Datei
    pub at: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    /// Stelle in der Anleitung
    pub page: &'static str,
    pub parts: &'static [Part],
    /// Bereich, der diese Dateien besser zeigt als eine Liste von Feldern
    pub own: Option<&'static str>,
}
const GAME: Kind =
    Kind { at: "", title: "Game", icon: icons::GAME_CONTROLLER, page: "scene-format", parts: &[], own: None };

pub const KINDS: &[Kind] = &[
    Kind {
        at: "game.toml",
        parts: &[part("", "scene-format#game.toml"), part("[save]", "saving#save"), part("[build]", "shipping#build")],
        ..GAME
    },
    Kind {
        at: "settings.toml",
        page: "settings",
        parts: &[part("[defaults]", ""), part("[[group]]", ""), part("[[option]]", "settings#option")],
        ..GAME
    },
    Kind {
        at: "input.toml",
        page: "settings",
        parts: &[part("[look]", ""), part("[[group]]", ""), part("[[action]]", "settings#action")],
        ..GAME
    },
    Kind {
        at: "ui.toml",
        page: "ui",
        parts: &[
            part("[style.*]", "ui#style.<name>"),
            part("[font.*]", "texts#font.<name>"),
            part("[icon]", ""),
            part("[key]", ""),
        ],
        ..GAME
    },
    Kind { at: "items.toml", page: "quests", parts: &[part("[*]", "quests#items.toml")], ..GAME },
    Kind { at: "people.toml", page: "residents", parts: &[part("[deed.*]", "residents#deed.<name>")], ..GAME },
    Kind { at: "skills.toml", page: "quests", parts: &[part("[*]", "quests#skills.toml")], ..GAME },
    Kind {
        at: "playtest.toml",
        page: "playtest",
        parts: &[
            part("", ""),
            part("[probe]", ""),
            part("[[goal]]", "playtest#goal"),
            part("[limits]", "playtest#limits"),
            part("[[known]]", ""),
        ],
        ..GAME
    },
    Kind { at: "pictures.toml", page: "testing", parts: &[part("[[picture]]", "scene-format#pictures.toml")], ..GAME },
    Kind {
        at: "net.toml",
        page: "networking",
        parts: &[
            part("", "networking#net.toml"),
            part("[thing.*]", "networking#thing.<name>"),
            part("[state]", ""),
            part("[voice]", "networking#voice"),
            part("[world]", "networking#world"),
            part("[message.*]", "networking#message.<name>"),
        ],
        ..GAME
    },
    Kind { at: "facts.toml", page: "quests", own: Some("story"), ..GAME },
    Kind {
        at: "characters/",
        title: "Characters",
        icon: icons::PERSON_SIMPLE_RUN,
        page: "scene-format",
        parts: &[
            part("", "scene-format#characters"),
            part("[weapon]", "scene-format#weapon"),
            part("[spring.*]", "scene-format#spring.<name>"),
            part("[beast]", "beasts#beast"),
            part("[beast.seat]", "beasts#beast.seat"),
            part("[beast.wings]", "beasts#beast.wings"),
            part("[seat]", "beasts#beast.seat"),
        ],
        own: None,
    },
    Kind {
        at: "minds/",
        title: "Minds",
        icon: icons::ROBOT,
        page: "ai",
        parts: &[
            part("", "ai#minds/<name>.toml"),
            part("[senses]", "ai#senses"),
            part("[tactics]", "ai#tactics"),
            part("[clips]", "ai#clips"),
            part("[tell]", "bosses#tell"),
            part("[down]", "companions#down"),
            part("[data]", ""),
            part("[ties]", ""),
            part("[bow]", ""),
            part("[lines]", ""),
            part("[[attacks]]", ""),
            part("[[pattern]]", "bosses#pattern"),
            part("[[phase]]", "bosses#phase"),
            part("[[react]]", "bosses#react"),
            part("[[do]]", "ai#do"),
        ],
        own: None,
    },
    Kind {
        at: "moods/",
        title: "Moods",
        icon: icons::SUN_HORIZON,
        page: "picture",
        parts: &[
            part("", "env"),
            part("[grade]", "env"),
            part("[meter]", "env"),
            part("[regions]", "env"),
            part("[glare]", "env"),
        ],
        own: None,
    },
    Kind {
        at: "faces/",
        title: "Faces",
        icon: icons::SMILEY,
        page: "faces",
        parts: &[
            part("[expressions.*]", "faces#expressions.<name>"),
            part("[life]", "faces#life"),
            part("[eyes]", "faces#eyes"),
            part("[speech]", ""),
            part("[shapes]", ""),
        ],
        own: None,
    },
    Kind {
        at: "quests/",
        title: "Quests",
        icon: icons::FLAG,
        page: "quests",
        parts: &[part("", "quests#quests/<id>.toml"), part("[[step]]", "quests#step")],
        own: Some("story"),
    },
    Kind {
        at: "codex/",
        title: "Codex",
        icon: icons::BOOK_OPEN,
        page: "quests",
        parts: &[part("", "quests#codex/<id>.toml")],
        own: None,
    },
    Kind {
        at: "dialogue/",
        title: "Who speaks",
        icon: icons::CHATS,
        page: "dialogue",
        parts: &[part("[*]", "dialogue#cast.toml")],
        own: None,
    },
    SOUND,
    Kind { at: "sound/", ..SOUND },
    Kind {
        at: "music/",
        title: "Music",
        icon: icons::MUSIC_NOTES,
        page: "sound",
        parts: &[part("", "sound#music"), part("[part.*]", ""), part("[sting.*]", "")],
        own: Some("sound"),
    },
    Kind {
        at: "cutscenes/",
        title: "Cutscenes",
        icon: icons::FILM_SLATE,
        page: "cutscenes",
        own: Some("sequence"),
        ..GAME
    },
    Kind { at: "anims/", title: "Animations", icon: icons::FILM_STRIP, page: "animation", own: Some("clips"), ..GAME },
    Kind { at: "moves/", title: "Moves", icon: icons::GRAPH, page: "motion", own: Some("moves"), ..GAME },
    Kind {
        at: "effects/",
        title: "Effects",
        icon: icons::SPARKLE,
        page: "effects",
        parts: &[
            part("", "effects#write one"),
            part("[[emitter]]", "effects#emitter"),
            part("[[volume]]", "effects#volume"),
            part("[flow]", "effects#flow"),
            part("[push]", "effects#push"),
            part("[light]", "effects#light"),
            part("[sound]", "effects#sound"),
        ],
        own: Some("effects"),
    },
    MATERIAL,
    Kind { at: "materials/", ..MATERIAL },
    world::LAND,
    world::BIOME,
    world::TRACK,
    world::FLAT,
    figure::FIGURE,
    tiles::TILES,
    Kind { at: "texts/", title: "Translations", icon: icons::TRANSLATE, page: "texts", ..GAME },
];
const MATERIAL: Kind = Kind {
    at: "materials.toml",
    title: "Materials",
    icon: icons::CIRCLE_HALF,
    page: "materials",
    parts: &[],
    own: Some("material"),
};
const SOUND: Kind = Kind {
    at: "sound.toml",
    title: "Sound",
    icon: icons::SPEAKER_HIGH,
    page: "sound",
    parts: &[
        part("[master]", "sound#master"),
        part("[bus.*]", "sound#bus.<name>"),
        part("[snapshot.*]", ""),
        part("[surface.*]", "sound#surfaces"),
        part("[sound.*]", "sound#sound.<name>"),
    ],
    own: Some("sound"),
};
/// Ordner mit eigenen Zahlen eines Spiels
const OTHER: Kind =
    Kind { at: "", title: "", icon: icons::SLIDERS_HORIZONTAL, page: "getting-started", parts: &[], own: None };

pub fn of(file: &str) -> &'static Kind {
    let fits = |k: &&Kind| if k.at.ends_with('/') { file.starts_with(k.at) } else { file == k.at };
    KINDS.iter().find(fits).unwrap_or(&OTHER)
}
/// Überschrift in der Liste der Dateien
pub fn title(file: &str) -> String {
    let k = of(file);
    match file.split_once('/') {
        _ if !k.title.is_empty() => k.title.into(),
        Some((dir, _)) => crate::inspector::names::plain(dir),
        None => "Game".into(),
    }
}
impl Kind {
    /// Die Tabelle mit diesem Namen. `list`: Sie steht in doppelten Klammern
    pub fn part(&self, key: &str) -> Option<&'static Part> {
        let parts: &'static [Part] = KINDS.iter().find(|k| k.at == self.at).map_or(&[], |k| k.parts);
        let name = |p: &Part| p.shape.trim_matches(['[', ']']);
        parts.iter().find(|p| name(p) == key).or_else(|| {
            parts.iter().filter(|p| !p.shape.is_empty()).find(|p| {
                name(p).strip_suffix('*').is_some_and(|a| key.len() > a.len() && key.starts_with(a) && !key.is_empty())
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_table_is_in_the_manual() {
        for k in KINDS {
            for p in k.parts.iter().filter(|p| !p.at.is_empty() && p.at != "env") {
                assert!(!super::super::words::table(p.at).is_empty(), "{}: {} is not in the manual", k.at, p.at);
            }
        }
    }
    #[test]
    fn tables_are_found_by_their_name() {
        let at = |f: &str, key: &str| of(f).part(key).map_or("none", |p| p.at);
        assert_eq!(at("sound/a.toml", "bus.music"), "sound#bus.<name>");
        assert_eq!(at("sound/a.toml", "sound.step"), "sound#sound.<name>");
        assert_eq!(at("items.toml", "bread"), "quests#items.toml");
        assert_eq!(at("items.toml", ""), "none");
        assert_eq!(at("characters/a.toml", ""), "scene-format#characters");
        assert_eq!(at("numbers/a.toml", "x"), "none");
        assert_eq!((at("lands/a/b.toml", "volume"), at("scenes/a.toml", "")), ("land#volumes", "none"));
        assert_eq!((title("werte/a.toml"), title("game.toml")), ("Werte".into(), "Game".into()));
    }
}
