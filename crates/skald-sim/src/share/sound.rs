use super::{DAMAGED, news, part::fits};
use crate::{Sim, table::Data, town::col::CARTS};
use anyhow::{Result, ensure};

pub(crate) fn sound(s: &Sim) -> Result<()> {
    for (k, t) in s.stage.tables.iter().enumerate().skip(1) {
        for (c, col) in t.cols.iter().enumerate() {
            let Data::U(v) = &col.data else { continue };
            let good = t.each().all(|r| fits(s, k, c, v[r]) == v[r]);
            ensure!(good, "the saved {}.{} is damaged", t.name, col.name);
        }
    }
    let Some(t) = &s.town else { return Ok(()) };
    news::sound(&t.roads.nodes, &t.roads.segs, t.roads.kinds.len())?;
    let carts = s.stage.tables[CARTS].rows();
    ensure!(t.traffic.riders().all(|r| (r as usize) < carts), DAMAGED);
    Ok(())
}
