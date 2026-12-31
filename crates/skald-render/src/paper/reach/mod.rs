mod code;
mod store;
mod trace;

use super::{
    cmd::layout,
    state::{State, raw},
};
use code::Code;
use skald_gpu::vk;
use std::{
    collections::{HashMap, HashSet},
    fmt::{Display, Formatter},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};
pub(super) use store::Store;
use trace::{From, Place, Reach, Turn, Value};

const MANY: usize = 4096;
const NONE: u32 = u32::MAX;
const MADE: u32 = 1;

pub(super) struct Shader {
    pub name: String,
    pub is_deadly: bool,
    all: Vec<Reach>,
}
impl Shader {
    pub fn read(words: &[u32]) -> Option<Arc<Self>> {
        static KNOWN: LazyLock<Mutex<HashMap<Vec<u32>, Arc<Shader>>>> = LazyLock::new(Default::default);
        if !Code::is_real(words) {
            return None;
        }
        let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        let new = || {
            let c = Code::new(words.to_vec());
            let is_deadly = c.opens_a_moved_cast();
            Arc::new(Self { name: c.entry(), is_deadly, all: trace::reach(&c).into_iter().collect() })
        };
        Some(known.entry(words.to_vec()).or_insert_with(new).clone())
    }
    #[cfg(test)]
    pub fn count(&self) -> [usize; 2] {
        let is_lost = |v: &Value| match v {
            Value::Fixed(_) => false,
            Value::Read(p, _) => p.is_lost(),
            Value::Addr(_) | Value::Lost(_) => true,
        };
        [self.all.len(), self.all.iter().filter(|r| is_lost(&r.value)).count()]
    }
}
impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(p, _) | Self::Addr(p) => write!(f, "{p}"),
            Self::Fixed(_) => write!(f, "a fixed number"),
            Self::Lost(_) => write!(f, "a place that was not found"),
        }
    }
}
#[cfg(test)]
impl Place {
    fn is_lost(&self) -> bool {
        match &self.from {
            From::Push => false,
            From::At(p) => p.is_lost(),
            From::Lost(_) => true,
        }
    }
}
impl Display for Place {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self.from {
            From::Push => write!(f, "push")?,
            From::At(p) => write!(f, "[{p}]")?,
            From::Lost(_) => write!(f, "?")?,
        }
        write!(f, "+{}", self.add)?;
        self.each.iter().try_for_each(|n| write!(f, "+{}k", n.0))
    }
}

pub(super) fn check(s: &mut State, c: vk::CommandBuffer) {
    let Some((all, pushed)) = s.commands.get(&raw(c)).and_then(|c| Some((s.shaders.get(&c.bound)?, &c.pushed))) else {
        return;
    };
    let (mut wrong, mut found, mut games) = (vec![], vec![], false);
    for shader in all {
        for r in &shader.all {
            match &r.value {
                Value::Fixed(NONE) => {}
                Value::Fixed(n) => found.push((shader, r, *n, false)),
                Value::Read(_, turns) if turns.contains(&Turn::Whole) => games = true,
                Value::Read(p, turns) => {
                    let numbers = s.numbers_at(p, pushed, 1).into_iter().filter_map(|(many, n)| Some((many, n?)));
                    let turned = numbers.map(|(many, n)| (turns.iter().fold(n as u32, |n, t| t.to(n)), many));
                    found.extend(turned.map(|(n, many)| (shader, r, n, many)));
                }
                Value::Addr(_) | Value::Lost(_) => {}
            }
        }
    }
    let right: HashSet<_> =
        found.iter().filter(|f| s.shown(f.1, f.2, f.3).is_none()).map(|f| (&f.0.name, &f.1.value, f.2)).collect();
    for (shader, r, n, many) in &found {
        let unused = *n == 0 && r.asked || right.contains(&(&shader.name, &r.value, *n));
        if let Some(why) = s.shown(r, *n, *many).filter(|_| !unused) {
            let (name, table) = (&shader.name, r.binding);
            wrong.push(format!("{name} reaches for picture {n} of table {table} at {}: {why}", r.value));
        }
    }
    if games {
        let image = |table, n| Some(s.views.get(&s.shown.get(&(table, n))?.0)?.image);
        let made: Vec<_> = found.iter().filter(|f| f.1.binding == MADE).filter_map(|f| image(MADE, f.2)).collect();
        let read = Reach { binding: 0, solid: false, whole: false, value: Value::Fixed(0), asked: true };
        let others = s.offered.iter().chain(&s.finished).filter(|n| image(0, **n).is_none_or(|i| !made.contains(&i)));
        for (n, why) in others.filter_map(|n| Some((n, s.shown(&read, *n, true)?))) {
            wrong.push(format!("a shader of the game can reach for picture {n}: {why}"));
        }
    }
    s.tried += found.len();
    s.given += games as usize;
    wrong.into_iter().for_each(|w| s.fault(c, w));
}

