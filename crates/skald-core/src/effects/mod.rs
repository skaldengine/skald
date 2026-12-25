//! Effekte als Text: `effects/<name>.toml` im Spiel, dazu die Bibliothek der Engine in `crates/skald-core/effects`.
//! Gleicher Name im Spiel geht vor. Was daraus gerade läuft, steht in `fx/source.rs`.
mod around;
mod desc;
mod kind;
mod library;
mod load;
#[cfg(test)]
mod tests;

pub use around::{FlowDesc, GlowDesc, LampsDesc, NoiseDesc, PushDesc, VolumeDesc};
pub use desc::{EffectDesc, EmitterDesc, Hit, InFlow, InWater, LookName, Shape, When};
pub use load::Load;

use crate::assets::Assets;
use anyhow::{Context, Result, ensure};
use library::LIBRARY;
use skald_render::{Hook, PALETTE, Shelf};
use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

#[derive(Clone, Debug, Default)]
pub struct Library(BTreeMap<String, Arc<EffectDesc>>);

fn built_in() -> &'static BTreeMap<String, Arc<EffectDesc>> {
    static ALL: OnceLock<BTreeMap<String, Arc<EffectDesc>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let read = |(n, t): &(&str, &str)| {
            let d = toml::from_str(t).unwrap_or_else(|e| panic!("the engine's effects/{n}.toml: {e}"));
            (n.to_string(), Arc::new(d))
        };
        LIBRARY.iter().map(read).collect()
    })
}

impl EffectDesc {
    /// Siehe [`Library::fit`]
    pub fn fit(&self, shelf: &Shelf) -> Result<()> {
        self.emitter.iter().try_for_each(|e| {
            shelf.fits(Hook::Particle, &e.shader, &e.values).with_context(|| format!("[[emitter]] '{}'", e.name))
        })
    }
}
/// Name und Text aller Effekte, die die Engine mitbringt
pub fn built_in_texts() -> &'static [(&'static str, &'static str)] {
    LIBRARY
}

