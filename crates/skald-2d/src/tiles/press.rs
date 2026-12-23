//! Schneidet die Bilder eines Satzes aus und klebt sie zu einem Bogen zusammen, den die Karte ohne Fugen zeichnet.
use super::{GridKind, auto::compose};
use crate::{Atlas, Paper};
use anyhow::{Result, ensure};

const PAD: u32 = 4;

/// Sammelt die Bilder aller Kacheln in einer Reihe
pub(super) struct Press<'a> {
    pub src: &'a [Option<Paper>; 3],
    pub out: Vec<[Option<Paper>; 3]>,
    pub size: [u32; 2],
    /// Punkte vor dem ersten Bild und zwischen zweien
    pub gaps: [u32; 2],
    pub kind: GridKind,
}
impl Press<'_> {
    pub fn whole(&mut self, at: [u32; 2]) -> Result<u32> {
        let ([w, h], c, [margin, gap]) = (self.size, self.src[0].as_ref().unwrap(), self.gaps);
        let count = |all: u32, s: u32| (all + gap).saturating_sub(margin) / (s + gap);
        let (columns, rows) = (count(c.w, w), count(c.h, h));
        ensure!(
            at[0] < columns && at[1] < rows,
            "column {} row {} lies outside the picture, it has {columns} × {rows} tiles",
            at[0],
            at[1]
        );
        let cut = |p: &Option<Paper>| {
            p.as_ref().map(|p| {
                let mut o = Paper::new(w, h);
                o.put(p, [margin + at[0] * (w + gap), margin + at[1] * (h + gap), w, h], [0, 0]);
                o
            })
        };
        let new = [0, 1, 2].map(|i| cut(&self.src[i]));
        self.out.push(new);
        Ok(self.out.len() as u32 - 1)
    }
    pub fn blob(&mut self, at: [u32; 2], mask: u8) -> u32 {
        let [w, h] = self.size;
        let make = |p: &Option<Paper>| {
            p.as_ref().map(|p| {
                let mut o = Paper::new(w, h);
                compose(p, [at[0] * w, at[1] * h], [w, h], mask, &mut o, [0, 0]);
                o
            })
        };
        let new = [0, 1, 2].map(|i| make(&self.src[i]));
        self.out.push(new);
        self.out.len() as u32 - 1
    }
}

/// Alle Bilder in einen Bogen, mit fortgesetztem Rand gegen Fugen
pub(super) fn glue(all: Vec<[Option<Paper>; 3]>, [w, h]: [u32; 2]) -> Atlas {
    let row = |i: usize| {
        all.first().and_then(|f| f[i].as_ref()).map(|_| {
            let mut out = Paper::new(w, h * all.len() as u32);
            for (k, p) in all.iter().enumerate() {
                p[i].iter().for_each(|p| out.put(p, [0, 0, w, h], [0, k as u32 * h]));
            }
            out
        })
    };
    let cells: Vec<_> = (0..all.len() as u32).map(|k| [0, k * h, w, h]).collect();
    let src = [0, 1, 2].map(row);
    Atlas::pack([&src[0], &src[1], &src[2]], &cells, PAD, true)
}
