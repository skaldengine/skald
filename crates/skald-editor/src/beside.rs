//! Was eine Szene neben ihren eigenen Dateien braucht: ihre Landschaft und ihre Strecke. Der Editor öffnet sie mit ihr,
//! zeigt sie im Szenenbaum und ändert sie genauso. Hier steht auch, wie ihre Tabellen heißen und aussehen.
use crate::{docs::Docs, theme::icons};
use skald_edit::{Info, Item, Kind, Project, Value};

/// Womit die Wurzel der Szene sie nennt, und ihr Ordner
const KINDS: [(&str, &str); 2] = [("land", "lands"), ("track", "tracks")];

impl Docs {
    /// Hauptdatei der Landschaft oder der Strecke dieser Szene, `None`: Sie hat keine, oder ein Prefab ist offen
    pub fn beside(&self, key: &str) -> Option<String> {
        if self.inside.is_some() { None } else { self.near(key) }
    }
    fn near(&self, key: &str) -> Option<String> {
        let dir = KINDS.iter().find(|k| k.0 == key)?.1;
        let root = self.p.root(&self.main())?;
        let name = self.p.get(root, key)?.as_str().filter(|n| !n.is_empty())?.to_string();
        Some(format!("{dir}/{name}.toml"))
    }
    /// Alle geöffneten Dateien daneben, die Hauptdatei jeweils zuerst
    pub fn beside_files(&self, key: &str) -> Vec<String> {
        let Some(main) = self.beside(key) else { return vec![] };
        let dir = format!("{}/", main.trim_end_matches(".toml"));
        let rest: Vec<String> = self.p.files().filter(|f| f.starts_with(&dir)).map(String::from).collect();
        let main = self.p.root(&main).map(|_| main);
        main.into_iter().chain(rest).collect()
    }
    /// Neue Namen in der Szene: ihre Dateien öffnen. Fehlt eine, meldet das die Engine
    pub(crate) fn open_beside(&mut self) {
        let now = KINDS.map(|k| self.near(k.0).unwrap_or_default());
        if now == self.near {
            return;
        }
        for main in now.iter().filter(|m| !m.is_empty()) {
            let all = self.p.open(main).and_then(|_| self.p.open_folder(main.trim_end_matches(".toml")));
            if let Err(e) = all {
                log::warn!("{e:#}");
            }
        }
        self.near = now;
    }
    /// Ihre Tabellen. Teildateien haben oben keine Schlüssel
    pub(crate) fn list_beside(&self) -> Vec<Info> {
        let files = KINDS.iter().flat_map(|k| self.beside_files(k.0));
        let part = |i: &Info| i.kind == Kind::Root && i.file.matches('/').count() > 1;
        files.flat_map(|f| self.p.list(&f)).filter(|i| !part(i)).collect()
    }
}
/// Gehört diese Tabelle zu einer Landschaft oder Strecke?
pub fn is(i: &Info) -> bool {
    land(i) || track(i)
}
pub fn land(i: &Info) -> bool {
    i.file.starts_with("lands/")
}
pub fn track(i: &Info) -> bool {
    i.file.starts_with("tracks/")
}
/// Tabelle einer 2D-Szene
pub fn flat(i: &Info) -> bool {
    i.kind == Kind::Table && !is(i) && ["canvas", "layer", "map", "pool", "air", "link"].contains(&i.key.as_str())
}
/// Ordner im Szenenbaum. Lange Listen stehen in einem eigenen, der anfangs zu ist, siehe [`late`]
pub fn folder(i: &Info) -> Option<&'static str> {
    Some(match (land(i), i.key.as_str()) {
        _ if track(i) => "Track",
        (true, "layer") => "Land/Layers",
        (true, "spline") => "Land/Lines",
        (true, "volume") => "Land/Caves and rocks",
        (true, "ground") => "Land/Grounds",
        (true, "biome") => "Land/Growth",
        (true, "region") => "Land/Regions",
        (true, _) => "Land",
        _ => return None,
    })
}
pub fn late(path: &str) -> bool {
    path.starts_with("Land/")
}
/// Name und Zeichen, `None`: Es ist keine Tabelle von hier
pub fn look(i: &Info, v: Option<&Value>) -> Option<(String, &'static str)> {
    let kind = v.and_then(|v| v.get("kind")).and_then(|k| k.as_str()).unwrap_or_default();
    let text = |k: &str| v.and_then(|v| v.get(k)).and_then(|t| t.as_str()).filter(|t| !t.is_empty());
    let icon = match i.key.as_str() {
        _ if !is(i) && !flat(i) => return None,
        "" if land(i) => icons::MOUNTAINS,
        "" => icons::FLAG_CHECKERED,
        "layer" if land(i) => match kind {
            "mountains" | "peak" | "hills" => icons::MOUNTAINS,
            "river" => icons::WAVES,
            "lake" => icons::SWIMMING_POOL,
            "sea_floor" => icons::ISLAND,
            "terraces" | "cliff" => icons::STAIRS,
            "strokes" => icons::PAINT_BRUSH,
            "rough" | "crags" => icons::WAVE_SAWTOOTH,
            _ => icons::STACK_SIMPLE,
        },
        "spline" => match kind {
            "road" => icons::ROAD_HORIZON,
            "path" => icons::PATH,
            "wall" => icons::WALL,
            _ => icons::LINE_SEGMENTS,
        },
        "volume" | "patch" => icons::POLYGON,
        "ground" => icons::PAINT_BUCKET,
        "biome" => icons::PLANT,
        "region" => icons::MAP_TRIFOLD,
        "grid" | "map" => icons::GRID_FOUR,
        "lines" => icons::LINE_SEGMENT,
        "kerb" => icons::PATH,
        "wall" => icons::WALL,
        "materials" => icons::CIRCLE_HALF,
        "canvas" => icons::FRAME_CORNERS,
        "layer" => icons::STACK,
        "pool" => icons::WAVES,
        "air" => icons::CLOUD_RAIN,
        "link" => icons::LINK,
        _ => icons::CIRCLE_DASHED,
    };
    let plain = crate::inspector::names::plain;
    let title: String = match i.key.as_str() {
        "" => i.file.split('/').skip(1).collect::<Vec<_>>().join("/").trim_end_matches(".toml").into(),
        "canvas" => "Canvas".into(),
        k => match text("name").or(text("file")).or(text("a")) {
            Some(n) => n.into(),
            None if kind.is_empty() => plain(k),
            None => plain(kind),
        },
    };
    Some((title, icon))
}
/// Das zweite Wort: Art oder Strecke
pub fn more(i: &Info, v: Option<&Value>) -> String {
    let of = |k: &str| v.and_then(|v| v.get(k));
    let kind = of("kind").and_then(|k| k.as_str()).unwrap_or_default();
    let off =
        of("off").and_then(|o| o.as_bool()) == Some(true) || of("visible").and_then(|o| o.as_bool()) == Some(false);
    let what: String = match i.key.as_str() {
        "" if land(i) => "land".into(),
        "" if track(i) => "track".into(),
        "kerb" | "wall" | "patch" if track(i) => {
            let n = |k: &str| of(k).map_or("0".into(), |v| v.to_string().trim_matches('"').to_string());
            format!("{} to {} m", n("from"), n("to"))
        }
        k if is(i) && ["layer", "spline", "volume"].contains(&k) && !i.name.is_empty() => kind.replace('_', " "),
        "map" if flat(i) => of("tiles").and_then(|t| t.as_str()).unwrap_or_default().into(),
        "layer" if flat(i) => "layer".into(),
        _ => String::new(),
    };
    if off { format!("{what}  off").trim().into() } else { what }
}
/// Neue Tabelle hinter der letzten ihrer Art, sonst ans Ende der Hauptdatei
pub fn add(p: &mut Project, files: &[String], key: &str, v: Value) -> anyhow::Result<Item> {
    use anyhow::Context;
    let last = files.iter().rev().find(|f| p.list(f).iter().any(|i| i.key == key));
    let file = last.or(files.first()).context("This scene has no file for it")?.clone();
    Ok(p.add_table(&file, key, true, v)?.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    #[test]
    fn a_scene_brings_its_land() {
        let dir = std::env::temp_dir().join(format!("skald_beside_{}", std::process::id()));
        for (f, t) in [
            ("scenes/a.toml", "land = \"v\"\n[[entity]]\nmodel = \"x\"\n"),
            ("lands/v.toml", "size = 512\n[[layer]]\nkind = \"hills\"\nname = \"soft\"\n"),
            ("lands/v/ways.toml", "[[spline]]\nname = \"pass\"\nkind = \"road\"\n[[volume]]\nkind = \"cave\"\n"),
        ] {
            let f = dir.join(f);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, t).unwrap();
        }
        let ws = skald_core::files::Workspace::flat(&dir);
        let mut d = Docs::new(&ws, dir.to_str().unwrap());
        d.p = Project::new(dir.clone());
        d.open("a").unwrap();
        let all = d.list();
        let names: Vec<(String, String)> = all
            .iter()
            .filter(|i| is(i))
            .map(|i| {
                let v = d.p.values(i.id);
                (look(i, v).unwrap().0, more(i, v))
            })
            .collect();
        let want = [("v", "land"), ("soft", "hills"), ("pass", "road"), ("Cave", "")];
        assert_eq!(names, want.map(|(a, b)| (a.to_string(), b.to_string())));
        assert!(all.iter().filter(|i| is(i)).all(|i| i.kind != Kind::Thing(skald_edit::ThingKind::Volume)));
        let files = d.beside_files("land");
        let i = add(&mut d.p, &files, "spline", json!({"name": "new"})).unwrap();
        assert_eq!(d.p.info(i.thing).unwrap().file, "lands/v/ways.toml");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
