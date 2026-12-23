//! `sim` für viele auf einmal: ganze Spalten als Puffer und die Schichten des Bodens.
use super::{
    R,
    access::V3,
    error::{bad, err},
    sim::{SimU, free, living},
    sim_net::rule,
};
use crate::sim::Living;
use glam::Vec2;
use mlua::{Buffer, UserDataMethods};
use skald_sim::{Ask, rule::CELLS, table::Data};

pub(super) fn columns<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("column", |lua, _, (kind, formula): (String, String)| {
        let v = living(lua, |l, _| {
            let a = Ask::new(&l.sim.stage, "sum", &kind, Some(&formula), None).map_err(err)?;
            Ok(l.sim.stage.values(&a))
        })?;
        Ok((lua.create_buffer(bytemuck::cast_slice::<f32, u8>(&v))?, v.len()))
    });
    m.add_method("write", |lua, _, (kind, field, b): (String, String, Buffer)| {
        rule(lua, |l, _| {
            let t = l.sim.table(&kind).map_err(err)?;
            let c = free(l, t, &field)?;
            let bytes = b.to_vec();
            let n = l.sim.stage.tables[t].rows();
            if bytes.len() != n * 4 {
                return bad(format!("the buffer has {} bytes, '{kind}' has {n} rows of 4 bytes", bytes.len()));
            }
            let new = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            match &mut l.sim.stage.tables[t].cols[c].data {
                Data::F(v) => v.iter_mut().zip(new).for_each(|(v, x)| *v = x),
                Data::U(v) => v.iter_mut().zip(new).for_each(|(v, x)| *v = x.max(0.0) as u32),
            }
            Ok(())
        })
    });
}
pub(super) fn ground<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("layer", |lua, _, (name, p): (String, V3)| {
        living(lua, |l, _| {
            let c = layer(l, &name)?;
            let s = &l.sim.stage;
            Ok(s.ground.smooth(s.tables[CELLS].f(c), Vec2::new(p.0.x, p.0.z)))
        })
    });
    m.add_method("paint", |lua, _, (name, p, r, v): (String, V3, f32, f32)| {
        rule(lua, |l, _| {
            layer(l, &name)?;
            let (c, g) = (free(l, CELLS, &name)?, l.sim.stage.ground);
            let to = l.sim.stage.tables[CELLS].f_mut(c);
            let at = Vec2::new(p.0.x, p.0.z);
            g.within(at, r.max(g.cell * 0.71)).for_each(|(c, _)| to[c] = v);
            Ok(())
        })
    });
}
fn layer(l: &Living, name: &str) -> R<usize> {
    let t = &l.sim.stage.tables[CELLS];
    let have = || t.cols.iter().map(|c| &c.name[..]).collect::<Vec<_>>().join(", ");
    t.col(name).map_or_else(|| bad(format!("there is no layer '{name}'. Known: {}", have())), Ok)
}
