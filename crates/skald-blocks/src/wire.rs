//! Änderungen verpackt, für Spielstände und durchs Netz. Vorn stehen die Namen der Blöcke: So bleibt ein alter Stand
//! richtig, auch wenn das Spiel inzwischen neue Blöcke hat.
use crate::{
    cell::{CELLS, Cell, Key},
    stand::{Edits, Marks},
    stock::Stock,
};
use anyhow::{Context, Result, bail, ensure};
use glam::IVec3;
use std::{collections::BTreeMap, sync::Arc};

/// Erste Bytes, mit der Fassung
const HEAD: [u8; 4] = *b"SKB1";
/// Mehr packt niemand aus, was immer in der Datei steht
const MOST: usize = 256 << 20;

/// Schreibt und liest einzelne Zahlen, kleine kurz
#[derive(Default)]
pub struct Wire(pub Vec<u8>);
impl Wire {
    pub fn put(&mut self, mut v: u32) {
        while v >= 0x80 {
            self.0.push(v as u8 | 0x80);
            v >>= 7;
        }
        self.0.push(v as u8);
    }
    /// Auch unter null
    pub fn put_signed(&mut self, v: i32) {
        self.put((v << 1 ^ v >> 31) as u32);
    }
    pub fn take(from: &mut &[u8]) -> Result<u32> {
        let mut v = 0u32;
        for shift in (0..35).step_by(7) {
            let (b, rest) = from.split_first().context("the block data ends too early")?;
            *from = rest;
            v |= ((b & 0x7f) as u32) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        bail!("the block data is damaged")
    }
    pub fn take_signed(from: &mut &[u8]) -> Result<i32> {
        let v = Self::take(from)?;
        Ok((v >> 1) as i32 ^ -((v & 1) as i32))
    }

    /// Alle Änderungen einer Welt
    pub fn pack(all: &Edits, stock: &Stock) -> Vec<u8> {
        let mut w = Self::default();
        // Nur die Arten, die vorkommen, jede mit ihrem Namen
        let mut names: BTreeMap<u16, u32> = BTreeMap::new();
        for c in all.values().flat_map(|m| m.values()) {
            names.entry(c.kind()).or_default();
        }
        w.put(names.len() as u32);
        for (n, (kind, nr)) in names.iter_mut().enumerate() {
            *nr = n as u32;
            let name = stock.name(Cell::new(*kind, 0)).as_bytes();
            w.put(name.len() as u32);
            w.0.extend_from_slice(name);
        }
        w.put(all.len() as u32);
        for (k, marks) in all.iter() {
            [k.x, k.y, k.z].into_iter().for_each(|v| w.put_signed(v));
            w.put(marks.len() as u32);
            // Abstand zur letzten Stelle: In einem Haus liegt eine neben der anderen
            let mut last = 0;
            for (i, c) in marks.iter() {
                w.put((*i - last) as u32);
                w.put(names[&c.kind()] << 6 | c.state() as u32);
                last = *i;
            }
        }
        let mut out = HEAD.to_vec();
        out.extend(zstd::bulk::compress(&w.0, 6).unwrap_or_default());
        out
    }
    /// Blöcke, die es nicht mehr gibt, fallen weg: Dort steht wieder, was die Welt selbst dorthin stellt
    pub fn unpack(data: &[u8], stock: &Stock) -> Result<Edits> {
        let packed = data.strip_prefix(&HEAD[..]).context("this is no block data, or from a newer version")?;
        let all = zstd::bulk::decompress(packed, room(packed)?).context("the block data is damaged")?;
        let mut d = &all[..];
        let mut kinds = vec![];
        for _ in 0..Self::take(&mut d)? {
            let n = Self::take(&mut d)? as usize;
            ensure!(n <= d.len(), "the block data ends too early");
            let (name, rest) = d.split_at(n);
            d = rest;
            kinds.push(std::str::from_utf8(name).ok().and_then(|n| stock.cell(n)));
        }
        let mut out: BTreeMap<Key, Arc<Marks>> = BTreeMap::new();
        for _ in 0..Self::take(&mut d)? {
            let [x, y, z] = [Self::take_signed(&mut d)?, Self::take_signed(&mut d)?, Self::take_signed(&mut d)?];
            let (mut marks, mut at) = (Marks::new(), 0usize);
            for _ in 0..Self::take(&mut d)? {
                at += Self::take(&mut d)? as usize;
                let c = Self::take(&mut d)?;
                ensure!(at < CELLS, "the block data is damaged");
                let kind = *kinds.get((c >> 6) as usize).context("the block data is damaged")?;
                if let Some(k) = kind {
                    marks.insert(at as u16, Cell::new(k.kind(), (c & 63) as u8));
                }
            }
            if !marks.is_empty() {
                out.insert(Key::new(0, IVec3::new(x, y, z)), Arc::new(marks));
            }
        }
        Ok(Arc::new(out))
    }
}
/// Ausgepackte Größe. Sie steht im Kopf jedes Pakets
fn room(packed: &[u8]) -> Result<usize> {
    let n = zstd::zstd_safe::get_frame_content_size(packed).ok().flatten().context("the block data is damaged")?;
    ensure!(n as usize <= MOST, "the block data is too large");
    Ok(n as usize)
}
