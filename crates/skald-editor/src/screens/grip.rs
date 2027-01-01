use super::{
    deeds,
    free::{self, Spot},
    shot::{Shown, path, place},
};
use crate::editor::Cx;
use egui::{Pos2, Rect, Vec2, pos2, vec2};
use skald_edit::{Value, json};
use skald_screen::{Block, Kind, Screen};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hold {
    Body,
    Side { wide: bool, high: bool },
}
#[derive(Clone, PartialEq, Debug)]
pub struct Grip {
    pub block: String,
    pub hold: Hold,
    pub rect: Rect,
    pub start: Pos2,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Aim {
    Screen([f32; 2]),
    Free { up: String, at: [f32; 2] },
    Spot(Spot),
    Line { up: String, beside: Option<(String, bool)>, mark: [Pos2; 2] },
    Size([Option<f32>; 2]),
}

impl Grip {
    pub fn ghost(&self, now: Pos2) -> Rect {
        let by = now - self.start;
        match self.hold {
            Hold::Body => self.rect.translate(by),
            Hold::Side { wide, high } => {
                let more = vec2(if wide { by.x } else { 0.0 }, if high { by.y } else { 0.0 });
                Rect::from_min_size(self.rect.min, (self.rect.size() + more).max(Vec2::splat(1.0)))
            }
        }
    }
    pub fn aim(&self, s: &Shown, now: Pos2) -> Option<Aim> {
        let own = &s.screen.blocks[s.screen.find(&self.block)?];
        let ghost = self.ghost(now);
        if let Hold::Side { wide, high } = self.hold {
            return Some(Aim::Size([wide.then(|| ghost.width().round()), high.then(|| ghost.height().round())]));
        }
        let by = now - self.start;
        if own.up.is_none() {
            let of = |key: &str| number(s.screen.get(key)).unwrap_or(0.0);
            return Some(Aim::Screen([(of("x") + by.x).round(), (of("y") + by.y).round()]));
        }
        if free::is_free(own) {
            return Some(Aim::Spot(Spot::nearest(ghost, &s.frame.size, free::is_ltr(own)).whole()));
        }
        let (up, area) = holder(s, &self.block, now)?;
        if up.kind == Kind::Stack {
            let [left, top] = inner(up);
            let at = ghost.min - area.min - vec2(left, top);
            return Some(Aim::Free { up: up.name.clone(), at: [at.x.round(), at.y.round()] });
        }
        Some(line(s, up, area, &self.block, now))
    }
}
fn number(v: Option<toml::Value>) -> Option<f32> {
    let v = v?;
    v.as_float().or_else(|| v.as_integer().map(|n| n as f64)).map(|n| n as f32)
}
fn inner(b: &Block) -> [f32; 2] {
    let pad = b.get("pad");
    let list = pad.as_ref().and_then(|p| p.as_array()).cloned().unwrap_or_default();
    let n = |i: usize| number(list.get(i).cloned()).unwrap_or(0.0);
    match list.len() {
        0 => [number(pad).unwrap_or(0.0); 2],
        2 => [n(1), n(0)],
        4 => [n(0), n(1)],
        _ => [n(0); 2],
    }
}
pub fn is_in(name: &str, around: &str) -> bool {
    name == around || name.strip_prefix(around).is_some_and(|rest| rest.starts_with('/'))
}
pub fn takes(s: &Screen, at: usize, own: &str) -> bool {
    match s.blocks[at].kind {
        Kind::List => false,
        Kind::Button => {
            let more = s.find(own).is_some_and(|i| s.blocks[i].kind != Kind::Button);
            more && s.children(Some(at)).next().is_some()
        }
        kind => kind.holds(),
    }
}
fn holder<'a>(s: &'a Shown, own: &str, at: Pos2) -> Option<(&'a Block, Rect)> {
    let mut found = None;
    for p in s.frame.blocks.iter().filter(|p| !p.hidden && !p.id.is_empty()) {
        let (Some(rect), name) = (p.rect.map(place), path(&p.id)) else { continue };
        let Some(i) = s.screen.find(&name) else { continue };
        if rect.contains(at) && !is_in(&name, own) && takes(&s.screen, i, own) {
            found = Some((&s.screen.blocks[i], rect));
        }
    }
    found
}
fn whole(v: f32) -> Value {
    json!(v.round() as i64)
}
fn line(s: &Shown, up: &Block, area: Rect, own: &str, at: Pos2) -> Aim {
    let index = s.screen.find(&up.name);
    let mut all: Vec<(String, Rect)> = vec![];
    for b in s.screen.children(index).map(|i| &s.screen.blocks[i]).filter(|b| b.name != own && !free::is_free(b)) {
        let rect = s.frame.blocks.iter().find(|p| path(&p.id) == b.name).and_then(|p| p.rect);
        all.extend(rect.map(|r| (b.name.clone(), place(r))));
    }
    let row = up.kind == Kind::Row;
    let before = |r: &Rect| match up.kind {
        Kind::Row => at.x < r.center().x,
        Kind::Grid => at.y < r.top() || at.y < r.bottom() && at.x < r.center().x,
        _ => at.y < r.center().y,
    };
    let nr = all.iter().position(|(_, r)| before(r)).unwrap_or(all.len());
    let upright = |x: f32, r: Rect| [pos2(x, r.top()), pos2(x, r.bottom())];
    let flat = |y: f32, r: Rect| [pos2(r.left(), y), pos2(r.right(), y)];
    let stands = row || up.kind == Kind::Grid;
    let (beside, mark) = match (all.get(nr), all.last()) {
        (Some((name, r)), _) => {
            (Some((name.clone(), false)), if stands { upright(r.left() - 2.0, *r) } else { flat(r.top() - 2.0, *r) })
        }
        (None, Some((name, r))) => {
            let mark = if stands { upright(r.right() + 2.0, *r) } else { flat(r.bottom() + 2.0, *r) };
            (Some((name.clone(), true)), mark)
        }
        _ if row => (None, upright(area.center().x, area)),
        _ => (None, flat(area.center().y, area)),
    };
    Aim::Line { up: up.name.clone(), beside, mark }
}
pub fn stays(s: &Screen, own: &str, up: &str, beside: &Option<(String, bool)>) -> bool {
    let Some(at) = s.find(own) else { return true };
    if own.rsplit_once('/').map(|n| n.0) != Some(up) {
        return false;
    }
    let all = s.children(s.blocks[at].up).filter(|i| *i == at || !free::is_free(&s.blocks[*i]));
    let all: Vec<&str> = all.map(|i| s.blocks[i].name.as_str()).collect();
    let nr = all.iter().position(|n| *n == own).unwrap_or(0);
    match beside {
        Some((next, false)) => all.get(nr + 1) == Some(&next.as_str()),
        Some((last, true)) => nr > 0 && all[nr - 1] == last,
        None => true,
    }
}

