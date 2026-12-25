use super::{FRAME, LARGEST, Unpacker, level};
use anyhow::Result;
use rtrb::{Consumer, Producer, RingBuffer};

const CUSHION: usize = 3 * FRAME;
const LONG: usize = 8 * FRAME;
const MOST: usize = 15 * FRAME;
const GAP: i16 = 4;
const EARLY: usize = 2;
const LATE: i16 = -50;

pub struct Live {
    rx: Consumer<f32>,
    begun: bool,
}
impl Live {
    pub fn pull(&mut self, out: &mut [[f32; 2]]) -> bool {
        let have = self.rx.slots();
        self.begun |= have >= CUSHION;
        let n = if self.begun { have.min(out.len()) } else { 0 };
        for o in &mut out[..n] {
            *o = [self.rx.pop().unwrap_or(0.0); 2];
        }
        out[n..].fill([0.0; 2]);
        self.begun &= n == out.len();
        n > 0 || !self.rx.is_abandoned()
    }
}
pub struct Caller {
    d: Unpacker,
    next: Option<u16>,
    early: Vec<(u16, Vec<u8>)>,
    tx: Producer<f32>,
    spare: Option<Live>,
    pub level: f32,
}
impl Caller {
    pub fn new() -> Result<Self> {
        let (tx, l) = pipe();
        Ok(Self { d: Unpacker::new()?, next: None, early: vec![], tx, spare: Some(l), level: 0.0 })
    }
    pub fn line(&mut self) -> Live {
        self.spare.take().unwrap_or_else(|| {
            let (tx, l) = pipe();
            self.tx = tx;
            l
        })
    }
    pub fn hear(&mut self, n: u16, b: &[u8]) {
        if b.is_empty() || b.len() > LARGEST {
            return;
        }
        let ahead = n.wrapping_sub(self.next.unwrap_or(n)) as i16;
        match ahead {
            LATE..=-1 => return,
            1..=GAP => {
                if !self.early.iter().any(|e| e.0 == n) {
                    self.early.push((n, b.to_vec()));
                }
                if self.early.len() > EARLY {
                    self.skip();
                }
            }
            _ => {
                if ahead != 0 {
                    self.early.clear();
                }
                self.play(n, Some(b));
            }
        }
        while let Some(k) = self.early.iter().position(|e| Some(e.0) == self.next) {
            let (n, b) = self.early.swap_remove(k);
            self.play(n, Some(&b));
        }
    }
    fn skip(&mut self) {
        while let Some(n) = self.next.filter(|n| self.early.iter().all(|e| e.0 != *n)) {
            if self.early.iter().all(|e| (e.0.wrapping_sub(n) as i16) < 0) {
                return self.early.clear();
            }
            self.play(n, None);
        }
    }
    fn play(&mut self, n: u16, b: Option<&[u8]>) {
        self.next = Some(n.wrapping_add(1));
        let Some(x) = self.d.unpack(b) else { return };
        self.level = level(&x);
        if let Some(l) = &mut self.spare {
            while l.rx.slots() > CUSHION {
                let _ = l.rx.pop();
            }
        }
        let room = self.tx.slots();
        if room < FRAME || (MOST - room > LONG && self.level < 0.01) {
            return;
        }
        for x in x {
            let _ = self.tx.push(x);
        }
    }
}
fn pipe() -> (Producer<f32>, Live) {
    let (tx, rx) = RingBuffer::new(MOST);
    (tx, Live { rx, begun: false })
}
