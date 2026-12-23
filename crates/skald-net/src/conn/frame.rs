//! Was in einem Paket steht: Stücke von Strömen, Sendungen, Teile großer Sendungen, Abschied.
use super::{ROOM, STREAMS};
use std::collections::{BTreeMap, VecDeque};

pub(super) enum Frame<'a> {
    Stream(usize, u64, &'a [u8]),
    Card(&'a [u8]),
    /// Sendung, Teil, Anzahl der Teile
    Part(u16, u8, u8, &'a [u8]),
    Bye(&'a [u8]),
    /// Nur damit eine Bestätigung kommt
    Ping,
}
/// Kopf eines Stücks: Art und Strom, Stelle, Länge
pub(super) const PIECE: usize = 1 + 6 + 2;
/// Größte zerlegte Sendung
const PARTS: usize = 32;

pub(super) fn put(out: &mut Vec<u8>, f: &Frame) {
    let body: &[u8] = match f {
        Frame::Stream(s, at, b) => {
            out.push(1 | (*s as u8) << 4);
            out.extend(&at.to_le_bytes()[..6]);
            b
        }
        Frame::Card(b) => {
            out.push(2);
            b
        }
        Frame::Part(id, k, n, b) => {
            out.push(3);
            out.extend(id.to_le_bytes());
            out.extend([*k, *n]);
            b
        }
        Frame::Bye(b) => {
            out.push(4);
            b
        }
        Frame::Ping => {
            out.push(5);
            &[]
        }
    };
    out.extend((body.len() as u16).to_le_bytes());
    out.extend(body);
}
fn cut<'a>(b: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (a, rest) = b.split_at_checked(n)?;
    *b = rest;
    Some(a)
}
/// Nächstes Stück. `None`, wenn das Paket dort unverständlich ist
pub(super) fn get<'a>(b: &mut &'a [u8]) -> Option<Frame<'a>> {
    let kind = cut(b, 1)?[0];
    let mut head = [0u8; 8];
    let n = match kind & 15 {
        1 => 6,
        3 => 4,
        2 | 4 | 5 => 0,
        _ => return None,
    };
    head[..n].copy_from_slice(cut(b, n)?);
    let len = cut(b, 2)?;
    let body = cut(b, u16::from_le_bytes([len[0], len[1]]) as usize)?;
    Some(match kind & 15 {
        1 if ((kind >> 4) as usize) < STREAMS => Frame::Stream((kind >> 4) as usize, u64::from_le_bytes(head), body),
        2 => Frame::Card(body),
        3 => Frame::Part(u16::from_le_bytes([head[0], head[1]]), head[2], head[3], body),
        4 => Frame::Bye(body),
        5 => Frame::Ping,
        _ => return None,
    })
}
/// Zerlegt große Sendungen und setzt sie wieder zusammen. Fehlt ein Teil, ist die ganze Sendung verloren
#[derive(Default)]
pub(super) struct Parts {
    next: u16,
    open: BTreeMap<u16, Vec<Option<Vec<u8>>>>,
    /// Die ältesten zuerst
    order: VecDeque<u16>,
}
/// So viel steht in einem Teil
const EACH: usize = ROOM - 8;
impl Parts {
    pub fn split(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        let n = data.len().div_ceil(EACH);
        if n > PARTS {
            return vec![];
        }
        self.next = self.next.wrapping_add(1);
        let part = |(k, c): (usize, &[u8])| {
            let mut v = vec![];
            put(&mut v, &Frame::Part(self.next, k as u8, n as u8, c));
            v
        };
        data.chunks(EACH).enumerate().map(part).collect()
    }
    pub fn take(&mut self, id: u16, k: u8, n: u8, b: &[u8]) -> Option<Vec<u8>> {
        let (k, n) = (k as usize, n as usize);
        if !(2..=PARTS).contains(&n) || k >= n || b.len() > EACH {
            return None;
        }
        if !self.open.contains_key(&id) {
            if self.order.len() >= 4 {
                self.order.pop_front().and_then(|o| self.open.remove(&o));
            }
            self.order.push_back(id);
            self.open.insert(id, vec![None; n]);
        }
        let all = self.open.get_mut(&id)?;
        *all.get_mut(k)? = Some(b.to_vec());
        if all.iter().any(Option::is_none) {
            return None;
        }
        self.order.retain(|o| *o != id);
        Some(self.open.remove(&id)?.into_iter().flatten().flatten().collect())
    }
}
