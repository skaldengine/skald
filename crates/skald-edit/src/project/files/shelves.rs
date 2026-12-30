use super::super::Named;
use crate::text::Word;

pub struct Shelf {
    pub dir: &'static str,
    pub title: &'static str,
    pub ends: &'static [&'static str],
    pub nested: bool,
    pub(super) named: Option<Named>,
    pub(super) with_end: bool,
    pub(super) library: bool,
    pub(super) beside: bool,
    pub(super) asset: &'static str,
    pub(super) keys: &'static [&'static str],
    pub(super) calls: &'static [(&'static str, usize)],
}
const PLAIN: Shelf = Shelf {
    dir: "",
    title: "",
    ends: &[".toml"],
    nested: false,
    named: None,
    with_end: false,
    library: false,
    beside: false,
    asset: "",
    keys: &[],
    calls: &[],
};

pub static SHELVES: &[Shelf] = &[
    Shelf { dir: "scenes", title: "scene", named: Some(Named::Scene), ..PLAIN },
    Shelf { dir: "scripts", title: "script", ends: &[".luau"], nested: true, named: Some(Named::Script), ..PLAIN },
    Shelf { dir: "prefabs", title: "prefab", nested: true, named: Some(Named::Prefab), asset: "prefab", ..PLAIN },
    Shelf { dir: "materials", title: "file of materials", nested: true, ..PLAIN },
    Shelf {
        dir: "models",
        title: "model",
        ends: &[".skraw", ".glb"],
        nested: true,
        asset: "model",
        keys: &["model", "models", "model.name", "stand_in", "preload"],
        calls: &[("world:copies", 0), ("model", 0)],
        ..PLAIN
    },
    Shelf {
        dir: "textures",
        title: "texture",
        ends: &["_base.png", "_norm.png", "_orm.png", "_height.png", "_mask.png", "_alpha.png"],
        keys: &["materials/|set", "materials.toml|set", "lands/|material.set"],
        ..PLAIN
    },
    Shelf {
        dir: "sounds",
        title: "sound",
        ends: &[".wav", ".ogg", ".opus", ".flac", ".mp3"],
        asset: "sound",
        keys: &["sound", "sounds", "sounds.*"],
        calls: &[("sound", 0), ("audio:play", 0), ("audio:loop", 1), ("play_music", 0)],
        ..PLAIN
    },
    Shelf { dir: "skies", title: "sky", ends: &[".hdr"], keys: &["sky_image"], ..PLAIN },
    Shelf {
        dir: "lights",
        title: "picture of a lamp",
        ends: &[".png", ".ies"],
        keys: &["light.texture", "scenes/|texture", "prefabs/|texture"],
        ..PLAIN
    },
    Shelf {
        dir: "sprites",
        title: "sprite",
        ends: &["_n.png", "_g.png", ".png", ".toml", ".aseprite", ".ase"],
        nested: true,
        beside: true,
        keys: &["sprite", "sprite.image"],
        ..PLAIN
    },
    Shelf {
        dir: "tiles",
        title: "tile set",
        ends: &["_n.png", "_g.png", ".png", ".toml", ".aseprite", ".ase"],
        nested: true,
        beside: true,
        keys: &["map.tiles", "tiles"],
        ..PLAIN
    },
    Shelf {
        dir: "ui",
        title: "picture",
        ends: &[".png", ".jpg"],
        keys: &["icon", "picture"],
        calls: &[(":image", 0), (":picture", 0)],
        ..PLAIN
    },
    Shelf {
        dir: "fonts",
        title: "font",
        ends: &[".ttf", ".otf", ".ttc", ".woff2"],
        with_end: true,
        keys: &["files"],
        ..PLAIN
    },
    Shelf { dir: "luts", title: "colour table", ends: &[".cube"], keys: &["lut"], ..PLAIN },
    Shelf { dir: "volumes", title: "volume", ends: &[".vol"], keys: &["volume"], ..PLAIN },
    Shelf {
        dir: "motions",
        title: "library of motions",
        ends: &[".skmo"],
        library: true,
        keys: &["motion", "motions"],
        ..PLAIN
    },
    Shelf {
        dir: "shaders",
        title: "shader",
        ends: &[".slang"],
        keys: &["shader", "special", "sprite.effect"],
        calls: &[(":shader", 0)],
        ..PLAIN
    },
    Shelf {
        dir: "characters",
        title: "character",
        asset: "character",
        keys: &["character", "character.name", "preload", "balance/|characters"],
        calls: &[("character", 0)],
        ..PLAIN
    },
    Shelf {
        dir: "effects",
        title: "effect",
        asset: "effect",
        keys: &["effect.name"],
        calls: &[("fx:play", 0), ("effect", 0)],
        ..PLAIN
    },
    Shelf {
        dir: "anims",
        title: "set of animations",
        asset: "anim",
        keys: &["characters/|anims"],
        calls: &[("anim", 0)],
        ..PLAIN
    },
    Shelf { dir: "faces", title: "face", keys: &["characters/|face"], ..PLAIN },
    Shelf { dir: "moves", title: "set of moves", keys: &["characters/|moves"], ..PLAIN },
    Shelf { dir: "minds", title: "mind", keys: &["mind", "mind.is", "minds/|like"], ..PLAIN },
    Shelf { dir: "moods", title: "mood", keys: &["mood"], calls: &[("world:mood", 0)], ..PLAIN },
    Shelf { dir: "lands", title: "land", keys: &["scenes/|land", "tracks/|land"], ..PLAIN },
    Shelf { dir: "biomes", title: "biome", keys: &["biome.file"], ..PLAIN },
    Shelf { dir: "tracks", title: "track", keys: &["scenes/|track"], ..PLAIN },
    Shelf { dir: "cars", title: "car", keys: &["car", "scenes/|car.name", "prefabs/|car.name", "preload"], ..PLAIN },
    Shelf { dir: "rides", title: "ride", keys: &["car", "scenes/|car.name", "prefabs/|car.name"], ..PLAIN },
    Shelf { dir: "sims", title: "simulation", keys: &["scenes/|sim"], ..PLAIN },
    Shelf {
        dir: "dialogue",
        title: "conversation",
        ends: &[".talk"],
        calls: &[("dialogue.start", 0), ("dialogue.play", 0)],
        ..PLAIN
    },
    Shelf { dir: "cutscenes", title: "cutscene", calls: &[("story.play", 0)], ..PLAIN },
    Shelf { dir: "quests", title: "quest", calls: &[("story.quest", 0)], ..PLAIN },
    Shelf { dir: "music", title: "piece of music", calls: &[("music:play", 0), ("music:sting", 0)], ..PLAIN },
    Shelf { dir: "weapons", title: "weapon", keys: &["matches/|weapons", "balance/|weapons"], ..PLAIN },
    Shelf { dir: "abilities", title: "ability", keys: &["abilities"], ..PLAIN },
    Shelf { dir: "matches", title: "match", keys: &["balance/|match", "matches/|like"], ..PLAIN },
    Shelf { dir: "breakables", title: "thing that breaks", ..PLAIN },
    Shelf { dir: "fabrics", title: "fabric", ..PLAIN },
    Shelf { dir: "liveries", title: "livery", ..PLAIN },
    Shelf { dir: "championships", title: "championship", ..PLAIN },
    Shelf { dir: "pairs", title: "pair of moves", ..PLAIN },
    Shelf { dir: "tyres", title: "tyre", ..PLAIN },
    Shelf { dir: "sound", title: "file of rules for sounds", ..PLAIN },
    Shelf { dir: "maps", title: "map", ..PLAIN },
    Shelf { dir: "balance", title: "comparison", ..PLAIN },
    Shelf { dir: "codex", title: "page of the codex", ..PLAIN },
    Shelf { dir: "bots", title: "bot", ends: &[".luau"], ..PLAIN },
];

