use crate::{
    action::Action, dice::Dice, editor::Cx, edits::count, pose, theme::icons, toast::Tone, viewport::place_of,
};
use glam::{Affine3A, Quat, Vec3};
pub use skald_edit::arrange::Bounds;
use skald_edit::{
    Item,
    arrange::{self, Edge, spread, stack},
};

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

fn line_up(all: &[Bounds], axis: usize, edge: Edge) -> Vec<Vec3> {
    arrange::line_up(all, axis, edge, all.len().saturating_sub(1))
}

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
