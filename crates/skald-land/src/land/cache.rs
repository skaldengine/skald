//! Fertig gerechnete Raster aufheben. Der Name ist die Prüfsumme all dessen, wovon sie abhängen.
use super::{Keep, Sources, grid::Whole};
use crate::{
    desc::{LandDesc, LayerDesc, LayerKind},
    field::Field,
    line::{Line, River},
    shape::Lake,
    way::Way,
};
use anyhow::{Context, Result};
use glam::Vec2;
use twox_hash::XxHash3_64;

/// Ändert sich, wenn sich die Rechnung ändert
const VERSION: u32 = 7;

/// `early` Ebenen fragen das Raster oder rechnen darauf. `ahead`: Datei der Straßen, deren Weg schon feststand
pub(super) fn hash(d: &LandDesc, early: usize, from: &Sources, ahead: &str) -> Result<u64> {
    let mut layer = d.layer[..early].to_vec();
    layer.iter_mut().for_each(|l| l.water = None);
    // Linien zählen nur, wenn eine Ebene nach ihnen fragt. Boden, Pflanzen und Gegenden ändern die Form nie
    let asks = layer.iter().filter(|l| !l.off).any(|l| {
        let w = &l.place;
        !w.near.is_empty() || !w.away.is_empty() || w.moist.is_some() || w.light.is_some() || w.curve.is_some()
    });
    let shape = LandDesc {
        size: d.size,
        seed: d.seed,
        base: d.base,
        grid: d.grid,
        horizon: d.horizon,
        sea: d.sea,
        spline: if asks { d.spline.clone() } else { vec![] },
        layer,
        ..LandDesc::default()
    };
    let mut text = toml::to_string(&shape).context("the land cannot be written down")?;
    text.push_str(&format!("#{VERSION}"));
    text.push_str(&images(&shape.layer, from)?);
    if asks {
        text.push_str(ahead);
    }
    Ok(XxHash3_64::oneshot(text.as_bytes()))
}
/// Von einem Bild steht in der Beschreibung nur der Name. Was darin ist, zählt auch
pub(super) fn images(layer: &[LayerDesc], from: &Sources) -> Result<String> {
    let mut text = String::new();
    for l in layer.iter().filter(|l| l.kind == LayerKind::Image && !l.off) {
        let b = (from.read)(&l.file).with_context(|| format!("[[layer]] '{}'", l.name))?;
        text.push_str(&format!("#{:x}", XxHash3_64::oneshot(&b)));
    }
    Ok(text)
}
pub fn file(hash: u64) -> String {
    format!("{hash:016x}.land")
}
struct Out(Vec<u8>);
impl Out {
    fn num(&mut self, v: usize) {
        self.0.extend((v as u32).to_le_bytes());
    }
    fn floats(&mut self, v: &[f32]) {
        self.num(v.len());
        // Nach Bytes sortiert packt es sich viel besser
        for k in 0..4 {
            self.0.extend(v.iter().map(|v| v.to_le_bytes()[k]));
        }
    }
    fn text(&mut self, s: &str) {
        self.num(s.len());
        self.0.extend(s.as_bytes());
    }
    fn field(&mut self, f: Option<&Field>) {
        let Some(f) = f else { return self.num(0) };
        self.num(f.n);
        self.floats(&[f.lo, f.step]);
        self.floats(&f.v);
    }
}
struct In<'a>(&'a [u8]);
impl In<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn num(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize)
    }
    fn floats(&mut self) -> Option<Vec<f32>> {
        let n = self.num()?;
        let b = self.take(n.checked_mul(4)?)?;
        Some((0..n).map(|i| f32::from_le_bytes([b[i], b[n + i], b[2 * n + i], b[3 * n + i]])).collect())
    }
    fn text(&mut self) -> Option<String> {
        let n = self.num()?;
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }
    fn field(&mut self) -> Option<Option<Field>> {
        let n = self.num()?;
        if n == 0 {
            return Some(None);
        }
        let head = self.floats()?;
        let v = self.floats()?;
        (head.len() == 2 && v.len() == n * n).then(|| Some(Field { n, lo: head[0], step: head[1], v }))
    }
}
pub(super) fn save(to: &dyn Keep, hash: u64, w: &Whole) {
    let mut o = Out(vec![]);
    o.field(Some(&w.field));
    o.field(w.shore.as_ref());
    o.field(w.far.as_ref());
    o.num(w.lakes.len());
    for l in &w.lakes {
        o.text(&l.name);
        o.floats(&[l.level, l.deepest, l.area, l.lo.x, l.lo.y, l.hi.x, l.hi.y]);
        o.num(l.layer);
    }
    o.num(w.rivers.len());
    for l in &w.rivers {
        o.text(&l.name);
        let r = l.river.unwrap_or(River { depth: 1.0, valley: 0.0, layer: 0 });
        o.floats(&[r.depth, r.valley]);
        o.num(r.layer);
        let run: Vec<f32> = l.way.points().flat_map(|s| [s.pos.x, s.pos.y, s.pos.z, s.width]).collect();
        o.floats(&run);
    }
    o.floats(&w.levels);
    o.num(w.notes.len());
    w.notes.iter().for_each(|n| o.text(n));
    o.num(w.took.len());
    for (name, t) in &w.took {
        o.text(name);
        o.floats(&[*t]);
    }
    if let Ok(b) = zstd::bulk::compress(&o.0, 1) {
        to.put(&file(hash), &b);
    }
}
/// Die Punkte einer Straße, die sich ihren Weg gesucht hat, siehe `trail.rs`
pub(super) fn pack_points(runs: &[Vec<Vec2>]) -> Vec<u8> {
    let mut o = Out(vec![]);
    o.num(runs.len());
    for r in runs {
        let flat: Vec<f32> = r.iter().flat_map(|p| p.to_array()).collect();
        o.floats(&flat);
    }
    o.0
}
pub(super) fn points(b: &[u8]) -> Option<Vec<Vec<Vec2>>> {
    let mut i = In(b);
    let n = i.num()?;
    (0..n).map(|_| Some(i.floats()?.chunks_exact(2).map(Vec2::from_slice).collect())).collect()
}
pub(super) fn load(from: &dyn Keep, hash: u64) -> Option<Whole> {
    let raw = zstd::stream::decode_all(&from.get(&file(hash))?[..]).ok()?;
    let mut i = In(&raw);
    let (field, shore, far) = (i.field()??, i.field()?, i.field()?);
    let mut lakes = vec![];
    for _ in 0..i.num()? {
        let name = i.text()?;
        let v = i.floats()?;
        let layer = i.num()?;
        let [level, deepest, area, a, b, c, d] = v[..].try_into().ok()?;
        lakes.push(Lake { name, level, deepest, area, lo: Vec2::new(a, b), hi: Vec2::new(c, d), layer });
    }
    let mut rivers = vec![];
    for _ in 0..i.num()? {
        let name = i.text()?;
        let [depth, valley] = i.floats()?[..].try_into().ok()?;
        let layer = i.num()?;
        let run: Vec<[f32; 4]> = i.floats()?.as_chunks().0.to_vec();
        rivers.push(Line::river(&name, Way::from_line(&run), River { depth, valley, layer }));
    }
    let levels = i.floats()?;
    let notes = (0..i.num()?).map(|_| i.text()).collect::<Option<Vec<_>>>()?;
    let took = (0..i.num()?).map(|_| Some((i.text()?, *i.floats()?.first()?))).collect::<Option<_>>()?;
    Some(Whole { field, shore, far, lakes, rivers, levels, notes, took })
}
