//! `ui:lines`: viele Striche mit einem Aufruf, für Karten, Tachos und Kurven. Das Skript misst die Punkte einmal aus,
//! danach kostet ein Bild nur noch das Zeichnen.
use super::{
    access::{Ink, V3, table_or, with},
    ui::UiU,
};
use mlua::{Table, UserDataMethods};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Way {
    x: f32,
    y: f32,
    scale: f32,
    /// Je zwei Punkte sind ein Strich für sich
    pairs: bool,
    /// Der letzte Punkt führt zum ersten
    closed: bool,
    /// Erster und letzter Strich, ab 1
    first: usize,
    last: usize,
    soft: f32,
}
impl Default for Way {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, scale: 1.0, pairs: false, closed: false, first: 1, last: usize::MAX, soft: 0.0 }
    }
}
/// Anfang und Ende aller Striche
fn strokes(n: usize, o: &Way) -> impl Iterator<Item = (usize, usize)> + use<> {
    let step = if o.pairs { 2 } else { 1 };
    let whole = if o.pairs { n / 2 } else { n.saturating_sub(1) + usize::from(o.closed && n > 2) };
    (o.first.max(1) - 1..whole.min(o.last)).map(move |i| (i * step, (i * step + 1) % n))
}
pub(super) fn methods<M: UserDataMethods<UiU>>(m: &mut M) {
    m.add_method("lines", |lua, _, (list, thick, color, o): (Vec<V3>, f32, Ink, Option<Table>)| {
        let o: Way = table_or(lua, o)?;
        let at = |i: usize| [o.x + list[i].0.x * o.scale, o.y + list[i].0.y * o.scale];
        with(lua, |w| {
            strokes(list.len(), &o).for_each(|(a, b)| w.ui.stroke(at(a), at(b), thick, color.0, color.0, o.soft))
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_joined_paired_closed_and_cut() {
        let all = |n, o: Way| strokes(n, &o).collect::<Vec<_>>();
        assert_eq!(all(3, Way::default()), [(0, 1), (1, 2)]);
        assert_eq!(all(3, Way { closed: true, ..Default::default() }), [(0, 1), (1, 2), (2, 0)]);
        assert_eq!(all(5, Way { pairs: true, ..Default::default() }), [(0, 1), (2, 3)]);
        assert_eq!(all(8, Way { pairs: true, first: 2, last: 3, ..Default::default() }), [(2, 3), (4, 5)]);
        assert!(all(0, Way::default()).is_empty() && all(1, Way::default()).is_empty());
        assert!(all(4, Way { first: 9, ..Default::default() }).is_empty());
    }
}
