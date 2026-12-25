//! 2D: Karten lesen und ändern, Wege über Kacheln, Strahlen, Körper in einem Rechteck, Gelenke.
use super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, handle},
    error::{bad, err},
    flat::{CanvasU, plane},
};
use crate::{flat::Placed, world::World};
use glam::Vec2;
use mlua::{Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;
use skald_scene::flat2d::{
    JointDesc,
    tiles::{TileMap, Walk, way},
};

fn v3(p: Vec2) -> V3 {
    V3(p.extend(0.0))
}

/// `canvas:map("name")`. Alle Stellen in Metern, wie überall
pub(super) struct MapU(usize);
impl MapU {
    fn with<T>(&self, lua: &Lua, f: impl FnOnce(&mut TileMap) -> R<T>) -> R<T> {
        attempt(lua, |w| match plane(w)?.stage.maps.get_mut(self.0) {
            Some(p) => f(&mut p.map),
            None => bad("this map no longer exists"),
        })
    }
}
impl UserData for MapU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        // Breite einer Kachel, dazu Breite und Höhe
        f.add_field_method_get("tile", |lua, t| t.with(lua, |m| Ok(m.tile)));
        f.add_field_method_get("cell", |lua, t| t.with(lua, |m| Ok(v3(m.grid.cell))));
        f.add_field_method_get("name", |lua, t| t.with(lua, |m| Ok(m.name.clone())));
        // Linke untere und rechte obere Ecke
        f.add_field_method_get("low", |lua, t| t.with(lua, |m| Ok(v3(m.pos))));
        f.add_field_method_get("high", |lua, t| t.with(lua, |m| Ok(v3(m.high()))));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("get", |lua, t, at: V3| {
            t.with(lua, |m| {
                let (x, y) = m.find(at.0.truncate());
                Ok(m.name_at(x, y).map(String::from))
            })
        });
        // Ohne Namen ist die Stelle danach leer
        m.add_method("set", |lua, t, (at, n): (V3, Option<String>)| {
            t.with(lua, |m| {
                let (x, y) = m.find(at.0.truncate());
                m.set(x, y, n.as_deref()).map_err(err)
            })
        });
        // Mitte der Kachel an dieser Stelle
        m.add_method("middle", |lua, t, at: V3| {
            t.with(lua, |m| {
                let (x, y) = m.find(at.0.truncate());
                Ok(v3(m.middle(x, y)))
            })
        });
        // Mitten der Nachbarn: vier Seiten eines Quadrats oder einer Raute, sechs eines Sechsecks
        m.add_method("around", |lua, t, at: V3| {
            t.with(lua, |m| {
                let (x, y) = m.find(at.0.truncate());
                let (n, count) = m.grid.around(x, y, m.h as i32);
                let own = |c: &(i32, i32)| c.0 >= 0 && c.1 >= 0 && c.0 < m.w as i32 && c.1 < m.h as i32;
                let sides = n[..count].iter().step_by(if count == 8 { 2 } else { 1 });
                Ok(sides.filter(|c| own(*c)).map(|c| v3(m.middle(c.0, c.1))).collect::<Vec<_>>())
            })
        });
        // Mitten aller Kacheln mit diesem Merkmal
        m.add_method("all", |lua, t, tag: String| {
            t.with(lua, |m| Ok(m.tagged(&tag).map(|(x, y)| v3(m.middle(x, y))).collect::<Vec<_>>()))
        });
    }
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct WayOpts {
    /// Von der Seite: so hoch und so weit springt er, in Metern
    up: Option<f32>,
    far: Option<f32>,
}
fn path(w: &mut World, from: Vec2, to: Vec2, o: &WayOpts) -> R<Option<Vec<V3>>> {
    let p = plane(w)?;
    let maps: Vec<&TileMap> = p.grounds().map(|m: &Placed| &m.map).collect();
    let Some(first) = maps.first() else { return bad("canvas:way needs a [[map]]") };
    let tiles = |v: Option<f32>, or: f32, one: f32| (v.unwrap_or(or) / one).floor().clamp(0.0, 64.0) as i32;
    let cell = first.grid.cell;
    let how = match p.desc.canvas.gravity == 0.0 {
        true => Walk::Free,
        false => Walk::Side { up: tiles(o.up, 2.0, cell.y), far: tiles(o.far, 3.0, cell.x) },
    };
    // Was sich bewegt, ist gleich woanders
    let still = p.stage.solids.live.iter().filter(|s| s.drift == Vec2::ZERO && !s.one_way);
    let things: Vec<(Vec2, Vec2)> = still.map(|s| (s.min, s.max)).collect();
    Ok(way(&maps, how, from, to, &things).map(|v| v.into_iter().map(v3).collect()))
}

pub(super) fn methods<M: UserDataMethods<CanvasU>>(m: &mut M) {
    m.add_method("map", |lua, _, n: Option<String>| {
        attempt(lua, |w| {
            let all = &plane(w)?.stage.maps;
            let is = |p: &Placed| n.as_ref().is_none_or(|n| p.map.name == *n);
            match all.iter().position(is) {
                Some(i) => Ok(MapU(i)),
                None => bad(format!("there is no [[map]] named '{}'", n.clone().unwrap_or_default())),
            }
        })
    });
    // Weg über die Kacheln als Liste von Stellen, nil = keiner
    m.add_method("way", |lua, _, (from, to, o): (V3, V3, Option<Table>)| {
        let o: WayOpts = super::access::table_or(lua, o)?;
        attempt(lua, |w| path(w, from.0.truncate(), to.0.truncate(), &o))
    });
    // Dinge in einem Rechteck: Mitte, Größe, Merkmal
    m.add_method("within", |lua, _, (mid, size, tag): (V3, V3, Option<String>)| {
        let (m, h) = (mid.0.truncate(), size.0.truncate() * 0.5);
        let ids = with(lua, |w| w.within(m - h, m + h, tag.as_deref()))?;
        ids.into_iter().map(|i| handle(lua, i)).collect::<R<Vec<_>>>()
    });
    // Ist diese Fläche frei von allem Festen? Mitte, Größe
    m.add_method("free", |lua, _, (mid, size, but): (V3, V3, Option<Ent>)| {
        let (m, h) = (mid.0.truncate(), size.0.truncate() * 0.5);
        attempt(lua, |w| Ok(plane(w)?.stage.solids.hit(m - h, m + h, but.map_or(0, |e| e.0)).is_none()))
    });
    m.add_method("join", |lua, _, t: Table| {
        let d: JointDesc = lua.from_value(Value::Table(t))?;
        attempt(lua, |w| w.join2(&d).map_err(err))
    });
    // Alle Gelenke eines Dings lösen
    m.add_method("cut", |lua, _, e: Ent| {
        attempt(lua, |w| {
            plane(w)?.space.cut(e.0);
            Ok(())
        })
    });
}
/// `world:ray` in einer 2D-Szene
pub(super) fn ray(lua: &Lua, from: V3, dir: V3, max: f32, but: u32) -> R<Option<Table>> {
    let hit = with(lua, |w| w.ray2(from.0.truncate(), dir.0.truncate(), max, but))?;
    let Some((pos, normal, dist, id)) = hit else { return Ok(None) };
    let t = lua.create_table()?;
    t.set("pos", v3(pos))?;
    t.set("normal", v3(normal))?;
    t.set("dist", dist)?;
    if id != 0 {
        t.set("entity", handle(lua, id)?)?;
    }
    Ok(Some(t))
}
