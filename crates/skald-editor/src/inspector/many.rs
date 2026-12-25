use egui::{Context, Id};
use skald_edit::{Item, Project};
use std::sync::Arc;

const FEW: usize = 200;

pub fn once<T: Send + Sync + 'static>(
    ctx: &Context,
    p: &Project,
    items: &[Item],
    what: (&'static str, &str),
    read: impl FnOnce() -> T,
) -> Arc<T> {
    if items.len() < FEW || p.is_open() {
        return Arc::new(read());
    }
    let id = Id::unique(("many", p.game(), what));
    let now = (p.revision(), items.len(), sum(items));
    let old = ctx.data(|d| d.get_temp::<((u64, usize, u64), Arc<T>)>(id));
    if let Some((_, v)) = old.filter(|o| o.0 == now) {
        return v;
    }
    let v = Arc::new(read());
    ctx.data_mut(|d| d.insert_temp(id, (now, v.clone())));
    v
}
fn sum(items: &[Item]) -> u64 {
    items.iter().fold(0xcbf2_9ce4_8422_2325, |h, i| {
        let row = i.row.map_or(u32::MAX, |r| r.0) as u64;
        (h ^ (((i.thing.0 as u64) << 32) | row)).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::{RowId, ThingId};
    #[test]
    fn another_selection_has_another_number() {
        let of = |ids: &[u32]| ids.iter().map(|i| ThingId(*i).into()).collect::<Vec<Item>>();
        assert_eq!(sum(&of(&[1, 2, 3])), sum(&of(&[1, 2, 3])));
        assert_ne!(sum(&of(&[1, 2, 3])), sum(&of(&[3, 2, 1])));
        assert_ne!(sum(&of(&[1])), sum(&[Item::row(ThingId(1), RowId(0))]));
    }
}