impl Library {
    /// Nur, was die Engine mitbringt
    pub fn plain() -> Self {
        Self(built_in().clone())
    }
    pub fn load(a: &Assets) -> Result<Self> {
        let mut l = Self::plain();
        for n in a.list("effects", "toml") {
            let file = format!("effects/{n}.toml");
            if let Some(by) = a.packs.owner(&a.packs.path(&file)?).filter(|_| l.0.contains_key(&n)) {
                a.packs.may_replace("effects", &n, by)?;
            }
            let d: EffectDesc = a.toml(&file)?;
            l.0.insert(n, Arc::new(d));
        }
        l.check()?;
        Ok(l)
    }
    pub fn find(&self, n: &str) -> Option<&Arc<EffectDesc>> {
        self.0.get(n)
    }
    pub fn get(&self, n: &str) -> Result<&Arc<EffectDesc>> {
        self.find(n).with_context(|| {
            crate::tally::add("unknown effect", 1);
            let have: Vec<_> = self.0.keys().map(String::as_str).collect();
            format!("There is no effect '{n}'. Write effects/{n}.toml or use one of these: {}", have.join(", "))
        })
    }
    /// Modelle, die einer der Effekte wirft
    pub fn models(&self) -> impl Iterator<Item = &String> {
        self.0.values().flat_map(|d| &d.emitter).map(|e| &e.model).filter(|m| !m.is_empty())
    }
    /// Fassung eines Effekts für eine Oberfläche: `bullet` auf `wood` ist `bullet_wood`, sonst der einer verwandten
    /// Oberfläche, sonst `bullet` selbst
    pub fn on(&self, n: &str, surface: &str) -> String {
        let near = match surface {
            "brick" | "plaster" => "stone",
            "gravel" | "grass" => "earth",
            "leaves" => "grass",
            _ => surface,
        };
        let all = [surface, near].map(|s| format!("{n}_{s}"));
        all.into_iter().find(|n| self.0.contains_key(n)).unwrap_or_else(|| n.into())
    }
    /// Im laufenden Spiel ersetzen, für `skald set effect.…`
    pub fn put(&mut self, n: &str, d: EffectDesc) -> Result<()> {
        let mut new = self.clone();
        new.0.insert(n.into(), Arc::new(d));
        new.check()?;
        *self = new;
        Ok(())
    }
    /// Gibt es die Shader des Spiels, die diese Effekte nennen, und kennen sie die Werte?
    pub fn fit(&self, shelf: &Shelf) -> Result<()> {
        self.0.iter().try_for_each(|(n, d)| d.fit(shelf).with_context(|| format!("effects/{n}.toml")))
    }
    fn check(&self) -> Result<()> {
        for (n, d) in &self.0 {
            self.check_one(d).with_context(|| format!("effects/{n}.toml"))?;
        }
        Ok(())
    }
    fn check_one(&self, d: &EffectDesc) -> Result<()> {
        let some = !d.emitter.is_empty() || !d.volume.is_empty() || d.light.is_some() || d.push.is_some();
        ensure!(some, "an effect needs at least one [[emitter]], a [[volume]], a [push] or a [light]");
        ensure!((0.0..=50.0).contains(&d.ignites), "ignites is a distance in metres, from 0 to 50");
        if let Some(f) = &d.flow {
            f.check().context("[flow]")?;
        }
        if let Some(p) = &d.push {
            ensure!(p.radius > 0.0 && p.life > 0.0, "[push]: radius and life have to be above 0");
        }
        let late = [d.push.as_ref().map_or(0.0, |p| p.delay), d.light.as_ref().map_or(0.0, |l| l.delay)];
        ensure!(late.iter().all(|v| *v >= 0.0), "delay counts seconds from the start and must not be negative");
        for v in &d.volume {
            ensure!(!v.file.is_empty(), "a [[volume]] needs file, the name of a file in volumes/ without .vol");
            ensure!(
                v.height > 0.0 && v.seconds > 0.0,
                "[[volume]] '{}': height and seconds have to be above 0",
                v.file
            );
        }
        for (i, e) in d.emitter.iter().enumerate() {
            let at = if e.name.is_empty() { format!("[[emitter]] no. {}", i + 1) } else { format!("'{}'", e.name) };
            ensure!(e.rate >= 0.0 && e.rate <= 60_000.0, "{at}: rate has to be between 0 and 60000");
            ensure!((0.0..=1000.0).contains(&e.per_metre), "{at}: per_metre has to be between 0 and 1000");
            ensure!(e.palette.len() <= PALETTE, "{at}: palette holds {PALETTE} colors at most");
            ensure!(e.life[0] > 0.0 && e.life[1] >= e.life[0], "{at}: life needs two rising numbers above 0");
            ensure!(e.size[0] > 0.0 && e.size[1] >= e.size[0], "{at}: size needs two rising numbers above 0");
            ensure!((0.0..=1.0).contains(&e.follow), "{at}: follow is a part of the movement, from 0 to 1");
            ensure!((0.0..=5.0).contains(&e.trail), "{at}: trail has to be between 0 and 5 seconds");
            ensure!(e.pull_range >= 0.0, "{at}: pull_range must not be negative, 0 = everywhere");
            ensure!(!e.sink || e.pull != 0.0, "{at}: sink needs a pull, or nothing arrives at the centre");
            ensure!(e.model.is_empty() || e.child.is_empty(), "{at}: a particle with a model cannot have a child");
            let bends = matches!(e.look, LookName::Haze | LookName::Shock) || !e.model.is_empty();
            ensure!(
                e.shader.is_empty() || !bends,
                "{at}: a shader draws the particle, that does not go together with a model or the look haze or shock"
            );
            ensure!(
                !e.look.lies() || e.hit == Hit::None,
                "{at}: this look lies in the plane of its source and cannot hit anything, leave out `hit`"
            );
            ensure!(
                (10.0..=360.0).contains(&e.sweep.abs()),
                "{at}: sweep goes from 10 to 360 degrees, or from -10 to -360"
            );
            let few = e.light.as_ref().is_none_or(|l| (1..=16).contains(&l.count) && l.range > 0.0);
            ensure!(few, "{at}: light needs a count from 1 to 16 and a range above 0");
            let rise = |v: &[f32]| v.windows(2).all(|w| w[0] <= w[1]);
            let (g, c): (Vec<f32>, Vec<f32>) =
                (e.grow.iter().map(|k| k[0]).collect(), e.colors.iter().map(|k| k[0]).collect());
            ensure!(rise(&g) && rise(&c), "{at}: the first numbers in grow and colors have to rise from 0 to 1");
            if !e.child.is_empty() {
                let c = self.get(&e.child).with_context(|| format!("{at}, child"))?;
                let plain = c.emitter.iter().all(|x| x.child.is_empty());
                ensure!(plain, "{at}: the child '{}' must not have a child of its own", e.child);
                ensure!(c.emitter.iter().any(|x| x.burst > 0), "{at}: the child '{}' needs a burst", e.child);
            }
        }
        Ok(())
    }
}
