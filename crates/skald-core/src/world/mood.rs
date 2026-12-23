//! Stimmungen überblenden: Bereiche der Szene und was Skripte verlangen, beides über `[env]` gelegt.
use super::World;
use crate::assets::Assets;
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value};
use skald_render::Env;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Alles aus `moods/` und die Überblendungen, die gerade laufen
#[derive(Default, Clone)]
pub struct Moods {
    files: Arc<BTreeMap<String, Value>>,
    luts: Arc<BTreeSet<String>>,
    layers: Vec<Layer>,
}
#[derive(Clone)]
struct Layer {
    name: String,
    weight: f32,
    /// Änderung je Sekunde, negativ = geht
    speed: f32,
}
impl Moods {
    pub fn load(a: &Assets) -> Result<Self> {
        let luts: BTreeSet<String> = a.list("luts", "cube").into_iter().collect();
        let base = serde_json::to_value(Env::default())?;
        let mut files = BTreeMap::new();
        for n in a.list("moods", "toml") {
            let file = format!("moods/{n}.toml");
            let v: Value = a.toml(&file)?;
            let mut all = base.clone();
            merge(&mut all, v.clone());
            let e: Env = serde_json::from_value(all).with_context(|| file.clone())?;
            lut(&luts, &e).context(file)?;
            files.insert(n, v);
        }
        Ok(Self { files: Arc::new(files), luts: Arc::new(luts), layers: vec![] })
    }
    pub fn check(&self, name: &str) -> Result<()> {
        ensure!(
            self.files.contains_key(name),
            "there is no mood '{name}'. Available in moods/: {}",
            self.files.keys().cloned().collect::<Vec<_>>().join(", ")
        );
        Ok(())
    }
    /// Kennt das Spiel die Farbtabelle dieser Stimmung?
    pub fn check_env(&self, e: &Env) -> Result<()> {
        lut(&self.luts, e)
    }
    /// In `secs` Sekunden zu dieser Stimmung, ohne Namen zurück zu der der Szene
    fn go(&mut self, name: &str, secs: f32) {
        let speed = 1.0 / secs.max(1e-3);
        if name.is_empty() {
            self.layers.iter_mut().for_each(|l| l.speed = -speed);
        } else if let Some(l) = self.layers.last_mut().filter(|l| l.name == name) {
            l.speed = speed;
        } else {
            self.layers.push(Layer { name: name.into(), weight: 0.0, speed });
        }
        if secs <= 0.0 {
            self.step(1.0);
        }
    }
    /// Die Stimmung, zu der es gerade geht oder die gilt
    fn now(&self) -> &str {
        self.layers.last().filter(|l| l.speed >= 0.0).map_or("", |l| &l.name)
    }
    pub fn step(&mut self, dt: f32) {
        for l in &mut self.layers {
            l.weight = (l.weight + l.speed * dt).clamp(0.0, 1.0);
        }
        // Was ganz oben voll gilt, deckt alles darunter zu
        if let Some(k) = self.layers.iter().rposition(|l| l.weight >= 1.0) {
            self.layers.drain(..k);
        }
        self.layers.retain(|l| l.weight > 0.0 || l.speed > 0.0);
    }
    /// Von einer Szene zur nächsten mitnehmen, was es dort auch gibt
    pub fn inherit(&mut self, old: &Self) {
        self.layers = old.layers.iter().filter(|l| self.files.contains_key(&l.name)).cloned().collect();
    }
}

impl World {
    pub fn set_mood(&mut self, name: &str, secs: f32) -> Result<()> {
        if !name.is_empty() {
            self.moods.check(name)?;
        }
        self.moods.go(name, secs);
        Ok(())
    }
    pub fn mood(&self) -> &str {
        self.moods.now()
    }
    /// Stimmung dort, wo die Kamera steht
    pub fn env(&self) -> Env {
        let at = self.seen_from.unwrap_or(self.cam.pos);
        let zones = self.places().flat_map(|s| &s.mood).map(|m| (m.mood.as_str(), m.weight(at)));
        let smooth = |k: f32| k * k * (3.0 - 2.0 * k);
        let layers = self.moods.layers.iter().map(|l| (l.name.as_str(), smooth(l.weight)));
        let on: Vec<_> = zones.chain(layers).filter(|m| m.1 > 0.0).collect();
        if on.is_empty() {
            return self.scene.env.clone();
        }
        let base = || -> Result<Env> {
            let mut j = serde_json::to_value(&self.scene.env)?;
            let mut next = None;
            for (n, k) in &on {
                let Some(m) = self.moods.files.get(*n) else { continue };
                tables(&j, m, *k, &mut next);
                blend(&mut j, m, *k);
            }
            let mut e: Env = serde_json::from_value(j)?;
            e.grade.next = next;
            Ok(e)
        };
        base().unwrap_or_else(|_| self.scene.env.clone())
    }
}

