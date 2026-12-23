//! `balance/<name>.toml`: was gegeneinander antritt, und was dabei herauskommen soll.
use super::Opts;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use skald_core::assets::Assets;
use std::fmt;

#[derive(Clone, Copy, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Each {
    /// Jede Waffe gegen jede andere, zu zweit
    Weapon,
    /// Ganze Partien
    Match,
}
#[derive(Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Wish {
    /// Anteil gewonnener Kämpfe einer Waffe, bei Partien einer Mannschaft
    pub win: Option<[f32; 2]>,
    /// Sekunden vom ersten Schuss bis zum Ende
    pub kill_time: Option<[f32; 2]>,
}
#[derive(Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Plan {
    #[serde(skip)]
    pub name: String,
    pub scene: String,
    pub each: Each,
    #[serde(rename = "match")]
    pub game: String,
    pub rounds: usize,
    pub level: Value,
    pub distance: Vec<f32>,
    pub weapons: Vec<String>,
    /// Figur für Zweikämpfe
    pub character: String,
    pub stats: Value,
    /// Andere Regeln für Partien, etwa `score = 40`
    pub rules: Value,
    pub limit: f32,
    pub wish: Wish,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            name: String::new(),
            scene: String::new(),
            each: Each::Weapon,
            game: String::new(),
            rounds: 100,
            level: json!("hard"),
            distance: vec![6.0, 18.0, 35.0],
            weapons: vec![],
            character: String::new(),
            stats: json!({}),
            rules: json!({}),
            limit: 20.0,
            wish: Wish::default(),
        }
    }
}
impl Plan {
    pub fn read(a: &Assets, name: &str, o: &Opts) -> Result<Self> {
        let at = format!("balance/{name}.toml");
        let mut p: Self = toml::from_str(&a.text(&at)?).context(at.clone())?;
        p.name = name.into();
        p.rounds = o.rounds.unwrap_or(p.rounds).max(1);
        ensure!(!p.scene.is_empty(), "{at}: scene is missing: the scene in which the bots fight");
        if p.duels() {
            ensure!(!p.character.is_empty(), "{at}: character is missing: the figure of the bots, from characters/");
            ensure!(!p.distance.is_empty(), "{at}: distance needs at least one number of metres");
            if p.weapons.is_empty() {
                p.weapons = a.list("weapons", "toml");
            }
        } else {
            ensure!(!p.game.is_empty(), "{at}: match is missing: a name from matches/");
        }
        if !o.only.is_empty() {
            p.weapons = o.only.clone();
        }
        ensure!(!p.duels() || p.weapons.len() > 1, "{at}: needs at least two weapons");
        Ok(p)
    }
    pub fn duels(&self) -> bool {
        self.each == Each::Weapon
    }
    /// Auftrag für eine Welt
    pub fn task(&self, rounds: usize, c: Option<&Change>) -> Value {
        let change: Vec<_> = c.map(Change::task).into_iter().collect();
        if !self.duels() {
            return json!({
                "match": self.game, "games": rounds, "level": self.level, "rules": self.rules, "change": change,
            });
        }
        let mut jobs = vec![];
        for (i, a) in self.weapons.iter().enumerate() {
            for b in &self.weapons[i + 1..] {
                jobs.extend(self.distance.iter().map(|d| json!({ "a": a, "b": b, "dist": d, "rounds": rounds })));
            }
        }
        json!({
            "jobs": jobs, "level": self.level, "character": self.character, "stats": self.stats, "limit": self.limit,
            "change": change,
        })
    }
}

/// Ein anderer Wert zum Ausprobieren: `smg.damage=20`
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub weapon: String,
    pub path: Vec<String>,
    pub value: f64,
}
impl Change {
    /// Mehrere Werte mit Komma ergeben mehrere Läufe
    pub fn parse(s: &str) -> Result<Vec<Self>> {
        let help = || format!("--weapon {s}: has to look like smg.damage=19,20,21");
        let (key, values) = s.split_once('=').with_context(help)?;
        let (weapon, path) = key.split_once('.').with_context(help)?;
        let path: Vec<String> = path.split('.').map(String::from).collect();
        let one = |v: &str| {
            let value = v.trim().parse().with_context(help)?;
            Ok(Self { weapon: weapon.into(), path: path.clone(), value })
        };
        values.split(',').map(one).collect()
    }
    pub fn task(&self) -> Value {
        json!({ "weapon": self.weapon, "path": self.path, "value": self.value })
    }
}
impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{} = {}", self.weapon, self.path.join("."), self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_values_to_try() {
        let c = Change::parse("smg.spread.aim=0.3,0.4").unwrap();
        assert_eq!((c.len(), c[1].value, c[0].path.join("/")), (2, 0.4, "spread/aim".into()));
        assert!(Change::parse("smg=3").is_err());
    }
    #[test]
    fn every_pair_meets_once_at_every_distance() {
        let p =
            Plan { weapons: ["a", "b", "c"].map(String::from).into(), distance: vec![5.0, 9.0], ..Default::default() };
        assert_eq!(p.task(4, None)["jobs"].as_array().unwrap().len(), 6);
    }
}
