//! `impacts.toml`: welcher Klang und welcher Staub zu welchen zwei Stoffen gehört.
use crate::{
    effects::Library,
    fx::FxDesc,
    phys::Contact,
    world::{AudioCmd, Ring, World},
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;

/// So viele Aufpralle klingen höchstens in einem Bild
const LOUD: usize = 5;

#[derive(Default, Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Impacts {
    pub impact: Vec<Impact>,
    #[serde(rename = "break")]
    pub breaks: Vec<Crack>,
    pub collapse: Vec<Fall>,
}
/// `[[collapse]]`: wenn ein Bauwerk einstürzt
#[derive(Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Fall {
    /// Wie bei `[[break]]`. Leer: jedes Bauwerk
    pub kind: String,
    /// Ab so viel kg auf einmal ist es zu hören. Ein Stück mit dem doppelten Stoß in Ns gibt allen Staub
    pub mass: f32,
    pub sound: String,
    pub vol: f32,
    pub pitch: [f32; 2],
    pub range: f32,
    /// Teilchen, wo ein schweres Stück aufschlägt
    pub fx: Vec<FxDesc>,
}
impl Default for Fall {
    fn default() -> Self {
        let (kind, sound) = Default::default();
        Self { kind, mass: 500.0, sound, vol: 1.0, pitch: [0.92, 1.08], range: 250.0, fx: vec![] }
    }
}
/// `[[break]]`: was zu hören und zu sehen ist, wenn ein Stoff bricht
#[derive(Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Crack {
    /// Stoff des Dings oder seine Art aus `breakables.toml`
    pub kind: String,
    pub sound: String,
    /// Klang ab `heavy` m² gebrochener Fläche
    pub heavy_sound: String,
    pub heavy: f32,
    pub vol: f32,
    pub pitch: [f32; 2],
    pub range: f32,
    /// Teilchen je Riss
    pub fx: Vec<FxDesc>,
}
impl Default for Crack {
    fn default() -> Self {
        let (kind, sound, heavy_sound) = Default::default();
        Self { kind, sound, heavy_sound, heavy: 0.6, vol: 1.0, pitch: [0.92, 1.08], range: 60.0, fx: vec![] }
    }
}
#[derive(Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Impact {
    pub a: String,
    /// Leer = gleich, worauf es trifft
    pub b: String,
    pub sound: String,
    /// Klang ab dem Impuls `heavy` in Ns
    pub heavy_sound: String,
    pub heavy: f32,
    /// Langsamer ist nichts zu hören, m/s
    pub min: f32,
    /// Volle Lautstärke, m/s
    pub full: f32,
    pub vol: f32,
    pub pitch: [f32; 2],
    pub range: f32,
    /// So viele Sekunden liegen zwischen zwei Klängen dieser Regel
    pub every: f32,
    /// Teilchen bei voller Stärke
    pub fx: Vec<FxDesc>,
}
impl Default for Impact {
    fn default() -> Self {
        Self {
            a: String::new(),
            b: String::new(),
            sound: String::new(),
            heavy_sound: String::new(),
            heavy: 60.0,
            min: 0.7,
            full: 7.0,
            vol: 1.0,
            pitch: [0.9, 1.1],
            range: 35.0,
            every: 0.05,
            fx: vec![],
        }
    }
}
impl Impacts {
    /// `effects`: Jede Art von Teilchen ist ein Effekt daraus
    pub fn check(&self, effects: &Library) -> Result<()> {
        for i in &self.impact {
            ensure!(!i.a.is_empty(), "every [[impact]] needs 'a', the material of one side");
            ensure!(i.full > i.min, "'{}': full must be faster than min", i.a);
        }
        ensure!(self.breaks.iter().all(|b| !b.kind.is_empty()), "every [[break]] needs 'kind'");
        ensure!(self.collapse.iter().all(|c| c.mass > 0.0), "[[collapse]]: mass must be above 0 kg");
        let all = self.impact.iter().map(|i| (&i.a, &i.fx)).chain(self.breaks.iter().map(|b| (&b.kind, &b.fx)));
        let all = all.chain(self.collapse.iter().map(|c| (&c.kind, &c.fx)));
        for (n, f) in all.flat_map(|(n, fx)| fx.iter().map(move |f| (n, f))) {
            effects.get(&f.kind).with_context(|| format!("'{n}': fx"))?;
        }
        Ok(())
    }
    /// Alle Klänge, die hier vorkommen
    pub fn sounds(&self) -> impl Iterator<Item = &String> {
        let hit = self.impact.iter().flat_map(|i| [&i.sound, &i.heavy_sound]);
        let broke = self.breaks.iter().flat_map(|b| [&b.sound, &b.heavy_sound]);
        hit.chain(broke).chain(self.collapse.iter().map(|c| &c.sound)).filter(|s| !s.is_empty())
    }
    /// Regel für einen Einsturz: die für diesen Stoff oder diese Art, sonst die für alle
    pub(in crate::world) fn fall(&self, own: &str, kind: &str) -> Option<&Fall> {
        let find = |n: &str| self.collapse.iter().find(|c| c.kind == n);
        let own = Some(own).filter(|o| !o.is_empty()).and_then(find);
        own.or_else(|| find(kind)).or_else(|| find(""))
    }
    /// Regeln für zwei Stoffe: die für genau dieses Paar, sonst je eine für beide Seiten
    fn of(&self, a: &str, b: &str) -> Vec<usize> {
        let pair = |i: &Impact| (i.a == a && i.b == b) || (i.a == b && i.b == a);
        if let Some(k) = self.impact.iter().position(|i| !i.b.is_empty() && pair(i)) {
            return vec![k];
        }
        let any = |m: &str| self.impact.iter().position(|i| i.b.is_empty() && i.a == m && !m.is_empty());
        let mut out: Vec<usize> = any(a).into_iter().chain(any(b)).collect();
        out.dedup();
        out
    }
}

