use std::collections::{HashMap, HashSet};

pub(crate) const HEAD: usize = 5;
const FORWARD: u32 = 39;
const FUNCTION: u32 = 54;

pub(crate) fn lines(code: &[u32]) -> Option<Vec<&[u32]>> {
    let mut all = vec![];
    let mut rest = code.get(HEAD..)?;
    while let Some(first) = rest.first() {
        let (one, more) = rest.split_at_checked((first >> 16) as usize).filter(|x| !x.0.is_empty())?;
        all.push(one);
        rest = more;
    }
    Some(all)
}
pub(crate) fn types_first(code: Vec<u32>) -> Vec<u32> {
    sorted(&code).unwrap_or(code)
}

fn made(w: &[u32]) -> Option<(u32, Vec<&[u32]>)> {
    let none: &[u32] = &[];
    let parts = match w[0] & 0xffff {
        19..=22 | 26 | 31 | 4472 | 5341 => (1, vec![none]),
        23..=25 | 27 | 29 => (1, vec![w.get(2..3)?]),
        28 => (1, vec![w.get(2..4)?]),
        30 | 33 => (1, vec![w.get(2..)?]),
        32 => (1, vec![w.get(3..4)?]),
        1 | 41..=43 | 46 | 48..=50 => (2, vec![w.get(1..2)?]),
        44 | 51 => (2, vec![w.get(1..2)?, w.get(3..)?]),
        59 => (2, vec![w.get(1..2)?, w.get(4..)?]),
        _ => return None,
    };
    Some((*w.get(parts.0)?, parts.1))
}

struct Sorter<'a> {
    lines: HashMap<u32, (&'a [u32], Vec<u32>)>,
    loops: HashSet<u32>,
    done: HashSet<u32>,
    out: Vec<u32>,
}
impl Sorter<'_> {
    fn reaches(&self, from: u32, goal: u32, seen: &mut HashSet<u32>) -> bool {
        let Some((_, needs)) = self.lines.get(&from) else { return false };
        needs.iter().any(|n| *n == goal || seen.insert(*n) && self.reaches(*n, goal, seen))
    }
    fn put(&mut self, id: u32) {
        if !self.done.insert(id) {
            return;
        }
        let Some((line, needs)) = self.lines.get(&id).cloned() else { return };
        for n in needs.into_iter().filter(|n| !self.loops.contains(n)).collect::<Vec<_>>() {
            self.put(n);
        }
        self.out.extend(line);
    }
}

fn sorted(code: &[u32]) -> Option<Vec<u32>> {
    let all = lines(code)?;
    let is = |w: &[u32], what: u32| w[0] & 0xffff == what;
    let first = all.iter().position(|w| is(w, FORWARD) || made(w).is_some())?;
    let end = all.iter().position(|w| is(w, FUNCTION))?;
    let middle = all.get(first..end)?;
    let ahead: Vec<&[u32]> = middle.iter().copied().filter(|w| is(w, FORWARD)).collect();
    if ahead.is_empty() {
        return None;
    }
    let mut turns = vec![];
    let mut known = HashMap::new();
    for w in middle.iter().filter(|w| !is(w, FORWARD)) {
        let (id, needs) = made(w)?;
        turns.push(id);
        known.insert(id, (*w, needs.concat()));
    }
    let mut s = Sorter { lines: known, loops: HashSet::new(), done: HashSet::new(), out: vec![] };
    for w in ahead {
        if s.reaches(w[1], w[1], &mut HashSet::new()) {
            s.loops.insert(w[1]);
            s.out.extend(w);
        }
    }
    turns.into_iter().for_each(|id| s.put(id));
    Some([code[..HEAD].to_vec(), all[..first].concat(), s.out, all[end..].concat()].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(all: &[&[u32]]) -> Vec<u32> {
        let mut code = vec![0x0723_0203, 0x0001_0600, 0, 60, 0];
        for one in all {
            code.push((one.len() as u32) << 16 | one[0]);
            code.extend(&one[1..]);
        }
        code
    }
    const FLOAT: &[u32] = &[22, 1, 32];
    const AHEAD: &[u32] = &[39, 2, 5349];
    const PUSH: &[u32] = &[30, 3, 2];
    const CORNER: &[u32] = &[30, 4, 1];
    const POINTER: &[u32] = &[32, 2, 5349, 4];
    const BODY: &[u32] = &[54, 9, 8, 0, 7];

    #[test]
    fn a_pointer_comes_after_what_it_points_to_and_before_its_first_use() {
        let code = module(&[&[17, 1], FLOAT, AHEAD, PUSH, CORNER, POINTER, BODY]);
        assert_eq!(types_first(code), module(&[&[17, 1], FLOAT, CORNER, POINTER, PUSH, BODY]));
    }
    #[test]
    fn a_struct_that_points_to_itself_keeps_its_announcement() {
        let list: &[u32] = &[30, 4, 1, 2];
        let code = module(&[AHEAD, FLOAT, list, POINTER, PUSH, BODY]);
        assert_eq!(types_first(code.clone()), code);
    }
    #[test]
    fn what_is_not_understood_stays_as_it_is() {
        for all in [&[FLOAT, CORNER, POINTER, PUSH, BODY][..], &[AHEAD, FLOAT, &[4999, 7], POINTER, BODY], &[AHEAD]] {
            assert_eq!(types_first(module(all)), module(all));
        }
        for code in [vec![], vec![0x0723_0203], vec![0, 0, 0, 0, 0, 0], vec![0, 0, 0, 0, 0, 9 << 16 | 39, 1]] {
            assert_eq!(types_first(code.clone()), code);
        }
    }
}
