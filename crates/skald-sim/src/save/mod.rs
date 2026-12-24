//! Spielstände: vorn, was es gibt, dahinter die Spalten. Ein neueres Spiel darf andere Felder und Häuser haben:
//! Zugeordnet wird nach Namen, siehe `read.rs`.
mod factory;
pub(crate) mod pack;
mod read;
mod town;

use crate::{
    Sim,
    ground::{Ground, LAYERS},
    table::{Data, Type},
};
use anyhow::Result;
use factory::FactoryHead;
use pack::{Raw, pack};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use town::TownHead;

/// Zählt hoch, wenn ältere Programme den Spielstand nicht mehr verstünden
const FORMAT: u32 = 3;

#[derive(Serialize, Deserialize)]
struct Head {
    /// Bis 2 stand hier nichts
    #[serde(default)]
    format: u32,
    tick: u32,
    clock: [f32; 3],
    seed: u64,
    /// Sekunden je Schritt und je Tag
    #[serde(default)]
    time: Option<[f32; 2]>,
    /// Ecke, Kantenlänge und Zahl der Zellen
    #[serde(default)]
    ground: Option<([f32; 2], f32, usize, usize)>,
    #[serde(default)]
    wind: Option<[f32; 2]>,
    /// Nur was ein Skript geändert hat: Für alles andere gilt, was heute in der Datei steht
    params: BTreeMap<String, f32>,
    tables: Vec<Sheet>,
    /// Ziel und Zahl je Befehl
    orders: Vec<Option<([f32; 2], u32)>>,
    series: (u32, u32, usize, BTreeMap<String, Vec<f32>>),
    town: Option<TownHead>,
    #[serde(default)]
    factory: Option<FactoryHead>,
}
#[derive(Serialize, Deserialize)]
struct Sheet {
    name: String,
    rows: usize,
    free: usize,
    columns: Vec<(String, Vec<String>)>,
}
impl Sim {
    pub fn save(&self) -> Result<Vec<u8>> {
        self.pack(false)
    }
    /// Mit dem Boden, für einen anderen Rechner: Dessen Landschaft könnte in der letzten Stelle anders ausfallen
    pub(crate) fn save_whole(&self) -> Result<Vec<u8>> {
        self.pack(true)
    }
    fn pack(&self, whole: bool) -> Result<Vec<u8>> {
        // Erst nur, wo alles liegt. Kopiert, sortiert und gepackt wird auf allen Kernen
        let mut body = vec![];
        let mut tables = vec![];
        for (i, t) in self.stage.tables.iter().enumerate() {
            let skip = if i == 0 && !whole { LAYERS } else { 0 };
            body.extend([Raw::Short(t.turns()), Raw::Word(t.live()), Raw::Word(t.frees())]);
            body.extend(t.cols[skip..].iter().map(|c| match &c.data {
                Data::F(v) => Raw::Real(v),
                Data::U(v) => Raw::Word(v),
            }));
            let words = |c: &crate::table::Column| match &c.kind {
                Type::Choice(w) => w.to_vec(),
                _ => vec![],
            };
            let columns = t.cols[skip..].iter().map(|c| (c.name.clone(), words(c))).collect();
            tables.push(Sheet { name: t.name.clone(), rows: t.rows(), free: t.frees().len(), columns });
        }
        let (town, points) = self.town.as_ref().map(TownHead::of).unzip();
        let points = points.unwrap_or_default();
        points.iter().for_each(|p| body.push(Raw::Real(p)));
        let (every, since, len, all) = self.series.parts();
        let (g, t) = (self.stage.ground, &self.clock.desc);
        let head = Head {
            format: FORMAT,
            tick: self.clock.tick,
            clock: self.clock.state(),
            seed: self.stage.seed,
            time: Some([t.tick, t.day]),
            ground: Some((g.from.into(), g.cell, g.w, g.h)),
            wind: Some(self.wind.into()).filter(|_| self.wind.is_finite()),
            params: self.stage.params.iter().filter(|p| self.desc.param.get(&p.0) != Some(&p.1)).cloned().collect(),
            orders: self.orders.iter().map(|o| o.as_ref().map(|o| (o.to.into(), o.many))).collect(),
            series: (every, since, len, all.clone()),
            tables,
            town,
            factory: self.factory.as_ref().map(FactoryHead::of),
        };
        let head = serde_json::to_vec(&head)?;
        let size = (head.len() as u32).to_le_bytes();
        let mut all = vec![Raw::Text(&size), Raw::Text(&head)];
        all.extend(body);
        pack(&all)
    }
}
impl Head {
    fn ground(&self) -> Option<Ground> {
        self.ground.map(|(from, cell, w, h)| Ground { from: from.into(), cell, w, h })
    }
}

#[cfg(test)]
mod tests {
    use super::{pack::Body, *};
    use crate::{Flat, SimDesc};
    use serde_json::{Value, json};
    /// Denselben Spielstand mit einem anderen Kopf
    fn again(b: &[u8], change: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut body = Body::unpack(b).unwrap();
        let n = u32::from_le_bytes(body.text(4).unwrap().try_into().unwrap()) as usize;
        let mut head: Value = serde_json::from_slice(body.text(n).unwrap()).unwrap();
        let sheets: Vec<Sheet> = serde_json::from_value(head["tables"].clone()).unwrap();
        let mut all = vec![];
        for s in sheets {
            let sizes = [s.rows, s.rows, s.free].into_iter().chain(s.columns.iter().map(|_| s.rows));
            all.extend(sizes.map(|n| body.column(n).unwrap()));
        }
        change(&mut head);
        let head = serde_json::to_vec(&head).unwrap();
        let size = (head.len() as u32).to_le_bytes();
        let front = [Raw::Text(&size), Raw::Text(&head)];
        pack(&front.into_iter().chain(all.iter().map(|c| Raw::Word(c))).collect::<Vec<_>>()).unwrap()
    }
    #[test]
    fn older_saves_open_and_newer_ones_say_so() {
        let text = "[ground]\narea = [-40, -40, 40, 40]\n[layer.grass]\nstart = 0.5\n[kind.hare]\nstart = 60\nspeed = 3\n\
                    [[rule]]\nfor = \"hare\"\ngo = \"wander()\"";
        let d = SimDesc::read(&[("a.toml".into(), text.into())], &[]).unwrap();
        let mut a = Sim::new(d.clone(), &Flat, 4).unwrap();
        (0..90).for_each(|_| a.step());
        let b = a.save().unwrap();
        let old = again(&b, |h| {
            let h = h.as_object_mut().unwrap();
            for k in ["format", "time", "ground", "wind"] {
                h.remove(k).unwrap();
            }
        });
        let mut o = Sim::load(d.clone(), &Flat, &old).unwrap();
        assert!(o.lost.is_empty(), "{:?}", o.lost);
        for _ in 0..50 {
            assert_eq!(a.checksum(), o.checksum());
            a.step();
            o.step();
        }
        let new = again(&b, |h| h["format"] = json!(FORMAT + 1));
        let why = Sim::load(d, &Flat, &new).map(|_| ()).unwrap_err().to_string();
        assert!(why.contains("newer version"), "{why}");
    }
}
