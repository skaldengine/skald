use crate::{Frame, Group, Lane, Row, rows, sorted};

const SCRIPT_LINES: usize = 8;
const LEAST_LINE: f32 = 0.02;
const GONE: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub lane: Lane,
    pub group: Group,
    pub name: &'static str,
    pub row: u8,
    pub from: f32,
    pub ms: f32,
    pub calls: u32,
}
pub fn bars(f: &Frame) -> Vec<Bar> {
    let mut all = vec![];
    for (lane, sections) in [(Lane::Main, f.main()), (Lane::Beside, f.beside())] {
        let mut next = vec![0.0f32];
        for (group, s) in sorted(sections) {
            let row = s.depth as usize;
            next.truncate(row + 1);
            next.resize(row + 1, next.last().copied().unwrap_or(0.0));
            let from = next[row];
            next[row] = from + s.ms;
            next.push(from);
            all.push(Bar { lane, group, name: s.name, row: s.depth, from, ms: s.ms, calls: s.calls });
        }
    }
    let mut from = 0.0;
    for p in &f.passes {
        all.push(Bar { lane: Lane::Card, group: Group::Picture, name: p.name, row: 0, from, ms: p.ms, calls: 1 });
        from += p.ms;
    }
    all
}

pub fn high(mut times: Vec<f32>, target_ms: f32) -> f32 {
    times.sort_by(f32::total_cmp);
    let most = times.get(times.len() * 98 / 100).copied().unwrap_or(0.0);
    (most * 1.25).clamp(target_ms * 1.5, 250.0)
}
pub fn after(stutters: impl Iterator<Item = u64> + Clone, nr: Option<u64>) -> Option<u64> {
    let later = |n: &u64| nr.is_none_or(|nr| *n > nr);
    stutters.clone().filter(later).min().or_else(|| stutters.min())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum By {
    #[default]
    Own,
    Whole,
    Longest,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Part(Lane),
    Line(&'static str),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub group: Group,
    pub name: &'static str,
    pub path: String,
    pub own: f32,
    pub whole: f32,
    pub longest: f32,
    pub calls: f32,
    pub was: Option<f32>,
}
impl Item {
    pub fn by(&self) -> Option<f32> {
        self.was.map(|w| self.whole - w)
    }
}
pub fn list(frames: &[&Frame], was: Option<&[Row]>, by: By) -> Vec<Item> {
    let now = rows(frames.iter().copied());
    let same = |a: &Row, b: &Row| a.lane == b.lane && a.path == b.path;
    let before = |r: &Row| was.map(|w| w.iter().find(|o| same(o, r)).map_or(0.0, |o| o.mean));
    let mut all: Vec<Item> = now.iter().filter(|r| r.longest > 0.004).map(|r| item(r, before(r))).collect();
    let gone = was.into_iter().flatten().filter(|o| o.mean > GONE && !now.iter().any(|r| same(o, r)));
    all.extend(gone.map(|o| Item { own: 0.0, whole: 0.0, longest: 0.0, calls: 0.0, ..item(o, Some(o.mean)) }));
    sort(&mut all, by);
    let mut lines = lines(frames);
    sort(&mut lines, by);
    lines.truncate(SCRIPT_LINES);
    let below = all.iter().position(|i| i.name == "script").map_or(all.len(), |k| k + 1);
    all.splice(below..below, lines);
    all
}
fn item(r: &Row, was: Option<f32>) -> Item {
    Item {
        kind: Kind::Part(r.lane),
        group: r.group,
        name: r.name,
        path: r.path.clone(),
        own: r.own,
        whole: r.mean,
        longest: r.longest,
        calls: r.calls,
        was,
    }
}
fn sort(all: &mut [Item], by: By) {
    let of = |i: &Item| match by {
        By::Own => i.own,
        By::Whole => i.whole,
        By::Longest => i.longest,
    };
    all.sort_by(|a, b| of(b).total_cmp(&of(a)));
}
fn lines(frames: &[&Frame]) -> Vec<Item> {
    let mut all: Vec<Item> = vec![];
    let n = frames.len().max(1) as f32;
    for l in frames.iter().flat_map(|f| &f.lines) {
        let kind = Kind::Line(l.at);
        let k = all.iter().position(|i| i.kind == kind && i.name == l.function).unwrap_or_else(|| {
            let (path, group) = (format!("{} in {}", l.at, l.function), Group::Scripts);
            let (own, whole, longest, calls) = (0.0, 0.0, 0.0, 0.0);
            all.push(Item { kind, group, name: l.function, path, own, whole, longest, calls, was: None });
            all.len() - 1
        });
        let i = &mut all[k];
        (i.own, i.whole, i.longest) = (i.own + l.ms / n, i.whole + l.ms / n, i.longest.max(l.ms));
    }
    all.retain(|i| i.longest > LEAST_LINE);
    all
}
