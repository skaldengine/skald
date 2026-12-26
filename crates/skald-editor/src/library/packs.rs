use super::index::Row;
use skald_core::assets::Assets;
use skald_packages::Package;
use std::{
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const TOP: &str = "packages";
const BESIDE: [&str; 4] = ["models", "textures", "skies", "sounds"];

#[derive(Clone, Debug, PartialEq)]
pub struct Pack {
    pub name: String,
    pub version: String,
    pub about: String,
    pub dir: PathBuf,
    pub files: Vec<Row>,
}
impl Pack {
    fn new(p: &Package) -> Self {
        let name = p.info.name.clone();
        let one = |file: PathBuf| {
            let path = label(&name, &p.dir, &file)?;
            let m = std::fs::metadata(&file).ok()?;
            let time = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
            Some(Row { path, bytes: m.len(), stamp: time.map_or(0, |t| t.as_micros() as u64) })
        };
        let files = p.walk("").into_iter().filter_map(one).collect();
        Self { version: p.info.version.to_string(), about: p.info.about.clone(), dir: p.dir.clone(), files, name }
    }
    pub fn place(&self, path: &str) -> Option<PathBuf> {
        let rest = path.strip_prefix(TOP)?.strip_prefix('/')?.strip_prefix(&self.name)?.strip_prefix('/')?;
        Some(self.dir.join(rest))
    }
    pub fn prefabs(&self) -> impl Iterator<Item = String> {
        let top = format!("{TOP}/{}/prefabs/", self.name);
        self.files.iter().filter_map(move |f| {
            let name = f.path.strip_prefix(&top)?.strip_suffix(".toml")?;
            Some(format!("{}/{name}", self.name))
        })
    }
}
pub fn holds(path: &str) -> bool {
    path.split('/').next() == Some(TOP)
}
pub fn of(path: &str) -> Option<&str> {
    path.strip_prefix(TOP)?.strip_prefix('/')?.split('/').next()
}
pub fn stands_alone(path: &str) -> bool {
    path.split('/').nth(2).is_none_or(|dir| !BESIDE.contains(&dir))
}
pub fn component(path: &str) -> Option<String> {
    let pack = of(path)?;
    let name = path.strip_prefix(&format!("{TOP}/{pack}/scripts/components/"))?.strip_suffix(".luau")?;
    Some(format!("{pack}:{name}"))
}
fn label(name: &str, dir: &Path, file: &Path) -> Option<String> {
    let rest = file.strip_prefix(dir).ok()?.to_str()?.replace('\\', "/");
    Some(format!("{TOP}/{name}/{rest}"))
}
pub fn owner(a: &Assets, file: &Path) -> Option<(String, String)> {
    a.packs.list.iter().find_map(|p| Some((p.info.name.clone(), label(&p.info.name, &p.dir, file)?)))
}
pub fn all(a: &Assets) -> Vec<Pack> {
    let mut packs: Vec<Pack> = a.packs.list.iter().map(Pack::new).collect();
    packs.sort_by(|a, b| a.name.cmp(&b.name));
    packs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{asset::AssetKind, library::scan::scan};
    use skald_core::files::Workspace;
    #[test]
    fn a_path_says_which_package_it_belongs_to() {
        assert_eq!(of("packages/lanterns/models/post.skraw"), Some("lanterns"));
        assert!(of("packages").is_none() && of("scenes/start.toml").is_none() && of("packages_old/x").is_none());
        assert!(holds("packages") && holds("packages/lanterns") && !holds("packages.toml"));
        assert!(stands_alone("packages/lanterns/scripts/init.luau") && stands_alone("packages/lanterns/README.md"));
        assert!(!stands_alone("packages/lanterns/textures/iron_normal.png"));
        assert_eq!(component("packages/cars/scripts/components/door.luau").as_deref(), Some("cars:door"));
        assert!(component("scripts/components/door.luau").is_none());
    }
    #[test]
    fn what_packages_bring_is_found_with_their_name() {
        let root = std::env::temp_dir().join(format!("skald-packs-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        for (file, text) in [
            ("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
            ("games/t/game.toml", "title = 't'\nstart = 's'\n[packages]\nlanterns = '1'\ntools = '1'\n"),
            ("games/t/materials.toml", "[iron]\n"),
            ("games/t/prefabs/hut.toml", ""),
            ("games/t/prefabs/tools/bench.toml", ""),
            ("games/t/packages/lanterns/package.toml", "name = 'lanterns'\nversion = '1.0.0'\n"),
            ("games/t/packages/lanterns/materials.toml", "[iron]\n[glass]\n"),
            ("games/t/packages/lanterns/models/post.skraw", ""),
            ("games/t/packages/lanterns/prefabs/old/post.toml", ""),
            ("games/t/packages/lanterns/effects/glow.toml", ""),
            ("packages/tools/package.toml", "name = 'tools'\nversion = '1.0.0'\n"),
            ("packages/tools/prefabs/bench.toml", ""),
            ("packages/tools/sounds/saw.wav", ""),
            ("packages/tools/scripts/init.luau", ""),
        ] {
            std::fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
            std::fs::write(root.join(file), text).unwrap();
        }
        let found = scan(&Assets::open(&Workspace::flat(&root), "t").unwrap());
        let whose = |kind: AssetKind, name: &str| {
            let e = &found.all[&kind][name];
            (e.own, e.pack.as_deref(), e.path.as_deref())
        };
        let glow = whose(AssetKind::Effect, "glow");
        assert_eq!(glow, (false, Some("lanterns"), Some("packages/lanterns/effects/glow.toml")));
        assert_eq!(whose(AssetKind::Model, "post").1, Some("lanterns"));
        let post = whose(AssetKind::Prefab, "lanterns/old/post");
        assert_eq!(post, (false, Some("lanterns"), Some("packages/lanterns/prefabs/old/post.toml")));
        assert_eq!(whose(AssetKind::Sound, "saw"), (false, Some("tools"), Some("packages/tools/sounds/saw.wav")));
        assert_eq!(whose(AssetKind::Prefab, "hut"), (true, None, Some("prefabs/hut.toml")));
        assert_eq!(whose(AssetKind::Prefab, "tools/bench"), (true, None, Some("prefabs/tools/bench.toml")));
        assert_eq!(whose(AssetKind::Material, "iron"), (true, None, None));
        assert_eq!(whose(AssetKind::Material, "glass"), (false, Some("lanterns"), None));
        let tools = found.packs.iter().find(|p| p.name == "tools").unwrap();
        let script = "packages/tools/scripts/init.luau";
        assert!(tools.files.iter().any(|f| f.path == script));
        assert_eq!(tools.place(script), Some(root.join(script)));
        std::fs::remove_dir_all(&root).ok();
    }
}
