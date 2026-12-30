#[cfg(test)]
mod run;
#[cfg(test)]
mod tests;

use super::order::{HEAD, lines};
use std::collections::{BTreeMap, HashMap, HashSet};

const SPIRV_1_4: u32 = 0x0001_0400;
const FORWARD: u32 = 39;
const NAME: u32 = 5;
const EXTENDED: u32 = 12;
const ENTRY: u32 = 15;
const ARRAY: u32 = 28;
const POINTER: u32 = 32;
const FIXED: [u32; 2] = [44, 46];
const FUNCTION: u32 = 54;
const VARIABLE: u32 = 59;
const LOAD: u32 = 61;
const STORE: u32 = 62;
const CHAIN: [u32; 2] = [65, 66];
const DECORATE: u32 = 71;
const DECORATE_PART: u32 = 72;
const NOT_WRITABLE: u32 = 24;
const LOCAL: u32 = 7;
const WHOLE: u32 = 6;

pub(crate) fn tables_once(code: Vec<u32>) -> Vec<u32> {
    moved(&code).unwrap_or(code)
}

fn op(w: &[u32]) -> u32 {
    w[0] & 0xffff
}
fn line(op: u32, rest: &[u32]) -> Vec<u32> {
    [&[(rest.len() as u32 + 1) << 16 | op], rest].concat()
}
fn may_point(w: &[u32]) -> &[u32] {
    match op(w) {
        EXTENDED => &w[5..],
        STORE => &w[1..3],
        DECORATE | DECORATE_PART => &w[1..2],
        0..FUNCTION | 73..=76 | 79 | 81 | 82 | 86..=98 | 246 | 247 | 250 | 251 => &[],
        _ => &w[1..],
    }
}

struct Table {
    pointer: u32,
    filled: Vec<u32>,
    plain: bool,
}
struct Found {
    tables: BTreeMap<u32, Table>,
    of: HashMap<u32, u32>,
}
impl Found {
    fn new(all: &[&[u32]], kinds: &HashMap<u32, &[u32]>) -> Self {
        let fixed: HashSet<u32> = all.iter().filter(|w| FIXED.contains(&op(w))).map(|w| w[2]).collect();
        let list = |pointer: u32| kinds.get(&kinds[&pointer][3]).is_some_and(|k| op(k) == ARRAY);
        let mut f = Self { tables: BTreeMap::new(), of: HashMap::new() };
        for w in all {
            match op(w) {
                VARIABLE if w[3] == LOCAL && w.len() == 4 && list(w[1]) => {
                    f.tables.insert(w[2], Table { pointer: w[1], filled: vec![], plain: true });
                    f.of.insert(w[2], w[2]);
                }
                STORE if w.len() == 3 && f.tables.contains_key(&w[1]) && fixed.contains(&w[2]) => {
                    f.tables.entry(w[1]).and_modify(|t| t.filled.push(w[2]));
                }
                LOAD if f.of.contains_key(&w[3]) => {}
                o if CHAIN.contains(&o) && f.of.contains_key(&w[3]) => {
                    f.of.insert(w[2], f.of[&w[3]]);
                    f.refuse(&w[4..]);
                }
                _ => f.refuse(may_point(w)),
            }
        }
        f.tables.retain(|_, t| t.plain && t.filled.len() == 1);
        f
    }
    fn refuse(&mut self, ids: &[u32]) {
        for table in ids.iter().filter_map(|id| self.of.get(id)) {
            self.tables.entry(*table).and_modify(|t| t.plain = false);
        }
    }
    fn is_table(&self, id: u32) -> bool {
        self.tables.contains_key(&id)
    }
    fn within(&self, pointer: u32) -> bool {
        self.of.get(&pointer).is_some_and(|t| self.is_table(*t))
    }
}

struct Pointers {
    known: HashMap<u32, u32>,
    next: u32,
    new: Vec<u32>,
}
impl Pointers {
    fn to(&mut self, kind: u32) -> u32 {
        *self.known.entry(kind).or_insert_with(|| {
            self.next += 1;
            self.new.extend(line(POINTER, &[self.next - 1, WHOLE, kind]));
            self.next - 1
        })
    }
}

fn moved(code: &[u32]) -> Option<Vec<u32>> {
    let all = lines(code).filter(|_| code[1] >= SPIRV_1_4)?;
    let kinds: HashMap<u32, &[u32]> = all.iter().filter(|w| (19..=33).contains(&op(w))).map(|w| (w[1], *w)).collect();
    let found = Found::new(&all, &kinds);
    if found.tables.is_empty() {
        return None;
    }
    let ready = all.iter().filter(|w| op(w) == POINTER && w[2] == WHOLE).map(|w| (w[3], w[1])).collect();
    let mut pointers = Pointers { known: ready, next: code[3], new: vec![] };
    let (mut first, mut one) = (BTreeMap::new(), HashMap::new());
    for (id, t) in &found.tables {
        one.insert(*id, *first.entry((t.pointer, t.filled[0])).or_insert(*id));
    }
    let same = |id: u32| one.get(&id).copied().unwrap_or(id);
    let shared: Vec<u32> = first.values().copied().collect();

    let mut body = vec![];
    let start = all.iter().position(|w| op(w) == FUNCTION)?;
    for w in &all[start..] {
        match op(w) {
            VARIABLE if found.is_table(w[2]) => {}
            STORE if found.is_table(w[1]) => {}
            LOAD if found.is_table(w[3]) => body.extend(line(LOAD, &[&[w[1], w[2], same(w[3])], &w[4..]].concat())),
            o if CHAIN.contains(&o) && found.within(w[3]) => {
                let kind = pointers.to(kinds[&w[1]][3]);
                body.extend(line(o, &[&[kind, w[2], same(w[3])], &w[4..]].concat()));
            }
            _ => body.extend(*w),
        }
    }
    let mut variables = vec![];
    for ((pointer, filled), id) in &first {
        let kind = pointers.to(kinds[pointer][3]);
        variables.extend(line(VARIABLE, &[kind, *id, WHOLE, *filled]));
    }
    let types = all.iter().position(|w| (19..=33).contains(&op(w)) || op(w) == FORWARD)?;
    let mut head = code[..HEAD].to_vec();
    head[3] = pointers.next;
    for w in &all[..types] {
        match op(w) {
            NAME if found.is_table(w[1]) && same(w[1]) != w[1] => {}
            ENTRY => head.extend(line(ENTRY, &[&w[1..], &shared].concat())),
            _ => head.extend(*w),
        }
    }
    shared.iter().for_each(|id| head.extend(line(DECORATE, &[*id, NOT_WRITABLE])));
    Some([head, all[types..start].concat(), pointers.new, variables, body].concat())
}
