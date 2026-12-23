//! Für Figuren aus Teilen: jede oberste Ebene oder Gruppe des ersten Bildes als eigenes Stück.
use super::{
    Ase,
    file::read,
    paint::{Painted, aims, blank, frame, pivot, tight},
};
use crate::puppet::Piece;
use anyhow::{Result, ensure};
use std::ops::Range;

pub fn pieces(b: &[u8]) -> Result<Painted> {
    let mut f = read(b)?;
    // Seine Ebenen, sein Name, und ob es in Aseprite gerade nicht zu sehen ist
    let mut all: Vec<(Range<usize>, String, bool)> = vec![];
    for (i, l) in f.layers.iter_mut().enumerate() {
        if l.level > 0 {
            all.last_mut().into_iter().for_each(|p| p.0.end = i + 1);
            continue;
        }
        let name = l.name.trim().to_string();
        if l.reference {
            continue;
        }
        ensure!(!l.back, "the background covers everything, delete it or turn it into a layer in Aseprite");
        let light = ["normal", "normals", "glow"].contains(&name.to_lowercase().as_str());
        ensure!(!light, "layer '{name}' lies above all parts, put one into the group of each part");
        ensure!(all.iter().all(|p| p.1 != name), "two parts are called '{name}'");
        all.push((i..i + 1, name, !l.visible));
        l.visible = true;
    }
    ensure!(!all.is_empty(), "there are no layers in it");
    let ([w, h], n, aims) = (f.size, all.len() as u32, aims(&f));
    let columns = (n as f32).sqrt().ceil() as u32;
    let whole = [columns * w, n.div_ceil(columns) * h];
    ensure!(whole.iter().all(|s| *s <= 16384), "all parts together are larger than 16384 points");
    let mut papers = blank(&aims, whole[0], whole[1]);
    let mut pieces = vec![];
    for (k, (layers, name, hidden)) in all.into_iter().enumerate() {
        let k = k as u32;
        let (x, y) = (k % columns * w, k / columns * h);
        let own: Vec<Option<usize>> = aims.iter().enumerate().map(|(i, a)| a.filter(|_| layers.contains(&i))).collect();
        frame(&f, 0, &own, &mut papers, [x, y])?;
        let rect = tight(&papers, [x, y, w, h]);
        pieces.push(Piece { name, rect, at: [(rect[0] - x) as f32, (rect[1] - y) as f32], hidden });
    }
    let ase = Ase { cells: vec![], shift: vec![], size: [w as f32, h as f32], clips: vec![], pieces };
    Ok(Painted { papers, ase, foot: pivot(&f), nine: None })
}
