//! Wer in 2D wen überdeckt: Läufer weichen einander aus, Auslöser merken, wer in ihnen steht. Beides fragt nicht jeden
//! gegen jeden, denn ein Schwarm hat schnell tausend Läufer.
use super::Plane;
use crate::world::{Entity, Event, FLAT, World};
use glam::Vec2;
use skald_scene::flat2d::{BodyKind, BodyShape};
use std::collections::BTreeSet;

/// So weit schieben sich Läufer in einem Bild höchstens an jemanden heran, der sie noch nicht berührte, in Metern
const PUSH: f32 = 0.1;

/// Kästen nach ihrer linken Kante geordnet: Wer einen davon trifft, steht in einem kurzen Stück der Liste
struct Row {
    /// Ecken und Stelle in der Liste der Dinge
    list: Vec<(Vec2, Vec2, usize)>,
    /// Der breiteste
    wide: f32,
}
impl Row {
    fn new(all: impl Iterator<Item = (Vec2, Vec2, usize)>) -> Self {
        let mut list: Vec<_> = all.collect();
        list.sort_unstable_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.2.cmp(&b.2)));
        let wide = list.iter().map(|b| b.1.x - b.0.x).fold(0.0, f32::max);
        Self { list, wide }
    }
    /// Alle, die diesen Kasten überdecken
    fn over(&self, lo: Vec2, hi: Vec2) -> impl Iterator<Item = usize> {
        // Ein wenig früher anfangen, weil die Breite gerundet ist
        let from = self.list.partition_point(|b| b.0.x < lo.x - self.wide - 0.01);
        let near = self.list[from..].iter().take_while(move |b| b.0.x < hi.x);
        near.filter(move |b| b.1.x > lo.x && b.0.y < hi.y && b.1.y > lo.y).map(|b| b.2)
    }
}