pub fn drop_it(cx: &mut Cx, s: &Shown, grip: &Grip, now: Pos2) {
    let Some(aim) = grip.aim(s, now) else { return };
    let what = grip.block.as_str();
    match aim {
        Aim::Screen([x, y]) => {
            drop(deeds::act(cx, "object.set", json!({ "what": "/", "with": { "x": whole(x), "y": whole(y) } })))
        }
        Aim::Size(size) => {
            let all = ["w", "h"].into_iter().zip(size).filter_map(|(key, v)| Some((key.to_string(), whole(v?))));
            let mut with = Value::Object(all.collect());
            if let Some(b) = s.screen.find(what).map(|i| &s.screen.blocks[i]).filter(|b| free::is_free(b)) {
                let spot = Spot::nearest(grip.ghost(now), &s.frame.size, free::is_ltr(b)).whole().values();
                ["anchor", "x", "y"].into_iter().for_each(|key| with[key] = spot[key].clone());
            }
            deeds::act(cx, "object.set", json!({ "what": what, "with": with }));
        }
        Aim::Spot(spot) => {
            deeds::act(cx, "object.set", json!({ "what": what, "with": spot.values() }));
        }
        Aim::Free { up, at } => free(cx, what, &up, at),
        Aim::Line { up, beside, .. } => shift(cx, &s.screen, what, &up, beside),
    }
}
pub fn shift(cx: &mut Cx, s: &Screen, what: &str, up: &str, beside: Option<(String, bool)>) {
    if stays(s, what, up, &beside) {
        return;
    }
    let mut args = json!({ "what": what });
    match beside {
        Some((name, after)) => args[if after { "after" } else { "before" }] = json!(name),
        None => args["to"] = json!(up),
    }
    let answer = deeds::act(cx, "object.move", args);
    deeds::warn(cx, answer.as_ref());
    deeds::choose(cx, answer);
}
fn free(cx: &mut Cx, what: &str, up: &str, at: [f32; 2]) {
    let label = format!("Move {what}");
    cx.ed.docs.p.begin(&label);
    let mut name = Some(what.to_string());
    if what.rsplit_once('/').map(|n| n.0) != Some(up) {
        let answer = deeds::act(cx, "object.move", json!({ "what": what, "to": up }));
        deeds::warn(cx, answer.as_ref());
        let went = answer.is_some();
        deeds::choose(cx, answer);
        name = cx.ed.screens.pick.clone().filter(|_| went);
    }
    if let Some(name) = name {
        deeds::act(cx, "object.set", json!({ "what": name, "with": { "left": whole(at[0]), "top": whole(at[1]) } }));
    }
    cx.ed.docs.p.commit();
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_screen::{Frame, Placed, Size};
    use std::sync::Arc;

    const TEXT: &str = "[screen]\nx = 5\n\n[[block]]\nname = \"a\"\nkind = \"column\"\n\n[[block]]\nname = \"a/b\"\n\
                        kind = \"space\"\n\n[[block]]\nname = \"a/c\"\nkind = \"space\"\n\n[[block]]\nname = \"a/free\"\n\
                        kind = \"stack\"\npad = [4, 10]\n\n[[block]]\nname = \"a/free/d\"\nkind = \"space\"\n\n\
                        [[block]]\nname = \"a/away\"\nkind = \"space\"\nanchor = \"top\"\n";
    fn shown() -> Shown {
        let rects = [
            ("a", [0.0, 0.0, 100.0, 300.0]),
            ("a/b", [0.0, 0.0, 100.0, 50.0]),
            ("a/c", [0.0, 50.0, 100.0, 50.0]),
            ("a/free", [0.0, 100.0, 100.0, 200.0]),
            ("a/free/d", [10.0, 104.0, 20.0, 20.0]),
            ("a/away", [900.0, 10.0, 120.0, 40.0]),
        ];
        let one = |(id, rect): (&str, [f64; 4])| Placed { id: id.into(), rect: Some(rect), ..Default::default() };
        let blocks = rects.into_iter().map(one).collect();
        let frame = Frame { size: Size::new(1920, 1080), blocks, drawn: vec![] };
        Shown::new(Arc::new(skald_screen::read("screens/a.toml", TEXT).unwrap()), frame)
    }
    fn aim(block: &str, hold: Hold, to: [f32; 2]) -> Option<Aim> {
        let s = shown();
        let rect = s.frame.rect(block).map(place).unwrap();
        let grip = Grip { block: block.into(), hold, rect, start: rect.center() };
        grip.aim(&s, pos2(to[0], to[1]))
    }
    #[test]
    fn a_block_goes_to_the_place_below_the_mouse() {
        assert_eq!(aim("a", Hold::Body, [60.0, 140.0]), Some(Aim::Screen([15.0, -10.0])));
        let Some(Aim::Line { up, beside, .. }) = aim("a/c", Hold::Body, [50.0, 10.0]) else { panic!() };
        assert_eq!((up.as_str(), &beside), ("a", &Some(("a/b".into(), false))));
        assert!(
            !stays(&shown().screen, "a/c", "a", &beside)
                && stays(&shown().screen, "a/b", "a", &Some(("a/c".into(), false)))
        );
        let free = Aim::Free { up: "a/free".into(), at: [30.0, 86.0] };
        assert_eq!(aim("a/free/d", Hold::Body, [50.0, 200.0]), Some(free));
        let spot = Spot { anchor: "top left".into(), at: [20.0, 130.0] };
        assert_eq!(aim("a/away", Hold::Body, [80.0, 150.0]), Some(Aim::Spot(spot)));
        let size = Aim::Size([Some(30.0), None]);
        assert_eq!(aim("a/free/d", Hold::Side { wide: true, high: false }, [30.0, 200.0]), Some(size));
    }
}
