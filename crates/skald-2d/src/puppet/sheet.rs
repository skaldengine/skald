//! Eine Figur aus dem, was in `sprites/<name>.toml` steht, für [`Sheet`](crate::Sheet).
use super::{Puppet, Texts};
use crate::{Clip, Paper, SheetDesc, aseprite::Ase};
use anyhow::{Result, ensure};

pub(crate) struct Figure {
    pub puppet: Puppet,
    pub cells: Vec<[u32; 4]>,
    pub clips: Vec<Clip>,
    /// Maß der stehenden Figur in Punkten und ihr Fußpunkt darin, von oben links
    pub size: [f32; 2],
    pub foot: [f32; 2],
}
pub(crate) fn figure(d: &SheetDesc, color: &Paper, ase: Option<Ase>) -> Result<Figure> {
    let own = d.cell.is_none() && d.clip.is_empty() && d.nine.is_none();
    ensure!(own, "a figure with bones has [part.name] and [motion.name] instead of cell, nine and [clip.name]");
    ensure!(ase.as_ref().is_none_or(|a| a.cells.is_empty()), "bones need the file of Aseprite itself, not its JSON");
    ensure!(ase.is_some() || d.foot.is_none(), "leave out foot, all bones already count from it");
    let (pieces, [w, h]) = ase.map_or((vec![], [0.0; 2]), |a| (a.pieces, a.size));
    let t = Texts { bones: &d.bone, parts: &d.part, reaches: &d.reach, motions: &d.motion };
    let (puppet, cells, clips) = Puppet::build(t, &pieces, d.foot.unwrap_or([w * 0.5, h]))?;
    for (c, p) in cells.iter().zip(&puppet.parts) {
        let fits = c[0].saturating_add(c[2]) <= color.w && c[1].saturating_add(c[3]) <= color.h;
        ensure!(fits, "[part.{}] rect goes beyond the picture, {} × {} points", p.name, color.w, color.h);
    }
    let [l, b, r, t] = puppet.bounds();
    Ok(Figure { puppet, cells, clips, size: [r - l, t - b], foot: [-l, t] })
}
