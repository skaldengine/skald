//! Kacheln in einer Datei ablegen und lesen.
use crate::{Jump, JumpKind, Poly, Tile};
use anyhow::{Result, bail};
use bytemuck::Pod;
use glam::Vec3;
use std::{collections::BTreeMap, sync::Arc};

const MAGIC: &[u8; 8] = b"SKNAV\x02\0\0";

pub fn write_tiles<'a>(tiles: impl Iterator<Item = (u128, &'a Tile)>) -> Vec<u8> {
    let mut o = MAGIC.to_vec();
    for (key, t) in tiles {
        o.extend(key.to_le_bytes());
        put(&mut o, &[t.at.0, t.at.1]);
        put(&mut o, &t.verts);
        let polys = t.polys.iter().map(|p| [p.first, p.n as u16 | (p.area as u16) << 8, p.island]);
        put(&mut o, &polys.collect::<Vec<_>>());
        put(&mut o, &t.polys.iter().map(|p| p.mid).collect::<Vec<_>>());
        put(&mut o, &t.ring);
        put(&mut o, &t.near);
        put(&mut o, &t.jumps.iter().map(|j| [j.kind as u16, j.poly]).collect::<Vec<_>>());
        put(&mut o, &t.jumps.iter().map(|j| [j.from, j.to]).collect::<Vec<_>>());
        put(&mut o, &[t.islands, t.fields]);
        put(&mut o, &[t.field, t.base]);
        put(&mut o, &t.start);
        put(&mut o, &t.stands.iter().map(|s| [s.0, s.1 as i16]).collect::<Vec<_>>());
    }
    o
}
fn put<T: Pod>(o: &mut Vec<u8>, v: &[T]) {
    o.extend((v.len() as u32).to_le_bytes());
    o.extend(bytemuck::cast_slice::<T, u8>(v));
}
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if n > self.0.len() {
            bail!("the navigation file is cut off, delete it and it is built again");
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn list<T: Pod>(&mut self) -> Result<Vec<T>> {
        let n = u32::from_le_bytes(self.take(4)?.try_into()?) as usize;
        let b = self.take(n.saturating_mul(size_of::<T>()))?;
        Ok(b.chunks_exact(size_of::<T>()).map(bytemuck::pod_read_unaligned).collect())
    }
    fn pair<T: Pod>(&mut self) -> Result<(T, T)> {
        match self.list::<T>()?[..] {
            [a, b] => Ok((a, b)),
            _ => bail!("the navigation file is damaged, delete it and it is built again"),
        }
    }
}
/// Kacheln nach ihrem Inhalt, siehe `Key`
pub fn read_tiles(b: &[u8]) -> Result<BTreeMap<u128, Arc<Tile>>> {
    let mut r = Reader(b);
    if r.take(8)? != MAGIC {
        bail!("this is not a navigation file of this version");
    }
    let mut out = BTreeMap::new();
    while !r.0.is_empty() {
        let key = u128::from_le_bytes(r.take(16)?.try_into()?);
        let (at, verts) = (r.pair()?, r.list()?);
        let polys = r.list::<[u16; 3]>()?;
        let mids = r.list::<Vec3>()?;
        let poly = |(p, mid): (&[u16; 3], &Vec3)| {
            let (n, area) = (p[1] as u8, (p[1] >> 8) as u8);
            Poly { first: p[0], n, area, island: p[2], mid: *mid }
        };
        let polys = polys.iter().zip(&mids).map(poly).collect();
        let (ring, near) = (r.list()?, r.list()?);
        let (kinds, ends) = (r.list::<[u16; 2]>()?, r.list::<[Vec3; 2]>()?);
        let jump = |(k, e): (&[u16; 2], &[Vec3; 2])| {
            let kind = JumpKind::ALL[k[0] as usize % 5];
            Jump { kind, from: e[0], to: e[1], poly: k[1] }
        };
        let jumps = kinds.iter().zip(&ends).map(jump).collect();
        let ((islands, fields), (field, base)) = (r.pair()?, r.pair()?);
        let start = r.list()?;
        let stands = r.list::<[i16; 2]>()?.iter().map(|s| (s[0], s[1] as u16)).collect();
        let t = Tile { at, verts, polys, ring, near, jumps, islands, fields, field, base, start, stands };
        out.insert(key, Arc::new(t));
    }
    Ok(out)
}
