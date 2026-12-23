//! Schneidet die Bilder eines Satzes aus und klebt sie zu einem Bogen zusammen, den die Karte ohne Fugen zeichnet.
use super::auto::compose;
use crate::{Atlas, Paper};
use anyhow::{Result, ensure};

const PAD: u32 = 4;

/// Sammelt die Bilder aller Kacheln in einer Reihe
pub(super) struct Press<'a> {
    pub src: &'a [Option<Paper>; 3],
    pub out: Vec<[Option<Paper>; 3]>,
    pub size: u32,
}
impl Press<'_> {
    pub fn whole(&mut self, at: [u32; 2]) -> Result<u32> {
        let (s, c) = (self.size, self.src[0].as_ref().unwrap());
        ensure!(
            (at[0] + 1) * s <= c.w && (at[1] + 1) * s <= c.h,
            "column {} row {} lies outside the picture, it has {} × {} tiles",
            at[0],
            at[1],
            c.w / s,
            c.h / s
        );
        let cut = |p: &Option<Paper>| {
            p.as_ref().map(|p| {
                let mut o = Paper::new(s, s);
                o.put(p, [at[0] * s, at[1] * s, s, s], [0, 0]);
                o
            })
        };
        let new = [0, 1, 2].map(|i| cut(&self.src[i]));
        self.out.push(new);
        Ok(self.out.len() as u32 - 1)
    }
    pub fn blob(&mut self, at: [u32; 2], mask: u8) -> u32 {
        let s = self.size;
        let make = |p: &Option<Paper>| {
            p.as_ref().map(|p| {
                let mut o = Paper::new(s, s);
                compose(p, [at[0] * s, at[1] * s], [s, s], mask, &mut o, [0, 0]);
                o
            })
        };
        let new = [0, 1, 2].map(|i| make(&self.src[i]));
        self.out.push(new);
        self.out.len() as u32 - 1
    }
}

/// Alle Bilder in einen Bogen, mit fortgesetztem Rand gegen Fugen
pub(super) fn glue(all: Vec<[Option<Paper>; 3]>, s: u32) -> Atlas {
    let row = |i: usize| {
        all.first().and_then(|f| f[i].as_ref()).map(|_| {
            let mut out = Paper::new(s, s * all.len() as u32);
            for (k, p) in all.iter().enumerate() {
                p[i].iter().for_each(|p| out.put(p, [0, 0, s, s], [0, k as u32 * s]));
            }
            out
        })
    };
    let cells: Vec<_> = (0..all.len() as u32).map(|k| [0, k * s, s, s]).collect();
    let src = [0, 1, 2].map(row);
    Atlas::pack([&src[0], &src[1], &src[2]], &cells, PAD, true)
}