impl World {
    /// Läufer, die sich überdecken, weichen einander weich aus
    pub(super) fn apart(&mut self, p: &Plane) {
        let of =
            |e: &Entity| Some(e.body2.as_ref().filter(|b| b.on && b.mover.is_some())?.desc.apart).filter(|a| *a > 0.0);
        let boxed = |i: usize| {
            let e = &self.entities[i];
            of(e)?;
            e.box2().map(|(lo, hi)| (lo, hi, i))
        };
        let row = Row::new(self.entities.places(FLAT).filter_map(boxed));
        let mut pairs: Vec<(usize, usize)> = vec![];
        for (lo, hi, i) in &row.list {
            pairs.extend(row.over(*lo - PUSH, *hi + PUSH).filter(|j| j > i).map(|j| (*i, j)));
        }
        // Wer zuerst dran ist, darf nicht davon abhängen, wer weiter links steht
        pairs.sort_unstable();
        for (i, j) in pairs {
            let (a, b) = (&self.entities[i], &self.entities[j]);
            let ((a0, a1), (b0, b1)) = (a.box2().unwrap(), b.box2().unwrap());
            let over = (a1.min(b1) - a0.max(b0)).max(Vec2::ZERO);
            if over.x <= 0.0 || over.y <= 0.0 {
                continue;
            }
            let k = of(a).unwrap().min(of(b).unwrap()) * 0.5;
            let d = ((a0 + a1) - (b0 + b1)) * 0.5;
            let free = p.desc.canvas.gravity == 0.0;
            let dir = if free { d.normalize_or(Vec2::X) } else { Vec2::X * if d.x < 0.0 { -1.0 } else { 1.0 } };
            let push = dir * if free { over.min_element() } else { over.x } * k * 0.5;
            for (t, by) in [(i, push), (j, -push)] {
                let e = &mut self.entities[t];
                let (lo, hi) = e.box2().unwrap();
                if p.stage.solids.hit(lo + by, hi + by, e.id).is_none() {
                    e.pos += by.extend(0.0);
                }
            }
        }
    }
    /// Wer steht jetzt in einem Auslöser? Beim Hineingehen `touch`, beim Hinausgehen `leave`
    pub(super) fn triggers(&mut self) {
        let boxed = |i: usize| {
            let e = &self.entities[i];
            e.box2().filter(|_| e.body2.as_ref().is_some_and(|b| b.on)).map(|(lo, hi)| (lo, hi, i))
        };
        let all: Vec<(Vec2, Vec2, usize)> = self.entities.places(FLAT).filter_map(boxed).collect();
        let body = |i: usize| self.entities[i].body2.as_ref().unwrap();
        let mut calm: Vec<(Vec2, Vec2, usize)> = all.clone();
        calm.retain(|b| body(b.2).desc.kind == BodyKind::Trigger);
        if calm.is_empty() {
            return;
        }
        // Ohne Wunsch zählen nur Läufer
        let movers = Row::new(all.iter().copied().filter(|b| body(b.2).mover.is_some()));
        let picky = calm.iter().any(|t| !body(t.2).desc.only.is_empty());
        let all = Row::new(all.into_iter().filter(|_| picky));
        let mut news = vec![];
        for (lo, hi, i) in calm {
            let (t, b) = (&self.entities[i], body(i));
            let any = b.desc.only.is_empty();
            let who = if any { &movers } else { &all };
            let fits = |e: &&Entity| e.id != t.id && (any || e.tags.contains(&b.desc.only)) && overlap(t, e);
            let now: BTreeSet<u32> = who.over(lo, hi).map(|k| &self.entities[k]).filter(fits).map(|e| e.id).collect();
            if now != b.inside {
                news.push((t.id, now));
            }
        }
        for (id, now) in news {
            let Some(e) = self.get_mut(id) else { continue };
            let (pos, b) = (e.pos, e.body2.as_mut().unwrap());
            let old = std::mem::replace(&mut b.inside, now.clone());
            let mut tell =
                |kind, by| self.events.push(Event::Note { kind, who: id, by, pos, name: String::new(), value: 0.0 });
            now.difference(&old).for_each(|by| tell("touch", *by));
            old.difference(&now).for_each(|by| tell("leave", *by));
        }
    }
    /// Berühren sich zwei Dinge? Nur mit eingeschalteten Körpern
    pub fn meet2(&self, a: u32, b: u32) -> bool {
        let on = |id| self.get(id).filter(|e| e.body2.as_ref().is_some_and(|b| b.on));
        on(a).zip(on(b)).is_some_and(|(a, b)| overlap(a, b))
    }
}
/// Überdecken sich zwei Körper? Kreise genau, alles andere als aufrechter Kasten
fn overlap(a: &Entity, b: &Entity) -> bool {
    let ((a0, a1), (b0, b1)) = (a.box2().unwrap(), b.box2().unwrap());
    if a0.x >= b1.x || a1.x <= b0.x || a0.y >= b1.y || a1.y <= b0.y {
        return false;
    }
    let circle = |e: &Entity| e.body2.as_ref().is_some_and(|b| b.desc.shape == BodyShape::Circle);
    let far = |lo: Vec2, hi: Vec2, lo2: Vec2, hi2: Vec2| {
        let (m, r) = ((lo + hi) * 0.5, (hi.x - lo.x) * 0.5);
        (m.clamp(lo2, hi2) - m).length() < r
    };
    match (circle(a), circle(b)) {
        (true, true) => ((a0 + a1) - (b0 + b1)).length() < (a1.x - a0.x) + (b1.x - b0.x),
        (true, false) => far(a0, a1, b0, b1),
        (false, true) => far(b0, b1, a0, a1),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_row_finds_the_same_as_asking_everyone() {
        let at = |k: usize| Vec2::new((k * 7919 % 211) as f32 * 0.37, (k * 104_729 % 97) as f32 * 0.31);
        let size = |k: usize| Vec2::new(0.2 + (k % 7) as f32 * 0.4, 0.3 + (k % 5) as f32 * 0.3);
        let all: Vec<_> = (0..400).map(|k| (at(k), at(k) + size(k), k)).collect();
        let row = Row::new(all.iter().copied());
        for (lo, hi, _) in &all {
            let hit = |b: &&(Vec2, Vec2, usize)| b.0.x < hi.x && b.1.x > lo.x && b.0.y < hi.y && b.1.y > lo.y;
            let mut found: Vec<usize> = row.over(*lo, *hi).collect();
            found.sort_unstable();
            assert_eq!(found, all.iter().filter(hit).map(|b| b.2).collect::<Vec<_>>());
        }
    }
}
