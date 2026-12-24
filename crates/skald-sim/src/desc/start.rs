//! `[[start.…]]`: was am Anfang steht.
use super::SimDesc;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StartDesc {
    pub road: Vec<StartRoad>,
    pub building: Vec<StartBuilding>,
    pub zone: Vec<StartZone>,
    /// Teile einer Fabrik, einzeln und als Linie
    pub part: Vec<StartPart>,
    pub run: Vec<StartRoad>,
    pub town: Option<StartTown>,
    /// Geld der Stadt
    pub money: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StartRoad {
    pub kind: String,
    pub points: Vec<[f32; 2]>,
}
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StartBuilding {
    pub kind: String,
    pub pos: [f32; 2],
    /// Fehlt sie, rückt das Haus an die nächste Straße. Sonst steht es genau hier
    pub yaw: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StartZone {
    pub kind: String,
    pub area: Vec<[f32; 2]>,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StartPart {
    pub kind: String,
    pub pos: [f32; 2],
    #[serde(default, skip_serializing_if = "is_zero")]
    pub yaw: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub recipe: String,
    /// Nur diese Ware
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub only: String,
}
fn is_zero(v: &f32) -> bool {
    *v == 0.0
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StartTown {
    /// In den Zonen bauen, bis dieser Anteil der Menschen eine Wohnung hat
    pub fill: f32,
}
impl StartDesc {
    pub(super) fn join(&mut self, o: Self) -> Result<()> {
        self.road.extend(o.road);
        self.building.extend(o.building);
        self.zone.extend(o.zone);
        self.part.extend(o.part);
        self.run.extend(o.run);
        ensure!(self.town.is_none() || o.town.is_none(), "[start.town] exists twice");
        self.town = self.town.take().or(o.town);
        self.money = self.money.or(o.money);
        Ok(())
    }
    pub(super) fn check(&self, d: &SimDesc) -> Result<()> {
        for r in &self.road {
            ensure!(d.road.contains_key(&r.kind), "[[start.road]]: there is no [road.{}]", r.kind);
            ensure!(r.points.len() > 1, "[[start.road]]: a street needs at least two points");
        }
        for b in &self.building {
            ensure!(d.building.contains_key(&b.kind), "[[start.building]]: there is no [building.{}]", b.kind);
        }
        for z in &self.zone {
            let known = z.kind == "none" || d.zone.contains_key(&z.kind);
            ensure!(known, "[[start.zone]]: there is no [zone.{}]. none clears an area", z.kind);
            ensure!(z.area.len() > 2, "[[start.zone]]: an area needs at least three corners");
        }
        for p in &self.part {
            let what = format!("[[start.part]] {}", p.kind);
            ensure!(d.part.contains_key(&p.kind), "[[start.part]]: there is no [part.{}]", p.kind);
            let known = p.recipe.is_empty() || d.part[&p.kind].recipes.contains(&p.recipe);
            ensure!(known, "{what}: '{}' is none of its recipes", p.recipe);
            ensure!(p.only.is_empty() || d.goods.contains_key(&p.only), "{what}: there is no [goods.{}]", p.only);
        }
        for r in &self.run {
            let line = d.part.get(&r.kind).is_some_and(|p| p.is.is_line());
            ensure!(line, "[[start.run]]: there is no belt, pipe, rail or pole [part.{}]", r.kind);
            ensure!(r.points.len() > 1, "[[start.run]]: a line needs at least two points");
        }
        Ok(())
    }
}
