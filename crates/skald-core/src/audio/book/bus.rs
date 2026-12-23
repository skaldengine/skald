//! `[bus]` und `[snapshot]`: das Mischpult und seine gespeicherten Stellungen.
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use skald_sound::{
    dsp::Squeeze,
    gain,
    mixer::{BusDesc, DuckDesc, EqDesc},
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BusToml {
    pub volume: Option<f32>,
    /// Bus, in den dieser mündet
    pub parent: Option<String>,
    pub eq: Vec<EqDesc>,
    pub compress: Option<Squeeze>,
    pub duck: Vec<DuckToml>,
}
/// Leiser, solange `by` spielt
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DuckToml {
    pub by: String,
    #[serde(default = "amount")]
    pub amount: f32,
    #[serde(default = "over")]
    pub over: f32,
    #[serde(default = "attack")]
    pub attack: f32,
    #[serde(default = "release")]
    pub release: f32,
}
fn amount() -> f32 {
    -8.0
}
fn over() -> f32 {
    -45.0
}
fn attack() -> f32 {
    0.12
}
fn release() -> f32 {
    0.7
}
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SnapBus {
    pub volume: f32,
    pub cutoff: f32,
}
impl Default for SnapBus {
    fn default() -> Self {
        Self { volume: 0.0, cutoff: 20000.0 }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Snapshot {
    pub bus: BTreeMap<String, SnapBus>,
    /// Übergang in Sekunden
    pub fade: f32,
}
impl Default for Snapshot {
    fn default() -> Self {
        Self { bus: BTreeMap::new(), fade: 0.5 }
    }
}
/// Name, Eltern, dB, was mit `slow` und `water` dumpf wird
const BUILT_IN: [(&str, &str, bool); 6] = [
    ("space", "master", true),
    ("effects", "master", true),
    ("ambience", "master", true),
    ("voice", "master", false),
    ("music", "master", false),
    ("interface", "master", false),
];
/// Das ganze Pult, Eltern vor Kindern
#[derive(Clone, Debug, Default)]
pub struct Desk {
    pub buses: Vec<BusDesc>,
    pub snapshots: BTreeMap<String, (f32, Vec<(usize, SnapBus)>)>,
}
impl Desk {
    pub fn bus(&self, n: &str) -> Result<usize> {
        self.buses.iter().position(|b| b.name == n).with_context(|| {
            let have: Vec<_> = self.buses.iter().map(|b| b.name.as_str()).collect();
            format!("there is no bus '{n}'. Available: {}", have.join(", "))
        })
    }
    pub(super) fn build(mut own: BTreeMap<String, BusToml>, snaps: BTreeMap<String, Snapshot>) -> Result<Self> {
        for (n, parent, _) in BUILT_IN {
            let b = own.entry(n.into()).or_default();
            b.parent.get_or_insert_with(|| parent.into());
        }
        let master = own.remove("master").unwrap_or_default();
        let space = own.remove("space").unwrap_or_default();
        // Der Raumklang sammelt von allen anderen, er steht deshalb gleich hinter dem Ausgang
        let mut order = vec![("master".to_string(), master), ("space".to_string(), space)];
        while !own.is_empty() {
            let ready: Vec<String> = own
                .iter()
                .filter(|(_, b)| {
                    let p = b.parent.as_deref().unwrap_or("master");
                    order.iter().any(|(n, _)| n == p)
                })
                .map(|(n, _)| n.clone())
                .collect();
            if ready.is_empty() {
                let (n, b) = own.first_key_value().unwrap();
                let p = b.parent.as_deref().unwrap_or("master");
                if own.contains_key(p) {
                    bail!("[bus.{n}]: the parents form a circle");
                }
                bail!("[bus.{n}]: there is no bus '{p}' to be its parent");
            }
            order.extend(ready.into_iter().map(|n| own.remove_entry(&n).unwrap()));
        }
        let names: Vec<String> = order.iter().map(|o| o.0.clone()).collect();
        let index = |of: &str, n: &str| {
            names.iter().position(|x| x == n).with_context(|| format!("[bus.{of}]: there is no bus '{n}'"))
        };
        let mut buses = vec![];
        for (n, b) in order {
            let duck = b.duck.iter().map(|d| {
                let by = index(&n, &d.by)?;
                Ok(DuckDesc { by, amount: d.amount, over: d.over, attack: d.attack, release: d.release })
            });
            buses.push(BusDesc {
                parent: index(&n, b.parent.as_deref().unwrap_or("master"))?,
                gain: gain(b.volume.unwrap_or(0.0)),
                duck: duck.collect::<Result<_>>()?,
                eq: b.eq,
                squeeze: b.compress,
                name: n,
            });
        }
        let mut d = Self { buses, snapshots: BTreeMap::new() };
        for (n, cutoff, volume) in [("slow", 700.0, 0.0), ("water", 420.0, -4.0)] {
            let all = BUILT_IN.iter().filter(|b| b.2);
            let v = all.map(|b| Ok((d.bus(b.0)?, SnapBus { volume, cutoff }))).collect::<Result<_>>()?;
            d.snapshots.insert(n.into(), (0.15, v));
        }
        for (n, s) in snaps {
            let v = s.bus.iter().map(|(b, s)| Ok((d.bus(b)?, *s))).collect::<Result<_>>();
            d.snapshots.insert(n.clone(), (s.fade, v.with_context(|| format!("[snapshot.{n}]"))?));
        }
        Ok(d)
    }
}
