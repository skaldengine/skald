//! Die Stimme eines anderen: Stücke ordnen, Lücken füllen, einen kleinen Vorrat halten, damit nichts stockt.
use super::{FRAME, LARGEST, Unpacker, level};
use anyhow::Result;
use rtrb::{Consumer, Producer, RingBuffer};

/// Erst mit so viel Vorrat geht es los (60 ms)
const CUSHION: usize = 3 * FRAME;
/// Ab hier fallen leise Stücke weg, bis der Vorrat wieder klein ist
const LONG: usize = 8 * FRAME;
const MOST: usize = 15 * FRAME;
/// So viele fehlende Stücke werden geraten, sonst ist es ein neuer Anfang
const GAP: i16 = 4;
/// So viele zu frühe warten auf das, was vor ihnen fehlt
const EARLY: usize = 2;
/// Was um weniger zurückliegt, kommt zu spät
const LATE: i16 = -50;

/// Das Ende im Mischer
pub struct Live {
    rx: Consumer<f32>,
    begun: bool,
}
impl Live {
    /// Füllt `out` ganz, notfalls mit Stille. `false`: Es kommt nie mehr etwas
    pub fn pull(&mut self, out: &mut [[f32; 2]]) -> bool {
        let have = self.rx.slots();
        self.begun |= have >= CUSHION;
        let n = if self.begun { have.min(out.len()) } else { 0 };
        for o in &mut out[..n] {
            *o = [self.rx.pop().unwrap_or(0.0); 2];
        }
        out[n..].fill([0.0; 2]);
        // Leer: wieder einen Vorrat sammeln, statt bei jedem Stück zu stocken
        self.begun &= n == out.len();
        n > 0 || !self.rx.is_abandoned()
    }
}
pub struct Caller {
    d: Unpacker,
    /// Nummer des nächsten Stücks
    next: Option<u16>,
    early: Vec<(u16, Vec<u8>)>,
    tx: Producer<f32>,
    /// Noch hört niemand zu
    spare: Option<Live>,
    /// Lautstärke des letzten Stücks, 0..1
    pub level: f32,
}
impl Caller {
    pub fn new() -> Result<Self> {
        let (tx, l) = pipe();
        Ok(Self { d: Unpacker::new()?, next: None, early: vec![], tx, spare: Some(l), level: 0.0 })
    }
    /// Zum Abspielen. Ein früheres Ende bekommt nichts mehr
    pub fn line(&mut self) -> Live {
        self.spare.take().unwrap_or_else(|| {
            let (tx, l) = pipe();
            self.tx = tx;
            l
        })
    }
    /// Stück mit dieser Nummer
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
    /// Was fehlt, kommt nicht mehr: raten bis zum ersten, das da ist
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
            // Solange niemand zuhört, zählt nur das Neueste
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
