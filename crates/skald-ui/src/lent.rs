use crate::{Folder, files};
use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use toml::{Table, Value};

const TABLES: [&str; 9] = [
    "dialogue/cast.toml",
    "facts.toml",
    "items.toml",
    "skills.toml",
    "bag.toml",
    "recipes.toml",
    "experience.toml",
    "hints.toml",
    "feats.toml",
];

fn blend(file: &str, at: &str, own: &mut Table, more: Table) -> Vec<String> {
    let mut other = vec![];
    for (k, v) in more {
        let key = if at.is_empty() { k.clone() } else { format!("{at}.{k}") };
        let open = |t: &Table| match file {
            "facts.toml" => !t.contains_key("value"),
            "bag.toml" => at.is_empty(),
            _ => false,
        };
        let Some(old) = own.get_mut(&k) else {
            own.insert(k, v);
            continue;
        };
        match (old, v) {
            (Value::Table(o), Value::Table(t)) if open(o) && open(&t) => other.extend(blend(file, &key, o, t)),
            (o, v) if *o != v => other.push(format!("{key} in {file}")),
            _ => {}
        }
    }
    other
}
impl Folder {
    fn lent(&self, file: &str) -> Result<Option<Table>> {
        let Some(p) = self.packs.lent(file) else { return Ok(None) };
        let text = files::read_to_string(&p)?;
        toml::from_str(&text).map(Some).with_context(|| format!("error in {}", p.display()))
    }
    pub(crate) fn table<T: DeserializeOwned + Default>(&self, file: &str) -> Result<T> {
        let lent = self.packs.lent(file).is_some();
        if !files::exists(self.game.join(file)) {
            return if lent { self.toml(file) } else { Ok(T::default()) };
        }
        let own = self.toml(file)?;
        if !lent {
            return Ok(own);
        }
        let mut all: Table = self.toml(file)?;
        blend(file, "", &mut all, self.lent(file)?.unwrap_or_default());
        Value::Table(all).try_into().with_context(|| format!("{file} of the game, with that of the example"))
    }
    pub fn replaced(&self) -> Result<Vec<String>> {
        let mut all = vec![];
        for file in self.packs.all_lent().into_iter().filter(|f| f != "input.toml") {
            let own = self.game.join(&file);
            if !files::exists(&own) {
                continue;
            }
            if TABLES.contains(&&file[..]) {
                all.extend(blend(&file, "", &mut self.toml(&file)?, self.lent(&file)?.unwrap_or_default()));
                continue;
            }
            let [own, lent] = [Some(own), self.packs.lent(&file)].map(|p| {
                let text = p.and_then(|p| files::read_to_string(p).ok());
                text.map(|t| t.replace('\r', ""))
            });
            if own != lent {
                all.push(file);
            }
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{files::Workspace, settings::Settings, story::Story};

    struct Place(std::path::PathBuf);
    impl Drop for Place {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }
    const GAME: &str = "title = \"t\"\nstart = \"s\"\n[packages]\nstall = \"1\"\n";
    const FILES: [(&str, &str); 12] = [
        ("game.toml", GAME),
        ("items.toml", "[coin]\nname = \"Taler\"\n[hat]\nname = \"Hat\"\n"),
        ("facts.toml", "[gate]\nopen = true\n[keeper]\nname = \"Mara\"\n"),
        ("dialogue/smith.talk", "== start\nSmith: Mine.\n"),
        ("dialogue/cast.toml", "[Smith]\nname = \"Smith\"\n"),
        ("packages/stall/package.toml", "name = \"stall\"\nversion = \"1.0.0\"\n"),
        ("packages/stall/scenes/demo.toml", ""),
        ("packages/stall/example/items.toml", "[coin]\nname = \"Coin\"\n[apple]\nname = \"Apple\"\n"),
        ("packages/stall/example/facts.toml", "[keeper]\nsister = false\n[gate]\nopen = true\n"),
        ("packages/stall/example/bag.toml", "money = \"coin\"\n[items]\ncoin = 6\n"),
        ("packages/stall/example/shops/stall.toml", "title = \"Stall\"\n[[stock]]\nitem = \"apple\"\nprice = 2\n"),
        ("packages/stall/example/dialogue/smith.talk", "== start\nSmith: Theirs.\n"),
    ];
    fn place(name: &str, more: &[(&str, &str)]) -> (Place, Folder) {
        let dir = std::env::temp_dir().join(format!("skald-lent-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        for (f, text) in FILES.iter().chain(more) {
            let p = dir.join("games/g").join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        let f = Folder::open(&Workspace::shared("engine", &dir), "g").unwrap();
        (Place(dir), f)
    }
    fn staged(f: &Folder) -> Folder {
        Folder { packs: f.packs.staged("stall/demo"), ..f.clone() }
    }
    #[test]
    fn the_game_goes_first_and_the_example_adds_what_is_missing() {
        let (_place, f) = place("story", &[]);
        let plain = Story::load(&f).unwrap();
        assert!(!plain.items.contains_key("apple") && plain.kits.shops.is_empty() && plain.kits.bag.money.is_none());
        let both = Story::load(&staged(&f)).unwrap();
        assert_eq!(both.items.keys().collect::<Vec<_>>(), ["apple", "coin", "hat"]);
        assert_eq!((&both.items["coin"].name[..], both.kits.bag.items["coin"] as f64), ("Taler", 6.0));
        assert_eq!(both.facts.0.keys().collect::<Vec<_>>(), ["gate.open", "keeper.name", "keeper.sister"]);
        assert!(both.kits.shops.contains_key("stall"));
        let told = both.talks["smith"].texts();
        assert!(told.iter().any(|t| t.2 == "Mine.") && !told.iter().any(|t| t.2 == "Theirs."), "{told:?}");
        assert!(f.replaced().unwrap().is_empty());
        assert_eq!(staged(&f).replaced().unwrap(), ["dialogue/smith.talk", "coin in items.toml"]);
    }
    #[test]
    fn keys_of_the_example_come_after_those_of_the_game() {
        let keys = "only = [\"use\"]\n[[action]]\nname = \"wave\"\nkeys = [\"KeyG\"]\n";
        let more = "[[action]]\nname = \"wave\"\nkeys = [\"KeyH\"]\n[[action]]\nname = \"journal\"\nkeys = [\"Tab\"]\n\
                    [[action]]\nname = \"dodge\"\nkeys = [\"KeyV\"]\n";
        let (_place, f) = place("keys", &[("input.toml", keys), ("packages/stall/example/input.toml", more)]);
        let own = Settings::new(&f).unwrap();
        let both = own.with_example(&staged(&f)).unwrap();
        let (n, all) = (own.actions.list.len(), &both.actions);
        assert_eq!((all.list.len(), all.index("journal"), all.index("wave")), (n + 1, Some(n), Some(n - 1)));
        assert_eq!(own.actions.names()[..], all.names()[..n]);
        let key = |n: &str| all.get(n).unwrap().keys[0].clone();
        assert_eq!([key("wave"), key("journal"), key("dodge")], ["KeyG", "Tab", "KeyV"]);
        assert!(own.actions.get("attack").unwrap().off && !all.get("attack").unwrap().off);
        let mut kept = own.clone();
        let mut saved = both.saved.clone();
        saved.binds.insert("keys.journal".into(), vec!["KeyJ".into()]);
        saved.binds.insert("keys.wave".into(), vec!["KeyK".into()]);
        kept.take_over(&saved);
        assert_eq!(kept.saved.binds.keys().collect::<Vec<_>>(), ["keys.wave"]);
    }
}
