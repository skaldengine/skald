use super::Deed;
use crate::{
    Sim,
    table::{Data, X, Z},
};
use anyhow::{Result, ensure};

impl Sim {
    pub(super) fn real(&self, d: &Deed) -> Result<()> {
        let place = |v: &[u32]| v.iter().all(|v| f32::from_bits(*v).is_finite());
        let (good, what) = match d {
            Deed::Set { table, col, v, .. } => (self.takes(*table, *col, &[*v]), self.called(*table, *col)),
            Deed::Write { table, col, vals, .. } => (self.takes(*table, *col, vals), self.called(*table, *col)),
            Deed::Spawn { table, at, yaw, vals } => {
                let odd = vals.iter().find(|(col, v)| !self.takes(*table, *col, &[*v]));
                match odd {
                    Some((col, _)) => (false, self.called(*table, *col)),
                    None => (place(at) && place(&[*yaw]), "the place of something new".into()),
                }
            }
            Deed::Paint { at, r, v, .. } => {
                (place(at) && place(&[*r]) && !f32::from_bits(*v).is_nan(), "a circle or its value".into())
            }
            Deed::Param { k, v } => {
                let name = self.stage.params.get(*k as usize).map_or("a value", |p| p.0.as_str());
                (!f32::from_bits(*v).is_nan(), format!("'{name}'"))
            }
            Deed::Money(v) => (f64::from_bits(*v).is_finite(), "the money".into()),
            Deed::Wind(v) => (place(v), "the wind".into()),
            Deed::Wish(_) | Deed::Remove { .. } | Deed::Ignite(_) | Deed::Level => return Ok(()),
        };
        ensure!(good, "{what} has to be a number: something was divided by zero");
        Ok(())
    }
    fn takes(&self, table: u32, col: u32, vals: &[u32]) -> bool {
        let column = self.stage.tables.get(table as usize).and_then(|t| t.cols.get(col as usize));
        if column.is_none_or(|c| !matches!(c.data, Data::F(_))) {
            return true;
        }
        let stands = [X, Z].contains(&(col as usize)) && self.kinds.iter().any(|k| k.table == table as usize);
        vals.iter().map(|v| f32::from_bits(*v)).all(|v| if stands { v.is_finite() } else { !v.is_nan() })
    }
    fn called(&self, table: u32, col: u32) -> String {
        let named = self.stage.tables.get(table as usize).and_then(|t| Some((t, t.cols.get(col as usize)?)));
        named.map_or("a value".into(), |(t, c)| format!("'{}' of '{}'", c.name, t.name))
    }
}
