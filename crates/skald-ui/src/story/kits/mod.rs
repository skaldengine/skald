//! Tasche, Rezepte, Händler, Stufen, Hinweise, Erfolge und Karten eines Spiels: lesen, prüfen, was zu übersetzen ist.
mod desc;

pub use desc::{
    BagDesc, ChestDesc, FeatDesc, GiftDesc, HintDesc, LevelsDesc, MapDesc, Pile, PlaceDesc, RecipeDesc, ShopDesc,
    StockDesc,
};

use super::{ItemDesc, folder, one};
use crate::Folder;
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Kits {
    pub bag: BagDesc,
    pub recipes: BTreeMap<String, RecipeDesc>,
    pub shops: BTreeMap<String, ShopDesc>,
    pub levels: LevelsDesc,
    pub hints: BTreeMap<String, HintDesc>,
    pub feats: BTreeMap<String, FeatDesc>,
    pub maps: BTreeMap<String, MapDesc>,
}
/// Eine Bedingung oder Anweisung und die Datei, in der sie steht
type Code<'a> = (String, &'a str);

fn put<'a>(out: &mut Vec<Code<'a>>, at: String, all: &[&'a Option<String>]) {
    out.extend(all.iter().filter_map(|c| c.as_deref()).map(|c| (at.clone(), c)));
}
impl Kits {
    pub fn load(a: &Folder, items: &BTreeMap<String, ItemDesc>) -> Result<Self> {
        let k = Self {
            bag: one(a, "bag.toml")?,
            recipes: one(a, "recipes.toml")?,
            shops: folder(a, "shops")?,
            levels: one(a, "experience.toml")?,
            hints: one(a, "hints.toml")?,
            feats: one(a, "feats.toml")?,
            maps: folder(a, "maps")?,
        };
        k.check(items)?;
        Ok(k)
    }
    /// Nennt jede Datei nur, was es gibt?
    pub fn check(&self, items: &BTreeMap<String, ItemDesc>) -> Result<()> {
        let have = |i: &str| -> Result<()> {
            ensure!(items.contains_key(i), "items.toml has no item '{i}'");
            Ok(())
        };
        let all = |p: &Pile| p.keys().try_for_each(|i| have(i));
        let b = &self.bag;
        b.money.iter().try_for_each(|m| have(m)).and_then(|_| all(&b.items)).context("bag.toml")?;
        for (n, c) in &b.boxes {
            all(&c.items).with_context(|| format!("bag.toml: [box.{n}]"))?;
        }
        for (n, r) in &self.recipes {
            let at = || format!("recipes.toml: [{n}]");
            all(&r.needs).and_then(|_| all(&r.gives)).with_context(at)?;
            r.tools.iter().try_for_each(|t| have(t)).with_context(at)?;
            if r.gives.is_empty() {
                have(n).with_context(|| format!("{}: 'gives' is missing", at()))?;
            }
            ensure!(r.secs >= 0.0, "recipes.toml: [{n}] secs has to be 0 or more");
        }
        for (n, s) in &self.shops {
            let at = || format!("shops/{n}.toml");
            ensure!(s.money.is_some() || b.money.is_some(), "{}: name the item people pay with: money = \"…\"", at());
            s.money.iter().chain(s.stock.iter().map(|s| &s.item)).try_for_each(|i| have(i)).with_context(at)?;
        }
        let l = &self.levels;
        ensure!(
            l.first > 0.0 && l.grow >= 1.0 && l.most >= 1,
            "experience.toml needs first > 0, grow >= 1 and most >= 1"
        );
        for (n, h) in &self.hints {
            ensure!(!h.text.is_empty(), "hints.toml: [{n}] text is missing");
        }
        for (n, f) in &self.feats {
            ensure!(!f.name.is_empty(), "feats.toml: [{n}] name is missing");
            ensure!(f.count.is_some() == f.of.is_some(), "feats.toml: [{n}] 'count' and 'of' belong together");
        }
        for (n, m) in &self.maps {
            ensure!(m.from[0] < m.to[0] && m.from[1] < m.to[1], "maps/{n}.toml: 'to' has to be larger than 'from'");
            for (i, p) in m.place.iter().enumerate() {
                ensure!(!p.id.is_empty() && p.at.is_some(), "maps/{n}.toml: [[place]] {} needs 'id' and 'at'", i + 1);
                ensure!(!m.place[..i].iter().any(|o| o.id == p.id), "maps/{n}.toml: the place '{}' exists twice", p.id);
            }
        }
        Ok(())
    }
    /// Bedingungen und Anweisungen, um sie zu prüfen
    pub fn code(&self) -> Vec<Code<'_>> {
        let mut out = vec![];
        for (n, c) in &self.bag.boxes {
            put(&mut out, format!("bag.toml, '{n}'"), &[&c.when]);
        }
        for (n, r) in &self.recipes {
            put(&mut out, format!("recipes.toml, '{n}'"), &[&r.when, &r.run]);
        }
        for (n, s) in &self.shops {
            s.stock.iter().for_each(|s| put(&mut out, format!("shops/{n}.toml"), &[&s.when]));
        }
        self.levels.gift.iter().for_each(|g| put(&mut out, "experience.toml".into(), &[&g.run]));
        for (n, h) in &self.hints {
            put(&mut out, format!("hints.toml, '{n}'"), &[&h.when, &h.done]);
        }
        for (n, f) in &self.feats {
            put(&mut out, format!("feats.toml, '{n}'"), &[&f.when, &f.count, &f.run]);
        }
        for (n, m) in &self.maps {
            m.place.iter().for_each(|p| put(&mut out, format!("maps/{n}.toml"), &[&p.when]));
        }
        out
    }
    /// Texte zum Übersetzen: Schlüssel, was es ist, Text
    pub fn texts(&self, put: &mut impl FnMut(String, &str, &str)) {
        for s in &self.bag.slots {
            put(format!("ui.slot_{s}"), "place for equipment", s);
        }
        for (n, c) in &self.bag.boxes {
            put(format!("box.{n}.title"), "chest", &c.title);
            put(format!("box.{n}.shut"), "chest that stays shut", &c.shut);
        }
        for (n, r) in &self.recipes {
            put(format!("ui.group_{}", r.group), "group of recipes", &r.group);
            put(format!("recipe.{n}.locked"), "what a recipe still needs", &r.locked);
            r.at.iter().for_each(|a| put(format!("ui.station_{a}"), "workshop", a));
        }
        for (n, s) in &self.shops {
            put(format!("shop.{n}.title"), "shop", &s.title);
            put(format!("shop.{n}.text"), "shop", &s.text);
        }
        for g in &self.levels.gift {
            put(format!("level.{}", g.level), "reward for a level", &g.text);
        }
        for (n, h) in &self.hints {
            put(format!("hint.{n}.title"), "hint", &h.title);
            put(format!("hint.{n}.text"), "hint", &h.text);
        }
        for (n, f) in &self.feats {
            put(format!("feat.{n}.name"), "achievement", &f.name);
            put(format!("feat.{n}.text"), "achievement", &f.text);
        }
        for (n, m) in &self.maps {
            put(format!("map.{n}"), "map", &m.title);
            for p in &m.place {
                put(format!("map.{n}.{}", p.id), "place on a map", &p.name);
                put(format!("map.{n}.{}.text", p.id), "place on a map", &p.text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn items() -> BTreeMap<String, ItemDesc> {
        ["wood", "torch", "coin"].map(|n| (n.to_string(), ItemDesc::default())).into()
    }
    fn wrong(k: Kits) -> String {
        k.check(&items()).map_or_else(|e| format!("{e:#}"), |_| String::new())
    }
    #[test]
    fn every_file_may_only_name_what_exists() {
        let recipes = |t: &str| Kits { recipes: toml::from_str(t).unwrap(), ..Default::default() };
        assert_eq!(wrong(recipes("[torch]\nneeds = { wood = 2 }")), "");
        assert!(wrong(recipes("[torch]\nneeds = { gold = 2 }")).contains("no item 'gold'"));
        assert!(wrong(recipes("[lamp]\nneeds = { wood = 2 }")).contains("'gives' is missing"));
        let shop = |money: Option<&str>| Kits {
            shops: [("mara".to_string(), ShopDesc { money: money.map(Into::into), ..Default::default() })].into(),
            ..Default::default()
        };
        assert_eq!(wrong(shop(Some("coin"))), "");
        assert!(wrong(shop(None)).contains("shops/mara.toml"));
        let maps = |t: &str| Kits { maps: [("s".into(), toml::from_str(t).unwrap())].into(), ..Default::default() };
        assert_eq!(wrong(maps("[[place]]\nid = 'a'\nat = 'mill'\n[[place]]\nid = 'b'\nat = [1, 2, 3]")), "");
        assert!(wrong(maps("[[place]]\nid = 'a'\nat = 'x'\n[[place]]\nid = 'a'\nat = 'y'")).contains("twice"));
        assert!(toml::from_str::<BagDesc>("wieght = 3").is_err());
    }
    #[test]
    fn conditions_know_where_they_stand() {
        let feats = toml::from_str("[ten]\nname = 'Ten'\ncount = 'count(\"wood\")'\nof = 10\nrun = 'give(\"coin\")'");
        let k = Kits { feats: feats.unwrap(), ..Default::default() };
        assert_eq!(k.code().len(), 2);
        assert_eq!(k.code()[0], ("feats.toml, 'ten'".to_string(), "count(\"wood\")"));
        let mut keys = vec![];
        k.texts(&mut |key, _, text| keys.push((key, text.to_string())));
        assert_eq!(keys[0], ("feat.ten.name".to_string(), "Ten".to_string()));
    }
}
