//! Kurze Listen, auf die Zeilen der Instanztabelle zeigen: Materialien umgefärbter Dinge, ihre Aufkleber, der Boden einer
//! Landschaft. Jede behält ihren Platz auf der Karte. Läge sie jedes Bild woanders, wäre auch jede Zeile, die auf sie
//! zeigt, jedes Bild eine andere.
use super::Mirror;
use anyhow::Result;
use bytemuck::{NoUninit, cast_slice, cast_slice_mut};
use skald_gpu::{Buffer, Cmd};
use std::collections::HashMap;

/// Jede Liste beginnt auf so einer Zeile
type Line = [u64; 8];
const LINE: u64 = size_of::<Line>() as u64;
/// Ab so vielen Zeilen wird aufgeräumt, wenn das meiste davon niemand mehr braucht
const LOOSE: usize = 1024;

/// Wem eine Liste gehört. Zahlen sind Adressen im Speicher des Prozessors: Liegt dort inzwischen etwas anderes, steht
/// trotzdem das Richtige da, denn der Inhalt kommt in jedem Bild neu
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Of {
    /// Netz und Umfärbung
    Paint(u32, usize),
    Stickers(usize),
    Land,
}
/// Erste Zeile und wie viele
type Spot = (usize, usize);
#[derive(Default)]
pub struct Beside {
    lines: Vec<Line>,
    spots: HashMap<Of, Spot>,
    /// So viele Zeilen braucht dieses Bild
    live: usize,
    buf: Option<Buffer>,
    card: Mirror<Line>,
}
impl Beside {
    /// Vor dem ersten [`Self::put`] eines Bildes
    pub fn begin(&mut self) {
        if self.lines.len() > LOOSE && self.live * 4 < self.lines.len() {
            self.lines.clear();
            self.spots.clear();
        }
        self.live = 0;
    }
    /// Rückgabe: so viele Bytes hinter der Adresse, die [`Self::settle`] nennt
    pub fn put<T: NoUninit>(&mut self, of: Of, d: &[T]) -> u64 {
        let d: &[u8] = cast_slice(d);
        let n = d.len().div_ceil(LINE as usize);
        let at = match self.spots.get(&of) {
            Some(s) if s.1 == n => s.0,
            _ => {
                let at = self.lines.len();
                self.lines.resize(at + n, [0; 8]);
                self.spots.insert(of, (at, n));
                at
            }
        };
        cast_slice_mut::<Line, u8>(&mut self.lines[at..at + n])[..d.len()].copy_from_slice(d);
        self.live += n;
        at as u64 * LINE
    }
    /// Geändertes hinauf. Rückgabe: Adresse, 0 = es gibt nichts
    pub fn settle(&mut self, cmd: &Cmd) -> Result<u64> {
        let need = self.lines.len() as u64 * LINE;
        if self.buf.as_ref().is_none_or(|b| b.size < need) {
            if need == 0 {
                return Ok(0);
            }
            self.buf = Some(cmd.gpu.gpu_buffer("beside the instances", need.next_power_of_two().max(LINE * 64))?);
            self.card.forget();
        }
        let Some(buf) = &self.buf else { return Ok(0) };
        let parts = self.card.news(&self.lines);
        if !parts.is_empty() {
            cmd.barrier();
            self.card.send(cmd, buf, &self.lines, &parts);
            cmd.barrier();
        }
        Ok(buf.addr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_list_stays_where_it_is() {
        let mut b = Beside::default();
        b.begin();
        let at = [b.put(Of::Land, &[1u32; 20]), b.put(Of::Paint(3, 8), &[2u32; 3]), b.put(Of::Paint(4, 8), &[3u32; 3])];
        assert_eq!(at, [0, 128, 192]);
        b.begin();
        assert_eq!(b.put(Of::Paint(4, 8), &[9u32; 2]), 192);
        assert_eq!(cast_slice::<Line, u32>(&b.lines[3..])[..3], [9, 9, 3]);
        // Eine längere passt dort nicht mehr hinein
        assert_eq!(b.put(Of::Paint(4, 8), &[9u32; 17]), 256);
    }
    #[test]
    fn what_nobody_needs_goes_at_some_point() {
        let mut b = Beside::default();
        for n in 0..5000 {
            b.begin();
            b.put(Of::Stickers(n), &[n as u32]);
            assert!(b.lines.len() <= LOOSE + 1);
        }
    }
}