fn lut(have: &BTreeSet<String>, e: &Env) -> Result<()> {
    let n = &e.grade.lut;
    ensure!(
        n.is_empty() || have.contains(n),
        "grade.lut: there is no file luts/{n}.cube. Available: {}",
        have.iter().cloned().collect::<Vec<_>>().join(", ")
    );
    Ok(())
}
/// Zwei verschiedene Farbtabellen laufen beide mit, bis die Überblendung fertig ist
fn tables(now: &Value, m: &Value, k: f32, next: &mut Option<(String, f32)>) {
    let name = |v: &Value| v.pointer("/grade/lut").and_then(Value::as_str).map(String::from);
    if let (Some(a), Some(b)) = (name(now), name(m))
        && a != b
    {
        // `blend` wechselt den Namen bei der Hälfte, danach zählt der Weg von der anderen Seite
        *next = Some(if k < 0.5 { (b, k) } else { (a, 1.0 - k) });
    }
}
/// Nur Genanntes ändern, auch in Tabellen in Tabellen
pub fn merge(a: &mut Value, b: Value) {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            b.into_iter().for_each(|(k, v)| merge(a.entry(k).or_insert(Value::Null), v));
        }
        (a, b) => *a = b,
    }
}
fn blend(a: &mut Value, b: &Value, k: f32) {
    match (&mut *a, b) {
        (Value::Object(a), Value::Object(b)) => {
            for (n, v) in b {
                if is_curve(a, n) {
                    bend(a, n, v, k);
                } else if let Some(x) = a.get_mut(n) {
                    blend(x, v, k);
                }
            }
        }
        (Value::Number(x), Value::Number(y)) => {
            let (x0, y0) = (x.as_f64().unwrap_or(0.0), y.as_f64().unwrap_or(0.0));
            // Ganze Zahlen bleiben ganz
            *a = if x.is_f64() || y.is_f64() { (x0 + (y0 - x0) * k as f64).into() } else { whole(x0, y0, k) };
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter_mut().zip(y).for_each(|(x, y)| blend(x, y, k));
        }
        _ if k >= 0.5 => *a = b.clone(),
        _ => {}
    }
}
fn whole(a: f64, b: f64, k: f32) -> Value {
    ((a + (b - a) * k as f64).round() as i64).into()
}
fn is_curve(a: &Map<String, Value>, n: &str) -> bool {
    ["curve", "red", "green", "blue"].contains(&n) && a.contains_key(n) && a.contains_key("lut")
}
/// Kurven mit verschieden vielen Punkten: beide an denselben Stellen lesen und dort mischen
fn bend(a: &mut Map<String, Value>, n: &str, to: &Value, k: f32) {
    let points = |v: &Value| serde_json::from_value::<Vec<[f32; 2]>>(v.clone()).unwrap_or_default();
    let (x, y) = (skald_render::curve(&points(&a[n])), skald_render::curve(&points(to)));
    let last = x.len() - 1;
    let at = |i: usize| [i as f32 / last as f32, x[i] + (y[i] - x[i]) * k];
    let mixed: Vec<[f32; 2]> = (0..=last).step_by(3).map(at).collect();
    a.insert(n.into(), serde_json::json!(mixed));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn blends_only_what_a_mood_names() {
        let mut e = json!({"fog": 0.0, "moon": false, "grade": {"tint": 1.0, "curve": [], "lut": ""}});
        let m = json!({"fog": 1.0, "moon": true, "grade": {"curve": [[0.0, 0.5], [1.0, 1.0]]}});
        blend(&mut e, &m, 0.25);
        assert_eq!((&e["fog"], &e["moon"], &e["grade"]["tint"]), (&json!(0.25), &json!(false), &json!(1.0)));
        let first = e["grade"]["curve"][0][1].as_f64().unwrap();
        assert!((first - 0.125).abs() < 1e-3, "{first}");
    }
    #[test]
    fn layers_cover_and_leave() {
        let mut m = Moods::default();
        m.go("a", 0.0);
        m.go("b", 2.0);
        m.step(1.0);
        assert_eq!((m.now(), m.layers.len(), m.layers[1].weight), ("b", 2, 0.5));
        m.step(1.0);
        assert_eq!(m.layers.len(), 1);
        m.go("", 1.0);
        assert_eq!(m.now(), "");
        m.step(1.1);
        assert!(m.layers.is_empty());
    }
}