impl Shelf {
    pub fn named(dir: &str) -> Option<&'static Self> {
        SHELVES.iter().find(|s| s.dir == dir)
    }
    pub fn of(file: &str) -> Option<&'static Self> {
        let (dir, rest) = file.split_once('/')?;
        let shelf = Self::named(dir)?;
        (shelf.nested || !rest.contains('/')).then_some(shelf)
    }
    pub fn split<'f>(&self, file: &'f str, there: impl Fn(&str) -> bool) -> Option<(&'f str, &'f str)> {
        let rest = file.strip_prefix(self.dir)?.strip_prefix('/')?;
        let fits = |end: &&&str| rest.len() > end.len() && rest.to_ascii_lowercase().ends_with(**end);
        let mut ends: Vec<&&str> = self.ends.iter().filter(fits).collect();
        ends.sort_by_key(|e| std::cmp::Reverse(e.len()));
        let has_main = |stem: &str| {
            let main = self.ends.iter().filter(|e| e.starts_with('.'));
            main.into_iter().any(|e| there(&format!("{}/{stem}{e}", self.dir)))
        };
        let side = |end: &str| end.starts_with('_') && self.beside;
        let end = ends.into_iter().find(|e| !side(e) || has_main(&rest[..rest.len() - e.len()]))?;
        Some(rest.split_at(rest.len() - end.len()))
    }
    pub(super) fn word(&self, name: &str, end: &str) -> String {
        if self.with_end { format!("{name}{end}") } else { name.into() }
    }
    pub(super) fn is_meant(&self, file: &str, word: &Word) -> bool {
        let tail = |t: &str| t.rsplit([':', '.']).next().unwrap_or_default().to_string();
        let mut up = word.path.iter().rev();
        let last = up.next().map_or("", String::as_str);
        let (own, above) = (tail(last), tail(up.next().map_or("", String::as_str)));
        let call = |(name, nth): &(&str, usize)| {
            word.nth == *nth && (last == *name || name.starts_with(':') && last.ends_with(name))
        };
        let key = |key: &&str| {
            let (at, key) = key.split_once('|').unwrap_or(("", key));
            let fits = match key.split_once('.') {
                Some((a, "*")) => a == above,
                Some((a, k)) => a == above && k == own,
                None => key == own,
            };
            fits && file.starts_with(at)
        };
        self.calls.iter().any(call) || self.keys.iter().any(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::words;
    #[test]
    fn a_file_has_a_shelf_and_a_name() {
        let split = |file: &'static str| {
            let there = |f: &str| f == "sprites/cave/city.png";
            Shelf::of(file).and_then(|s| Some((s.title, s.split(file, there)?)))
        };
        assert_eq!(split("models/rock.skraw"), Some(("model", ("rock", ".skraw"))));
        assert_eq!(split("textures/wall_norm.png"), Some(("texture", ("wall", "_norm.png"))));
        assert_eq!(split("sprites/cave/city_n.png"), Some(("sprite", ("cave/city", "_n.png"))));
        assert_eq!(split("sprites/cave/far_n.png"), Some(("sprite", ("cave/far_n", ".png"))));
        assert_eq!(split("prefabs/yard/cart.toml"), Some(("prefab", ("yard/cart", ".toml"))));
        assert_eq!(split("models/old/rock.skraw"), Some(("model", ("old/rock", ".skraw"))));
        assert_eq!(split("textures/old/wall_norm.png"), None);
        assert_eq!(split("models/rock.blend"), None);
        assert_eq!(split("notes.txt"), None);
    }
    #[test]
    fn keys_and_calls_say_what_a_name_means() {
        let meant = |dir: &str, file: &str, text: &str| {
            let all = words(file, text, "wind").unwrap();
            all.iter().filter(|w| w.text == "wind" && Shelf::named(dir).unwrap().is_meant(file, w)).count()
        };
        assert_eq!(meant("sounds", "scenes/a.toml", "[[emitter]]\nname = \"wind\"\nsound = \"wind\"\n"), 1);
        assert_eq!(meant("sounds", "scenes/a.toml", "[weather.sounds]\nrain = \"wind\"\n"), 1);
        assert_eq!(meant("sounds", "scripts/a.luau", "audio:loop(\"wind\", \"wind\", 1)"), 1);
        assert_eq!(meant("ui", "scripts/a.luau", "g:image(\"wind\", 1, 2)"), 1);
        assert_eq!(meant("textures", "materials/a.toml", "[wind.a]\nset = \"wind\"\n"), 1);
        assert_eq!(meant("textures", "scenes/a.toml", "[a]\nset = \"wind\"\n"), 0);
        let object = "[[object]]\nname = \"wind\"\nmodel = { name = \"wind\", paint = { a = \"b\" } }\n\
                      set.\"seat\".model.name = \"wind\"\nset.\"flag\".model = \"wind\"\n";
        assert_eq!(meant("models", "scenes/a.toml", object), 3);
        assert_eq!(meant("lands", "scripts/a.luau", "x = { land = \"wind\" }"), 0);
    }
    #[test]
    fn every_folder_is_there_once() {
        let mut all: Vec<&str> = SHELVES.iter().map(|s| s.dir).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), SHELVES.len());
    }
}