impl World {
    /// Aufpralle hörbar und sichtbar machen
    pub(super) fn ring(&mut self, touches: &[Contact]) {
        let table = self.yard.impacts.clone();
        if table.impact.is_empty() || touches.is_empty() {
            return;
        }
        self.yard.rang.resize(table.impact.len(), f64::MIN);
        let mut loud = 0;
        for t in touches {
            let (a, b) = (self.phys.rules.kind_name(t.a.kind), self.phys.rules.kind_name(t.b.kind));
            for k in table.of(a, b) {
                let r = &table.impact[k];
                let s = ((t.speed - r.min) / (r.full - r.min)).min(1.0);
                if s <= 0.0 || self.time < self.yard.rang[k] + f64::from(r.every) {
                    continue;
                }
                self.yard.rang[k] = self.time;
                let big = !r.heavy_sound.is_empty() && t.impulse >= r.heavy;
                let name = if big { &r.heavy_sound } else { &r.sound };
                let share = t.impulse / r.heavy.max(1.0);
                if loud < LOUD && !name.is_empty() {
                    loud += 1;
                    // Kleines klingt heller und leiser als Großes
                    let size = share.clamp(0.02, 1.0).powf(0.25);
                    let pitch = self.rng.range(r.pitch[0], r.pitch[1]) * (1.35 - 0.35 * size);
                    let (vol, range) = (r.vol * s.powf(0.7) * (0.35 + 0.65 * size), r.range);
                    self.audio.push(AudioCmd::Play { name: name.clone(), how: Ring::at(t.pos, vol, pitch, range) });
                }
                for f in &r.fx {
                    let n = (f.count as f32 * s * share.clamp(0.1, 1.5)).round() as u32;
                    if n > 0 {
                        self.puff(&FxDesc { pos: t.pos + f.pos, ..f.clone() }, n);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_exact_pair_beats_the_general_rules() {
        let t: Impacts = toml::from_str(
            "[[impact]]\na='wood'\n[[impact]]\na='stone'\n[[impact]]\na='stone'\nb='wood'\n[[impact]]\na='clay'",
        )
        .unwrap();
        assert_eq!(t.of("wood", "stone"), [2]);
        assert_eq!(t.of("wood", "clay"), [0, 3]);
        assert_eq!(t.of("clay", "earth"), [3]);
        assert!(t.of("", "earth").is_empty());
    }
}
