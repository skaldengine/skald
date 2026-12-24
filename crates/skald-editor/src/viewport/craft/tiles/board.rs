//! Welche Karte gerade bemalt wird, und was dafür nötig ist.
use super::{
    field::Field,
    grid::{EMPTY, Grid},
};
use crate::{beside, editor::Cx};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use skald_core::{flat::Laid, scene::flat2d::tiles::MapDesc};
use skald_edit::{Info, ThingId};
use std::{collections::BTreeMap, sync::Arc};

pub struct Board {
    pub map: ThingId,
    pub laid: Arc<Laid>,
    /// Zeichen, die für ein Prefab stehen
    pub things: BTreeMap<String, String>,
    pub grid: Grid,
    pub field: Field,
    /// Punkte ihrer Bilder je Meter
    pub texels: f32,
    /// `parallax` ihrer Ebene
    pub pace: Vec2,
}
impl Board {
    pub fn knows(&self, c: char) -> bool {
        c == EMPTY || self.laid.set.by_key(c).is_some() || self.things.keys().any(|k| k.starts_with(c))
    }
    pub fn first(&self) -> Option<char> {
        self.laid.set.tiles.iter().find_map(|t| t.key)
    }
}
/// Alle Tabellen einer Art in dieser 2D-Szene
pub fn all(cx: &mut Cx, key: &str) -> Vec<Info> {
    cx.ed.docs.list().iter().filter(|i| beside::flat(i) && i.key == key).cloned().collect()
}
/// Ebene, auf der eine Karte liegt
pub fn layer_of(cx: &Cx, map: ThingId) -> String {
    let l = cx.ed.docs.p.get(map, "layer").and_then(|l| l.as_str().map(String::from));
    l.filter(|l| !l.is_empty()).unwrap_or_else(|| "main".into())
}
/// Die eingestellte, sonst die gewählte, sonst die auf der Spielebene
pub fn map(cx: &mut Cx) -> Option<ThingId> {
    let all: Vec<ThingId> = all(cx, "map").iter().map(|i| i.id).collect();
    let set = cx.ed.look.craft.tiles.map;
    let chosen = cx.ed.select.primary().map(|i| i.thing);
    let near = [set, chosen].into_iter().flatten().find(|i| all.contains(i));
    near.or_else(|| all.iter().copied().find(|i| layer_of(cx, *i) == "main")).or(all.first().copied())
}
pub fn board(cx: &mut Cx) -> Result<Board> {
    ensure!(cx.ed.look.flat, "Tiles belong to 2D scenes, those with a [canvas]");
    let id = map(cx).context("This scene has no [[map]] yet. Make one on the left of the picture")?;
    let d: MapDesc = cx.ed.docs.p.typed(id)?;
    ensure!(d.file.is_empty(), "This map comes from {}. Change it there, or give the [[map]] its own rows", d.file);
    let live = cx.live.as_ref().context("The scene is not running")?;
    let w = live.game.world.borrow();
    let p = w.flat.as_ref().context("The scene is still loading")?;
    let laid = p.shelf.tiles(&d.tiles)?;
    let texels = laid.set.texels.unwrap_or(p.desc.canvas.texels);
    let net = laid.set.grid.scaled(1.0 / texels);
    let pace = p.desc.layer(&d.layer).map(|l| Vec2::from(p.desc.layers[l].parallax.both()))?;
    let grid = Grid::read(&d.rows);
    let field = Field { net, base: d.pos.into(), size: grid.size() };
    Ok(Board { map: id, laid, things: d.things, grid, field, texels, pace })
}
