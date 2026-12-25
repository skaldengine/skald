use crate::{Frame, Group, sorted};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Main,
    Beside,
    Card,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub lane: Lane,
    pub group: Group,
    pub name: &'static str,
    pub depth: u8,
    pub path: String,
    pub mean: f32,
    pub own: f32,
    pub longest: f32,
    pub calls: f32,
}
struct Sum {
    row: Row,
    up: usize,
    now: f32,
}
const TOP: usize = usize::MAX;

pub fn rows<'f>(frames: impl Iterator<Item = &'f Frame>) -> Vec<Row> {
    let mut all: Vec<Sum> = vec![];
    let (mut way, mut n): (Vec<usize>, u32) = (vec![], 0);
    for f in frames {
        n += 1;
        for (lane, sections) in [(Lane::Main, f.main()), (Lane::Beside, f.beside())] {
            way.clear();
            for (group, s) in sorted(sections) {
                way.truncate(s.depth as usize);
                let up = way.last().copied().unwrap_or(TOP);
                let k = place(&mut all, lane, group, up, s.name, s.depth);
                way.push(k);
                let sum = &mut all[k];
                sum.now += s.ms;
                sum.row.own += s.own_ms;
                sum.row.calls += s.calls as f32;
            }
        }
        for p in &f.passes {
            let k = place(&mut all, Lane::Card, Group::Picture, TOP, p.name, 0);
            (all[k].now, all[k].row.own) = (all[k].now + p.ms, all[k].row.own + p.ms);
            all[k].row.calls += 1.0;
        }
        for s in &mut all {
            s.row.mean += s.now;
            s.row.longest = s.row.longest.max(s.now);
            s.now = 0.0;
        }
    }
    let n = n.max(1) as f32;
    let shared = |s: Sum| Row { mean: s.row.mean / n, own: s.row.own / n, calls: s.row.calls / n, ..s.row };
    all.into_iter().map(shared).collect()
}
fn place(all: &mut Vec<Sum>, lane: Lane, group: Group, up: usize, name: &'static str, depth: u8) -> usize {
    if let Some(k) = all.iter().position(|s| s.up == up && s.row.lane == lane && s.row.name == name) {
        return k;
    }
    let above = all.get(up).filter(|s| s.row.depth > 0).map(|s| &s.row.path[..]);
    let path = above.map_or(name.into(), |a| format!("{a}/{name}"));
    let (mean, own, longest, calls) = (0.0, 0.0, 0.0, 0.0);
    let row = Row { lane, group, name, depth, path, mean, own, longest, calls };
    all.push(Sum { row, up, now: 0.0 });
    all.len() - 1
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub lane: Lane,
    pub group: Group,
    pub path: String,
    pub was: f32,
    pub now: f32,
}
impl Change {
    pub fn by(&self) -> f32 {
        self.now - self.was
    }
}
pub fn changes(was: &[Row], now: &[Row]) -> Vec<Change> {
    let find = |all: &[Row], r: &Row| all.iter().find(|o| o.lane == r.lane && o.path == r.path).map(|o| o.mean);
    let one = |r: &Row, was, now| Change { lane: r.lane, group: r.group, path: r.path.clone(), was, now };
    let gone = was.iter().filter(|r| find(now, r).is_none()).map(|r| one(r, r.mean, 0.0));
    let here = now.iter().map(|r| one(r, find(was, r).unwrap_or(0.0), r.mean));
    let mut all: Vec<Change> = here.chain(gone).collect();
    all.sort_by(|a, b| b.by().abs().total_cmp(&a.by().abs()));
    all
}
