//! Aus Ebenen werden Bilder. Ebenen und Gruppen mit dem Namen `normal` und `glow` ergeben eigene, auch wenn sie in
//! Aseprite gerade nicht zu sehen sind.
use super::{
    Ase, clips,
    file::{Art, Cel, File, Frame, is_own, read},
};
use crate::Paper;
use anyhow::{Context, Result, ensure};

pub struct Painted {
    /// Farbe, Normalen, Leuchten
    pub papers: [Option<Paper>; 3],
    pub ase: Ase,
    /// Ankerpunkt eines Slices, von oben links
    pub foot: Option<[f32; 2]>,
    /// Ränder eines Slices mit 9 Feldern: links, oben, rechts, unten
    pub nine: Option<[u32; 4]>,
}
/// Wohin eine Ebene malt, `None` = nirgends
pub(super) fn aims(f: &File) -> Vec<Option<usize>> {
    // Was über einer Ebene liegt: je Tiefe das Ziel und ob es zu sehen ist
    let mut above: Vec<(usize, bool)> = vec![];
    let one = |l: &super::file::Layer| {
        above.truncate(l.level as usize);
        let (aim, seen) = above.last().copied().unwrap_or((0, true));
        let own = match l.name.trim().to_lowercase().as_str() {
            "normal" | "normals" => Some(1),
            "glow" => Some(2),
            _ => None,
        };
        // Ein Name schlägt das Auge, alles darin richtet sich wieder nach seinem eigenen
        let now = own.map_or((aim, seen && l.visible), |a| (a, true));
        above.push(now);
        (now.1 && !l.group && !l.reference).then_some(now.0)
    };
    f.layers.iter().map(one).collect()
}
/// Das ganze Bild `nr`
pub(super) fn frame(
    f: &File,
    nr: usize,
    aims: &[Option<usize>],
    out: &mut [Option<Paper>; 3],
    to: [u32; 2],
) -> Result<()> {
    let mut all: Vec<&Cel> = f.frames[nr].cels.iter().collect();
    all.sort_by_key(|c| (c.layer as i32 + c.z, c.z));
    for c in all {
        let (Some(l), Some(aim)) = (f.layers.get(c.layer), aims.get(c.layer).copied().flatten()) else { continue };
        let (size, px, at) = source(f, c, nr).with_context(|| format!("layer '{}' frame {nr}", l.name))?;
        let paper = out[aim].as_mut().context("no picture for this layer")?;
        let fade = f32::from(l.opacity) / 255.0 * f32::from(c.opacity) / 255.0;
        for y in 0..size[1] {
            for x in 0..size[0] {
                let (tx, ty) = (at[0] + x as i32, at[1] + y as i32);
                if tx < 0 || ty < 0 || tx >= f.size[0] as i32 || ty >= f.size[1] as i32 {
                    continue;
                }
                let (tx, ty) = (to[0] + tx as u32, to[1] + ty as u32);
                let new = f.color(px, (y * size[0] + x) as usize, l.back);
                if new[3] > 0 {
                    paper.set(tx, ty, mix(paper.at(tx, ty), new, fade, l.blend));
                }
            }
        }
    }
    Ok(())
}
type Source<'a> = ([u32; 2], &'a [u8], [i32; 2]);
/// Punkte eines Stücks, auch wenn sie in einem früheren Bild stehen
fn source<'a>(f: &'a File, c: &'a Cel, nr: usize) -> Result<Source<'a>> {
    let (mut c, mut nr) = (c, nr);
    loop {
        match &c.art {
            Art::Points(size, px) => return Ok((*size, &px[..], c.at)),
            Art::Same(old) => {
                ensure!(*old < nr, "it is linked to a later frame");
                let from: &Frame = &f.frames[*old];
                c = from.cels.iter().find(|o| o.layer == c.layer).context("it is linked to an empty frame")?;
                nr = *old;
            }
        }
    }
}
/// Eine Farbe über eine andere legen, wie es die Ebene will. Was hier nicht steht, liegt einfach obenauf
fn mix(old: [u8; 4], new: [u8; 4], fade: f32, blend: u16) -> [u8; 4] {
    let (o, n) = (old.map(|v| f32::from(v) / 255.0), new.map(|v| f32::from(v) / 255.0));
    let (a, b) = (n[3] * fade, o[3]);
    let all = a + b * (1.0 - a);
    if all <= 0.0 {
        return [0; 4];
    }
    let mut out = [0, 0, 0, (all * 255.0).round() as u8];
    for i in 0..3 {
        let both = match blend {
            1 => o[i] * n[i],
            2 => o[i] + n[i] - o[i] * n[i],
            3 if o[i] < 0.5 => 2.0 * o[i] * n[i],
            3 => 1.0 - 2.0 * (1.0 - o[i]) * (1.0 - n[i]),
            4 => o[i].min(n[i]),
            5 => o[i].max(n[i]),
            10 => (o[i] - n[i]).abs(),
            16 => (o[i] + n[i]).min(1.0),
            17 => (o[i] - n[i]).max(0.0),
            _ => n[i],
        };
        // Wo nichts darunter liegt, gibt es nichts zu verrechnen
        let top = n[i] + (both - n[i]) * b;
        out[i] = ((top * a + o[i] * b * (1.0 - a)) / all * 255.0).round() as u8;
    }
    out
}
pub(super) fn blank(aims: &[Option<usize>], w: u32, h: u32) -> [Option<Paper>; 3] {
    // Ohne Normale schaut ein Punkt zum Betrachter
    let plain = [[0; 4], [128, 128, 255, 255], [0; 4]];
    [0, 1, 2].map(|i| (i == 0 || aims.contains(&Some(i))).then(|| Paper::filled(w, h, plain[i])))
}
/// Nur das erste Bild, für Kacheln
pub fn still(b: &[u8]) -> Option<Result<[Option<Paper>; 3]>> {
    is_own(b).then(|| {
        let f = read(b)?;
        let aims = aims(&f);
        let mut out = blank(&aims, f.size[0], f.size[1]);
        frame(&f, 0, &aims, &mut out, [0, 0])?;
        Ok(out)
    })
}
/// Ankerpunkt des ersten Slices, der einen hat
pub(super) fn pivot(f: &File) -> Option<[f32; 2]> {
    let (r, p) = f.slices.iter().find_map(|s| Some((s.rect, s.pivot?)))?;
    Some([(r[0] + p[0]) as f32, (r[1] + p[1]) as f32])
}
/// Alle Bilder in einem Bogen. `trim`: leere Ränder zählen nicht mit
pub fn open(b: &[u8], trim: bool) -> Result<Painted> {
    let f = read(b)?;
    let (n, [w, h], aims) = (f.frames.len() as u32, f.size, aims(&f));
    let columns = (n as f32).sqrt().ceil() as u32;
    let whole = [columns * w, n.div_ceil(columns) * h];
    ensure!(whole.iter().all(|s| *s <= 16384), "all frames together are larger than 16384 points");
    let mut papers = blank(&aims, whole[0], whole[1]);
    let at = |i: u32| [i % columns * w, i / columns * h];
    for i in 0..n {
        frame(&f, i as usize, &aims, &mut papers, at(i))?;
    }
    for t in &f.tags {
        ensure!(t.from <= t.to && t.to < n, "tag '{}' goes beyond the last frame", t.name);
    }
    let slice = f.slices.iter().find_map(|s| Some((s.rect, s.middle?)));
    let nine = slice.map(|(r, m)| {
        // Die Ränder zählen ab dem Rand des Bildes, auch wenn der Slice kleiner ist
        let (l, t) = (r[0] + m[0], r[1] + m[1]);
        [l, t, w as i32 - l - m[2], h as i32 - t - m[3]].map(|v| v.max(0) as u32)
    });
    let mut cells: Vec<[u32; 4]> = (0..n).map(at).map(|[x, y]| [x, y, w, h]).collect();
    let mut shift = vec![[0.0; 2]; cells.len()];
    if trim && nine.is_none() {
        for (c, s) in cells.iter_mut().zip(&mut shift) {
            let full = *c;
            *c = tight(&papers, full);
            *s = [(c[0] - full[0]) as f32, (c[1] - full[1]) as f32];
        }
    }
    let times: Vec<f32> = f.frames.iter().map(|f| f.time).collect();
    let ase = Ase { cells, shift, size: [w as f32, h as f32], clips: clips(&f.tags, &times), pieces: vec![] };
    Ok(Painted { papers, ase, foot: pivot(&f), nine })
}
/// Der Teil eines Ausschnitts, in dem etwas zu sehen ist oder leuchtet
pub(super) fn tight(p: &[Option<Paper>; 3], r: [u32; 4]) -> [u32; 4] {
    let some = |x: u32, y: u32| [&p[0], &p[2]].into_iter().flatten().any(|p| p.at(x, y)[3] > 0);
    let (mut a, mut b) = ([u32::MAX; 2], [0; 2]);
    for y in r[1]..r[1] + r[3] {
        for x in r[0]..r[0] + r[2] {
            if some(x, y) {
                (a, b) = ([a[0].min(x), a[1].min(y)], [b[0].max(x + 1), b[1].max(y + 1)]);
            }
        }
    }
    // Ein leeres Bild behält einen Punkt
    if a[0] == u32::MAX { [r[0], r[1], 1, 1] } else { [a[0], a[1], b[0] - a[0], b[1] - a[1]] }
}

#[cfg(test)]
mod tests;
