use std::collections::HashMap;

pub(super) mod op {
    pub const ENTRY: u32 = 15;
    pub const TYPE_INT: u32 = 21;
    pub const TYPE_FLOAT: u32 = 22;
    pub const TYPE_VECTOR: u32 = 23;
    pub const TYPE_MATRIX: u32 = 24;
    pub const TYPE_IMAGE: u32 = 25;
    pub const TYPE_ARRAY: u32 = 28;
    pub const TYPE_RUNTIME_ARRAY: u32 = 29;
    pub const TYPE_STRUCT: u32 = 30;
    pub const TYPE_POINTER: u32 = 32;
    pub const CONSTANT: u32 = 43;
    pub const FUNCTION: u32 = 54;
    pub const PARAMETER: u32 = 55;
    pub const CALL: u32 = 57;
    pub const VARIABLE: u32 = 59;
    pub const LOAD: u32 = 61;
    pub const STORE: u32 = 62;
    pub const CHAIN: u32 = 65;
    pub const CHAIN_INSIDE: u32 = 66;
    pub const PTR_CHAIN: u32 = 67;
    pub const PTR_CHAIN_INSIDE: u32 = 70;
    pub const DECORATE: u32 = 71;
    pub const MEMBER_DECORATE: u32 = 72;
    pub const CONSTRUCT: u32 = 80;
    pub const EXTRACT: u32 = 81;
    pub const COPY: u32 = 83;
    pub const TO_WHOLE: u32 = 109;
    pub const TO_SIGNED: u32 = 110;
    pub const U_CONVERT: u32 = 113;
    pub const TO_PTR: u32 = 120;
    pub const BITCAST: u32 = 124;
    pub const ADD: u32 = 128;
    pub const SUB: u32 = 130;
    pub const SELECT: u32 = 169;
    pub const EQUAL: u32 = 170;
    pub const LAST_COMPARE: u32 = 191;
    pub const SHIFT_RIGHT: u32 = 194;
    pub const AND: u32 = 199;
    pub const FIELD: u32 = 203;
    pub const PHI: u32 = 245;
    pub const RETURN_VALUE: u32 = 254;
}
pub(super) const ENDLESS: u32 = u32::MAX;
const STRIDE: u32 = 6;
const MATRIX_STRIDE: u32 = 7;
const BINDING: u32 = 33;
const SET: u32 = 34;
const OFFSET: u32 = 35;