impl State {
    fn numbers_at(&self, p: &Place, pushed: &[u8], words: usize) -> Vec<(bool, Option<u64>)> {
        let whole = |all: Vec<Option<u32>>| all.iter().rev().try_fold(0u64, |sum, w| Some(sum << 32 | (*w)? as u64));
        match &p.from {
            From::Lost(_) => vec![],
            From::Push => {
                let word = |k: usize| {
                    let at = p.add as usize + k * 4;
                    let b = pushed.get(at..at + 4)?;
                    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                };
                if p.each.is_empty() { vec![(false, whole((0..words).map(word).collect()))] } else { vec![] }
            }
            From::At(inner) => {
                let mut out = vec![];
                for (many, base) in self.numbers_at(inner, pushed, 2) {
                    let Some(base) = base.filter(|b| *b != 0) else { continue };
                    let Some(room) = self.behind(base) else { continue };
                    let read = self.words(base);
                    for add in spots(p, room, words as u64 * 4) {
                        let word = |k: usize| read(base + add + k as u64 * 4);
                        out.push((many || !p.each.is_empty(), whole((0..words).map(word).collect())));
                    }
                }
                out.truncate(MANY);
                out
            }
        }
    }
    fn shown(&self, r: &Reach, n: u32, many: bool) -> Option<String> {
        let none = n == NONE || n == 0 && r.binding == 0 && !r.solid;
        if none {
            return (!r.asked && !many).then(|| "that means there is none, and the shader does not ask".into());
        }
        let Some((view, want)) = self.shown.get(&(r.binding, n)) else {
            return Some("nothing was ever put there".into());
        };
        let Some(v) = self.views.get(view) else { return Some("its view was never made".into()) };
        let name = &v.name;
        if self.dead.contains(view) || self.dead.contains(&v.image) {
            return Some(format!("{name} is gone"));
        }
        if v.solid != r.solid {
            return Some(format!(
                "{name} is {}, the shader takes it for the other",
                if v.solid { "3D" } else { "flat" }
            ));
        }
        if format!("{:?}", v.format).contains("UINT") != r.whole {
            return Some(format!("{name} is {:?}, the shader reads another kind of number", v.format));
        }
        let p = self.images.get(&v.image)?;
        let mips = p.layouts.iter().enumerate().skip(v.mip as usize).take(v.mips as usize);
        let (mip, is) = mips.filter(|(_, l)| *l != want).next()?;
        Some(format!("{name} mip {mip} has to be {} there, but it is {}", layout(*want), layout(*is)))
    }
}
fn spots(p: &Place, room: u64, size: u64) -> Vec<u64> {
    let mut steps: Vec<_> = p.each.iter().map(|(n, count)| (*n as u64, *count as u64)).filter(|n| n.0 > 0).collect();
    steps.sort_unstable_by(|a, b| b.cmp(a));
    let (mut all, mut room_here) = (vec![0], room);
    for (step, most) in steps {
        let count = (room_here / step).min(MANY as u64).min(most);
        all = all.iter().flat_map(|a| (0..count.max(1)).map(move |k| a + k * step)).take(MANY).collect();
        room_here = step;
    }
    all.into_iter().map(|a| a + p.add as u64).filter(|a| a + size <= room).collect()
}
