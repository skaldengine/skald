use crate::{Event, Frame, Group, Line, Search, late::median, sorted};

pub struct More {
    pub name: &'static str,
    pub group: Group,
    pub now: f32,
    pub usual: f32,
}
impl More {
    pub fn by(&self) -> f32 {
        self.now - self.usual
    }
}

const SIDE: usize = 40;

fn thin<'a, 'f>(before: &'a [&'f Frame]) -> impl Iterator<Item = &'f Frame> + Clone + use<'a, 'f> {
    before.iter().rev().take(SIDE).copied()
}
fn own(f: &Frame, name: &str, group: Group) -> f32 {
    sorted(&f.sections).filter(|(g, s)| *g == group && s.name == name).map(|(_, s)| s.own_ms).sum()
}
pub fn sections(f: &Frame, before: &[&Frame], least: f32) -> Vec<More> {
    let mut all: Vec<More> = vec![];
    for (group, s) in sorted(&f.sections) {
        match all.iter_mut().find(|m| m.name == s.name && m.group == group) {
            Some(m) => m.now += s.own_ms,
            None => all.push(More { name: s.name, group, now: s.own_ms, usual: 0.0 }),
        }
    }
    all.retain(|m| m.now > least);
    for m in &mut all {
        m.usual = median(thin(before).map(|b| own(b, m.name, m.group)));
    }
    keep(all, least)
}
pub fn passes(f: &Frame, before: &[&Frame], least: f32) -> Vec<More> {
    let of = |b: &Frame, name: &str| b.passes.iter().filter(|p| p.name == name).map(|p| p.ms).sum::<f32>();
    let mut all: Vec<More> = vec![];
    for p in &f.passes {
        if all.iter().all(|m| m.name != p.name) {
            let usual = median(thin(before).map(|b| of(b, p.name)));
            all.push(More { name: p.name, group: Group::Waiting, now: of(f, p.name), usual });
        }
    }
    keep(all, least)
}
fn keep(mut all: Vec<More>, least: f32) -> Vec<More> {
    all.retain(|m| m.by() > least);
    all.sort_by(|a, b| b.by().total_cmp(&a.by()));
    all
}
pub fn line(f: &Frame) -> Option<&Line> {
    f.lines.iter().max_by(|a, b| a.ms.total_cmp(&b.ms))
}
pub fn file(at: &str) -> &str {
    at.rsplit_once(':').map_or(at, |a| a.0)
}
pub fn search(f: &Frame) -> Option<&Search> {
    f.searches.iter().max_by(|a, b| a.ms.total_cmp(&b.ms))
}
pub fn usual_of(before: &[&Frame], value: impl Fn(&Frame) -> f32) -> f32 {
    median(thin(before).map(value))
}
pub fn events<'f>(f: &'f Frame, kinds: &[&str]) -> Vec<&'f Event> {
    f.events.iter().filter(|e| kinds.contains(&e.kind)).collect()
}
pub fn names(all: &[&Event]) -> String {
    let mut v: Vec<&str> = vec![];
    all.iter().flat_map(|e| e.what.split(", ")).for_each(|w| {
        if !v.contains(&w) {
            v.push(w);
        }
    });
    let more = v.len().saturating_sub(4);
    v.truncate(4);
    if more > 0 { format!("{} and {more} more", v.join(", ")) } else { v.join(", ") }
}