#[derive(Default)]
pub(super) struct Code {
    words: Vec<u32>,
    at: HashMap<u32, usize>,
    pub starts: Vec<usize>,
    marks: HashMap<(u32, u32), u32>,
    member: HashMap<(u32, u32, u32), u32>,
    pub params: HashMap<u32, (u32, usize)>,
    pub calls: HashMap<u32, Vec<usize>>,
    pub returns: HashMap<u32, Vec<u32>>,
    pub stores: Vec<(u32, u32)>,
}
impl Code {
    pub fn new(words: Vec<u32>) -> Self {
        let mut c = Self { words, ..Default::default() };
        let (mut i, mut inside, mut nr) = (5, 0, 0);
        while i < c.words.len() {
            let (kind, n) = (c.words[i] & 0xffff, (c.words[i] >> 16).max(1) as usize);
            let w = &c.words[i..(i + n).min(c.words.len())];
            if let Some(id) = made(kind).and_then(|k| w.get(k)) {
                c.at.insert(*id, i);
            }
            match kind {
                op::DECORATE => drop(c.marks.insert((w[1], w[2]), w.get(3).copied().unwrap_or(1))),
                op::MEMBER_DECORATE => drop(c.member.insert((w[1], w[2], w[3]), w.get(4).copied().unwrap_or(1))),
                op::FUNCTION => (inside, nr) = (w[2], 0),
                op::PARAMETER => {
                    c.params.insert(w[2], (inside, nr));
                    nr += 1;
                }
                op::CALL => c.calls.entry(w[3]).or_default().push(i),
                op::RETURN_VALUE => c.returns.entry(inside).or_default().push(w[1]),
                op::STORE => c.stores.push((w[1], w[2])),
                op::VARIABLE if w.len() > 4 => c.stores.push((w[2], w[4])),
                _ => {}
            }
            c.starts.push(i);
            i += n;
        }
        c
    }
    pub fn is_real(words: &[u32]) -> bool {
        words.len() > 5 && words[1] >> 17 == 0
    }
    pub fn entry(&self) -> String {
        let all = self.starts.iter().map(|i| self.line(*i)).filter(|l| l.0 == op::ENTRY);
        let text = |w: &[u32]| {
            let bytes: Vec<u8> = w[2..].iter().flat_map(|w| w.to_le_bytes()).take_while(|b| *b != 0).collect();
            String::from_utf8_lossy(&bytes).into_owned()
        };
        all.map(|l| text(l.1)).collect::<Vec<_>>().join(" + ")
    }
    pub fn line(&self, i: usize) -> (u32, &[u32]) {
        let n = (self.words[i] >> 16).max(1) as usize;
        (self.words[i] & 0xffff, &self.words[i + 1..(i + n).min(self.words.len())])
    }
    pub fn of(&self, id: u32) -> (u32, &[u32]) {
        self.at.get(&id).map_or((0, &[]), |i| self.line(*i))
    }
    pub fn opens_a_moved_cast(&self) -> bool {
        let moves = |kind| matches!(kind, op::PTR_CHAIN | op::PTR_CHAIN_INSIDE);
        let steps = |kind| moves(kind) || matches!(kind, op::CHAIN | op::CHAIN_INSIDE);
        self.starts.iter().map(|i| self.line(*i)).filter(|l| steps(l.0)).any(|(_, w)| {
            let (kind, from) = self.of(w[2]);
            kind == op::BITCAST && moves(self.of(from[2]).0)
        })
    }
    pub fn constant(&self, id: u32) -> Option<u32> {
        let (kind, w) = self.of(id);
        (kind == op::CONSTANT).then(|| w[2])
    }
    pub fn type_of(&self, id: u32) -> u32 {
        self.of(id).1.first().copied().unwrap_or(0)
    }
    pub fn pointee(&self, ty: u32) -> u32 {
        match self.of(ty) {
            (op::TYPE_POINTER, w) => w[2],
            _ => 0,
        }
    }
    pub fn place(&self, var: u32) -> Option<[u32; 2]> {
        Some([*self.marks.get(&(var, SET))?, *self.marks.get(&(var, BINDING))?])
    }
    pub fn stride(&self, ty: u32) -> Option<u32> {
        self.marks.get(&(ty, STRIDE)).copied()
    }
    pub fn within(&self, ty: u32, holder: Option<(u32, u32)>, nr: Option<u32>) -> Option<(u32, Step)> {
        let every = |size: u32, count: u32| nr.map_or(Step::Each(size, count), |n| Step::Add(n * size));
        match self.of(ty) {
            (op::TYPE_STRUCT, w) => {
                let n = nr?;
                let inner = *w.get(1 + n as usize)?;
                Some((inner, Step::Add(*self.member.get(&(ty, n, OFFSET)).unwrap_or(&0))))
            }
            (op::TYPE_ARRAY, w) => {
                Some((w[1], every(self.stride(ty).unwrap_or(0), self.constant(w[2]).unwrap_or(ENDLESS))))
            }
            (op::TYPE_RUNTIME_ARRAY, w) => Some((w[1], every(self.stride(ty).unwrap_or(0), ENDLESS))),
            (op::TYPE_VECTOR, w) => Some((w[1], every(self.size(w[1]), w[2]))),
            (op::TYPE_MATRIX, w) => {
                let held = holder.and_then(|(s, m)| self.member.get(&(s, m, MATRIX_STRIDE)));
                Some((w[1], every(held.copied().unwrap_or_else(|| self.size(w[1])), w[2])))
            }
            _ => None,
        }
    }
    fn size(&self, ty: u32) -> u32 {
        match self.of(ty) {
            (op::TYPE_INT | op::TYPE_FLOAT, w) => w[1] / 8,
            (op::TYPE_VECTOR, w) => w[2] * self.size(w[1]),
            _ => 8,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Step {
    Add(u32),
    Each(u32, u32),
}
fn made(kind: u32) -> Option<usize> {
    match kind {
        19..=39 => Some(1),
        op::STORE | 63 | op::DECORATE | op::MEMBER_DECORATE | 0..=8 | 14..=17 | 56 | 246..=255 | 224 | 225 | 99 => None,
        _ => Some(2),
    }
}

#[test]
fn a_moved_pointer_that_is_cast_and_opened_is_found() {
    let found = |lines: &[&[u32]]| {
        let mut words = vec![0; 5];
        lines.iter().for_each(|l| words.extend([(l.len() as u32) << 16 | l[0]].iter().chain(&l[1..])));
        Code::new(words).opens_a_moved_cast()
    };
    let (moved, loaded, cast) = ([op::PTR_CHAIN, 1, 2, 9, 9], [op::LOAD, 1, 2, 9], [op::BITCAST, 1, 3, 2]);
    let field = |of| [op::CHAIN, 1, 5, of, 9];
    assert!(found(&[&moved, &cast, &field(3)]));
    assert!(found(&[&moved, &cast, &[op::PTR_CHAIN, 1, 5, 3, 9]]));
    assert!(!found(&[&moved, &field(2)]), "nothing is cast");
    assert!(!found(&[&loaded, &cast, &field(3)]), "nothing is moved");
    assert!(!found(&[&moved, &cast, &[op::LOAD, 1, 5, 3]]), "it is read as a whole");
    assert!(!found(&[&moved, &cast, &[op::PHI, 1, 4, 3, 8, 7, 6], &field(4)]), "one of two pointers");
}
