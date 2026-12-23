//! Ergebnisse vieler Welten zusammenzählen, mit Unsicherheit, und mit den Wünschen vergleichen.
use super::plan::Plan;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// Anteil mit dem Bereich, in dem der wahre Wert zu 95 % liegt (nach Wilson)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub at: f32,
    pub low: f32,
    pub high: f32,
}
pub fn share(wins: f32, n: f32) -> Share {
    if n <= 0.0 {
        return Share { at: 0.5, low: 0.0, high: 1.0 };
    }
    let (p, z) = (wins / n, 1.96f32);
    let (mid, d) = ((p + z * z / (2.0 * n)) / (1.0 + z * z / n), 1.0 + z * z / n);
    let r = z / d * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt();
    Share { at: p, low: mid - r, high: mid + r }
}
/// Mittelwert mit Unsicherheit
#[derive(Clone, Copy, Default, Debug)]
pub struct Mean {
    n: f32,
    sum: f32,
    sq: f32,
}
impl Mean {
    pub fn push(&mut self, x: f32) {
        (self.n, self.sum, self.sq) = (self.n + 1.0, self.sum + x, self.sq + x * x);
    }
    pub fn at(&self) -> f32 {
        if self.n > 0.0 { self.sum / self.n } else { f32::NAN }
    }
    pub fn off(&self) -> f32 {
        if self.n < 2.0 {
            return f32::INFINITY;
        }
        1.96 * ((self.sq / self.n - self.at().powi(2)).max(0.0) / self.n).sqrt()
    }
}
#[derive(Clone, Default)]
pub struct Weapon {
    pub wins: f32,
    pub fights: f32,
    /// Dasselbe je Entfernung in cm
    pub by_dist: BTreeMap<u32, (f32, f32)>,
    pub time: Mean,
    pub kills: f32,
    pub far: f32,
    pub shots: f32,
    pub hits: f32,
    pub head: f32,
}
#[derive(Default)]
pub struct Sum {
    pub weapons: BTreeMap<String, Weapon>,
    /// Zweikämpfe: Paar → (Siege des ersten, entschiedene)
    pub pairs: BTreeMap<(String, String), (f32, f32)>,
    pub draws: f32,
    pub fights: f32,
    pub sides: BTreeMap<String, f32>,
    pub games: f32,
    pub game_secs: f32,
    /// Für diese Entfernung gab es keine zwei Stellen
    pub missing: Vec<f32>,
}
fn num(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}
/// Leere Tabellen aus Luau kommen als Liste an
fn each(v: &Value) -> impl Iterator<Item = (&String, &Value)> {
    static NONE: std::sync::LazyLock<Map<String, Value>> = std::sync::LazyLock::new(Map::new);
    v.as_object().unwrap_or(&NONE).iter()
}
impl Sum {
    pub fn add(&mut self, r: &Value) -> Option<()> {
        for d in r["duels"].as_array().map_or(&[][..], |d| d) {
            self.duel(d)?;
        }
        for (n, w) in each(&r["weapons"]) {
            let x = self.weapons.entry(n.clone()).or_default();
            x.kills += num(&w["kills"]);
            x.far += num(&w["dist"]);
            x.shots += num(&w["shots"]);
            x.hits += num(&w["hits"]);
            x.head += num(&w["head"]);
        }
        let t = r.get("tally")?;
        self.games += num(&t["games"]);
        self.game_secs += num(&t["secs"]);
        for (side, n) in each(&t["wins"]) {
            *self.sides.entry(side.clone()).or_default() += num(n);
        }
        Some(())
    }
    fn duel(&mut self, d: &Value) -> Option<()> {
        let (a, b, far) = (d["a"].as_str()?, d["b"].as_str()?, num(&d["dist"]));
        if d["none"] == json!(true) {
            if !self.missing.contains(&far) {
                self.missing.push(far);
            }
            return Some(());
        }
        let (x, y, draw) = (num(&d["win_a"]), num(&d["win_b"]), num(&d["draw"]));
        for (n, won) in [(a, x), (b, y)] {
            let w = self.weapons.entry(n.into()).or_default();
            (w.wins, w.fights) = (w.wins + won, w.fights + x + y);
            let k = w.by_dist.entry((far * 100.0) as u32).or_default();
            (k.0, k.1) = (k.0 + won, k.1 + x + y);
        }
        for (n, key) in [(a, "secs_a"), (b, "secs_b")] {
            for s in d[key].as_array().map_or(&[][..], |s| s) {
                self.weapons.get_mut(n)?.time.push(num(s));
            }
        }
        let p = self.pairs.entry((a.into(), b.into())).or_default();
        (p.0, p.1) = (p.0 + x, p.1 + x + y);
        self.draws += draw;
        self.fights += x + y + draw;
        Some(())
    }
    /// Was sicher und nicht nur zufällig außerhalb der Wünsche liegt
    pub fn judge(&self, p: &Plan) -> Vec<String> {
        let mut out = vec![];
        let pc = |x: f32| format!("{:.0} %", x * 100.0);
        if let Some([lo, hi]) = p.wish.win {
            let shares: Vec<(String, Share)> = if p.duels() {
                self.weapons.iter().map(|(n, w)| (n.clone(), share(w.wins, w.fights))).collect()
            } else {
                self.sides.iter().filter(|s| s.0 != "draw").map(|(n, w)| (n.clone(), share(*w, self.games))).collect()
            };
            for (n, s) in shares.iter().filter(|(_, s)| s.high < lo || s.low > hi) {
                let more = if p.duels() { "fights" } else { "matches" };
                out.push(format!("{n} wins {} of its {more}, wished are {} to {}", pc(s.at), pc(lo), pc(hi)));
            }
        }
        if let Some([lo, hi]) = p.wish.kill_time {
            for (n, w) in &self.weapons {
                let (t, d) = (w.time.at(), w.time.off());
                if t + d < lo || t - d > hi {
                    out.push(format!("{n} needs {t:.2} s to win, wished are {lo} to {hi} s"));
                }
            }
        }
        out.extend(self.missing.iter().map(|d| {
            format!("no two places {d} m apart see each other in the scene '{}'. Take another distance", p.scene)
        }));
        out
    }
    pub fn data(&self, p: &Plan) -> Value {
        let mut weapons = Map::new();
        for (n, w) in &self.weapons {
            let s = share(w.wins, w.fights);
            let near: Map<_, _> =
                w.by_dist.iter().map(|(d, k)| (format!("{}", *d as f32 / 100.0), json!(k.0 / k.1.max(1.0)))).collect();
            let v = json!({
                "win": if p.duels() { json!([s.at, s.low, s.high]) } else { Value::Null }, "fights": w.fights,
                "by_distance": near, "kill_time": w.time.at(), "kills": w.kills, "distance": w.far / w.kills.max(1.0),
                "hit_share": w.hits / w.shots.max(1.0), "head_share": w.head / w.kills.max(1.0),
            });
            weapons.insert(n.clone(), v);
        }
        json!({
            "weapons": weapons, "sides": self.sides, "matches": self.games, "fights": self.fights, "draws": self.draws,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uncertainty_shrinks_with_the_number_of_fights() {
        let (few, many) = (share(6.0, 10.0), share(600.0, 1000.0));
        assert!(few.low < 0.5 && many.low > 0.56 && many.high < 0.64, "{few:?} {many:?}");
        assert_eq!(share(0.0, 0.0), Share { at: 0.5, low: 0.0, high: 1.0 });
    }
    #[test]
    fn only_certain_differences_count_against_a_wish() {
        let mut p = Plan::default();
        p.wish.win = Some([0.4, 0.6]);
        let fights = |won, lost| {
            let mut s = Sum::default();
            let d = json!({ "a": "x", "b": "y", "dist": 6, "win_a": won, "win_b": lost, "draw": 1 });
            s.add(&json!({ "duels": [d], "weapons": [], "tally": { "games": 0, "secs": 0, "wins": [] } })).unwrap();
            s.judge(&p).len()
        };
        assert_eq!((fights(7, 3), fights(80, 20)), (0, 2));
    }
}
