//! Mehrere Dinge ordnen: aneinander ausrichten, gleichmäßig verteilen, stapeln, drehen. Gerechnet wird mit den
//! wirklichen Umrissen der Modelle, nicht mit ihren Nullpunkten.
use crate::{
    action::Action, dice::Dice, editor::Cx, edits::count, pose, theme::icons, toast::Tone, viewport::place_of,
};
use glam::{Affine3A, Quat, Vec3};
use skald_edit::Item;

/// Kasten in der Welt
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub lo: Vec3,
    pub hi: Vec3,
}
impl Bounds {
    pub fn of(pts: impl IntoIterator<Item = Vec3>) -> Option<Self> {
        let mut b = Self { lo: Vec3::INFINITY, hi: Vec3::NEG_INFINITY };
        for p in pts {
            (b.lo, b.hi) = (b.lo.min(p), b.hi.max(p));
        }
        (b.lo.x <= b.hi.x).then_some(b)
    }
    pub fn mid(&self) -> Vec3 {
        (self.lo + self.hi) * 0.5
    }
    pub fn size(&self) -> Vec3 {
        self.hi - self.lo
    }
    fn at(&self, axis: usize, edge: Edge) -> f32 {
        match edge {
            Edge::Low => self.lo[axis],
            Edge::Mid => self.mid()[axis],
            Edge::High => self.hi[axis],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Low,
    Mid,
    High,
}

/// Umriss in den Achsen, in denen gearbeitet wird: ein Ding mit all seinen Teilen. Was kein Bild hat, ist ein Punkt
pub fn bounds(cx: &Cx, i: Item) -> Option<Bounds> {
    within(cx, i, Affine3A::IDENTITY)
}
pub fn within(cx: &Cx, i: Item, into: Affine3A) -> Option<Bounds> {
    let l = cx.live.as_ref()?;
    let (w, f) = (l.game.world.borrow(), &cx.ed.look.frame);
    let mut all = vec![];
    for e in cx.ed.docs.map.ids(i).iter().filter_map(|id| w.get(*id)) {
        let x = into * f.matrix().inverse() * e.xform();
        match l.a.surface(&e.model).ok().filter(|t| !t.is_empty() && e.char.is_none()) {
            Some(t) => all.extend(Bounds::of(t.iter().flatten().map(|p| x.transform_point3(*p)))),
            None => all.extend(Bounds::of([into.transform_point3(f.into_axes(e.pos))])),
        }
    }
    drop(w);
    let one = || Bounds::of([into.transform_point3(place_of(cx, i)?.pos)]);
    Bounds::of(all.iter().flat_map(|b| [b.lo, b.hi])).or_else(one)
}

/// Verschiebungen, die alle an die Kante des letzten bringen
fn line_up(all: &[Bounds], axis: usize, edge: Edge) -> Vec<Vec3> {
    let to = all.last().map_or(0.0, |b| b.at(axis, edge));
    all.iter().map(|b| unit(axis) * (to - b.at(axis, edge))).collect()
}
/// Gleiche Lücken zwischen allen. Die beiden äußeren bleiben stehen
fn spread(all: &[Bounds], axis: usize) -> Vec<Vec3> {
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|a, b| all[*a].mid()[axis].total_cmp(&all[*b].mid()[axis]));
    let mut out = vec![Vec3::ZERO; all.len()];
    let (Some(a), Some(z)) = (order.first(), order.last()) else { return out };
    let full: f32 = all.iter().map(|b| b.size()[axis]).sum();
    let gap = (all[*z].hi[axis] - all[*a].lo[axis] - full) / (all.len().max(2) - 1) as f32;
    let mut at = all[*a].lo[axis];
    for k in order {
        out[k] = unit(axis) * (at - all[k].lo[axis]);
        at += all[k].size()[axis] + gap;
    }
    out
}
/// Jedes auf das vorige, in der Reihenfolge der Auswahl
fn stack(all: &[Bounds]) -> Vec<Vec3> {
    let Some(first) = all.first() else { return vec![] };
    let mut top = first.hi.y;
    let next = all[1..].iter().map(|b| {
        let y = top - b.lo.y;
        top += b.size().y;
        Vec3::new(first.mid().x - b.mid().x, y, first.mid().z - b.mid().z)
    });
    std::iter::once(Vec3::ZERO).chain(next).collect()
}
fn unit(axis: usize) -> Vec3 {
    Vec3::AXES[axis]
}

/// Jedes Ding für sich bewegen, alles zusammen ein Schritt
fn go(cx: &mut Cx, label: &str, f: impl Fn(&[Bounds]) -> Vec<Vec3>) {
    let items: Vec<(Item, Bounds)> =
        cx.ed.select.items().to_vec().into_iter().filter_map(|i| Some((i, bounds(cx, i)?))).collect();
    let by = f(&items.iter().map(|i| i.1).collect::<Vec<_>>());
    let moves = items
        .into_iter()
        .zip(by)
        .map(|((i, b), shift)| (i, pose::Change { shift, ..pose::Change::at(b.mid(), Quat::IDENTITY) }));
    change(cx, label, moves.collect());
}
/// Verschiedene Bewegungen, ein Schritt
pub fn change(cx: &mut Cx, label: &str, moves: Vec<(Item, pose::Change)>) {
    let moves: Vec<_> = moves.into_iter().filter(|m| !m.1.is_none()).collect();
    if moves.is_empty() {
        return cx.ed.toasts.add(Tone::Info, "Everything already stands like this".to_string());
    }
    let Some(l) = &cx.live else { return };
    let (w, f) = (l.game.world.borrow(), cx.ed.look.frame);
    cx.ed.edit(&format!("{label}: {}", count(moves.len())), |p| {
        for (i, by) in &moves {
            if let Some(from) = pose::get(p, *i) {
                pose::apply(p, *i, &from, by, &|x, z| f.rise(&w, x, z))?;
            }
        }
        Ok(())
    });
}
/// Zufall, der bei gleicher Auswahl gleich bleibt, aber mit jedem Schritt ein anderer ist
fn dice(cx: &Cx) -> Dice {
    Dice::new(cx.ed.docs.p.revision())
}
fn turn(cx: &mut Cx) {
    let mut r = dice(cx);
    let all = cx.ed.select.items().to_vec();
    let moves = all.into_iter().filter_map(|i| {
        let turn = Quat::from_rotation_y(r.f() * std::f32::consts::TAU);
        Some((i, pose::Change { turn, ..pose::Change::at(place_of(cx, i)?.pos, Quat::IDENTITY) }))
    });
    let moves = moves.collect();
    change(cx, "Turn at random", moves);
}
fn size(cx: &mut Cx) {
    let mut r = dice(cx);
    let all = cx.ed.select.items().to_vec();
    let moves = all.into_iter().filter_map(|i| {
        let scale = Vec3::splat(0.8 + 0.45 * r.f());
        Some((i, pose::Change { scale, ..pose::Change::at(place_of(cx, i)?.pos, Quat::IDENTITY) }))
    });
    let moves = moves.collect();
    change(cx, "Size at random", moves);
}
/// Alle anderen mit demselben Modell, Prefab oder derselben Figur
fn same(cx: &mut Cx) {
    let list = cx.ed.docs.list();
    let what = |i: Item| ["model", "prefab", "character"].iter().find_map(|k| Some((*k, cx.ed.docs.p.get(i, k)?)));
    let want: Vec<_> = cx.ed.select.items().iter().filter_map(|i| what(*i)).collect();
    let mut found = vec![];
    for t in list.iter() {
        let rows = cx.ed.docs.p.rows(t.id).into_iter().map(|r| Item::row(t.id, r));
        let all: Vec<Item> = if t.rows > 0 { rows.collect() } else { vec![t.id.into()] };
        found.extend(all.into_iter().filter(|i| what(*i).is_some_and(|w| want.contains(&w))));
    }
    cx.ed.toasts.add(Tone::Info, format!("{} selected", count(found.len())));
    cx.ed.select.add(found);
}

fn several(cx: &Cx) -> bool {
    cx.ed.select.len() > 1 && !cx.ed.play.on()
}
fn some(cx: &Cx) -> bool {
    !cx.ed.select.is_empty() && !cx.ed.play.on()
}
const fn act(id: &'static str, title: &'static str, run: fn(&mut Cx)) -> Action {
    Action::new(id, title, "", run).menu("Edit/Arrange").when(several)
}
pub const ACTIONS: &[Action] = &[
    act("arrange.x", "Line up along x", |cx| go(cx, "Line up", |b| line_up(b, 0, Edge::Mid)))
        .icon(icons::ALIGN_CENTER_VERTICAL),
    act("arrange.z", "Line up along z", |cx| go(cx, "Line up", |b| line_up(b, 2, Edge::Mid)))
        .icon(icons::ALIGN_CENTER_HORIZONTAL),
    act("arrange.bottom", "Same height at the bottom", |cx| go(cx, "Line up", |b| line_up(b, 1, Edge::Low)))
        .icon(icons::ALIGN_BOTTOM),
    act("arrange.top", "Same height at the top", |cx| go(cx, "Line up", |b| line_up(b, 1, Edge::High)))
        .icon(icons::ALIGN_TOP),
    act("arrange.left", "Flush at the low side of x", |cx| go(cx, "Line up", |b| line_up(b, 0, Edge::Low)))
        .icon(icons::ALIGN_LEFT)
        .gap(),
    act("arrange.right", "Flush at the high side of x", |cx| go(cx, "Line up", |b| line_up(b, 0, Edge::High)))
        .icon(icons::ALIGN_RIGHT),
    act("arrange.back", "Flush at the low side of z", |cx| go(cx, "Line up", |b| line_up(b, 2, Edge::Low))),
    act("arrange.front", "Flush at the high side of z", |cx| go(cx, "Line up", |b| line_up(b, 2, Edge::High))),
    act("arrange.spread_x", "Equal gaps along x", |cx| go(cx, "Spread", |b| spread(b, 0)))
        .icon(icons::DOTS_THREE)
        .gap(),
    act("arrange.spread_y", "Equal gaps upwards", |cx| go(cx, "Spread", |b| spread(b, 1))),
    act("arrange.spread_z", "Equal gaps along z", |cx| go(cx, "Spread", |b| spread(b, 2))),
    act("arrange.stack", "Stack in the order of selection", |cx| go(cx, "Stack", stack)).icon(icons::STACK),
    act("arrange.turn", "Turn each at random", turn).icon(icons::SHUFFLE).when(some).gap(),
    act("arrange.size", "Size each at random", size).when(some),
    act("arrange.same", "Select everything of the same kind", same).icon(icons::SELECTION_PLUS).when(some).gap(),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn b(x: f32, w: f32) -> Bounds {
        Bounds { lo: Vec3::new(x, 0.0, 0.0), hi: Vec3::new(x + w, w, 1.0) }
    }
    #[test]
    fn the_last_one_stays() {
        let m = line_up(&[b(0.0, 1.0), b(5.0, 3.0)], 0, Edge::High);
        assert_eq!(m, [Vec3::X * 7.0, Vec3::ZERO]);
    }
    #[test]
    fn gaps_are_equal_and_the_ends_stay() {
        let all = [b(9.0, 1.0), b(0.0, 2.0), b(2.5, 3.0)];
        let m = spread(&all, 0);
        assert_eq!((m[0], m[1]), (Vec3::ZERO, Vec3::ZERO));
        // 2 bis 9, davon füllt das mittlere 3: Lücken von 2
        assert!((all[2].lo.x + m[2].x - 4.0).abs() < 1e-5);
    }
    #[test]
    fn a_stack_has_no_holes() {
        let all = [b(0.0, 2.0), b(8.0, 1.0), b(4.0, 1.0)];
        let m = stack(&all);
        assert_eq!((all[1].lo.y + m[1].y, all[2].lo.y + m[2].y), (2.0, 3.0));
        assert_eq!(all[1].mid().x + m[1].x, all[0].mid().x);
    }
}
