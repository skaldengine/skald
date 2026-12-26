use anyhow::{Context, Result, ensure};
use bytemuck::{Pod, Zeroable};
use skald_render::{Art, Brush, Fit, FlatView, Levels, PoolView, Run, Sheet, SparkView, View};
use std::{ops::Range, sync::Arc};

pub const WORD: &[u8; 8] = b"skaldtp1";

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Head {
    time: f32,
    fade: f32,
    backdrop: f32,
    pixel: u32,
    texels: f32,
    scale: f32,
    size: [f32; 2],
    at: [f32; 2],
    rest: [f32; 2],
    back: [[f32; 3]; 4],
    ambient: [f32; 3],
    haze: [f32; 3],
    air: f32,
    lit: u32,
    light_steps: u32,
    soak: f32,
    bounce: f32,
    sparks: [u32; 2],
}

#[derive(Default)]
pub struct Pen(pub Vec<u8>);
impl Pen {
    fn number(&mut self, n: usize) {
        self.0.extend((n as u32).to_le_bytes());
    }
    fn bytes(&mut self, all: &[u8]) {
        self.number(all.len());
        self.0.extend(all);
    }
    fn rows<T: Pod>(&mut self, rows: &[T]) {
        self.number(rows.len());
        let (all, wide): (&[u8], _) = (bytemuck::cast_slice(rows), size_of::<T>());
        for word in (0..wide).step_by(4) {
            all.chunks_exact(wide).for_each(|row| self.0.extend(&row[word..word + 4]));
        }
    }
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (now, rest) = self.0.split_at_checked(n).context("the recording ends too early")?;
        self.0 = rest;
        Ok(now)
    }
    fn number(&mut self) -> Result<usize> {
        let n = self.take(4)?;
        Ok(u32::from_le_bytes([n[0], n[1], n[2], n[3]]) as usize)
    }
    fn bytes(&mut self) -> Result<&'a [u8]> {
        let n = self.number()?;
        self.take(n)
    }
    fn rows<T: Pod>(&mut self) -> Result<Vec<T>> {
        let (n, wide) = (self.number()?, size_of::<T>());
        let from = self.take(n.checked_mul(wide).context("the recording is broken")?)?;
        let mut rows = vec![T::zeroed(); n];
        let to: &mut [u8] = bytemuck::cast_slice_mut(&mut rows);
        for (k, word) in from.chunks_exact(4).enumerate() {
            let at = k % n * wide + k / n * 4;
            to[at..at + 4].copy_from_slice(word);
        }
        Ok(rows)
    }
    fn one<T: Pod>(&mut self) -> Result<T> {
        self.rows()?.pop().context("the recording lacks something")
    }
}

fn levels(p: &mut Pen, l: Option<&Levels>) {
    let (px, offsets) = l.map_or((&[][..], &[][..]), |l| (&l.px[..], &l.offsets[..]));
    p.bytes(px);
    p.rows(offsets);
}
fn read_levels(r: &mut Reader) -> Result<Option<Levels>> {
    let (px, offsets) = (r.bytes()?.to_vec(), r.rows()?);
    Ok((!px.is_empty()).then_some(Levels { px, offsets }))
}

fn brush(b: Brush) -> [u32; 2] {
    match b {
        Brush::Plain | Brush::Effect(_) => [0, 0],
        Brush::Multiply => [1, 0],
        Brush::Pool(i) => [2, i],
        Brush::Air(i) => [3, i],
        Brush::Sparks => [4, 0],
    }
}
fn read_brush([kind, i]: [u32; 2]) -> Brush {
    match kind {
        0 => Brush::Plain,
        1 => Brush::Multiply,
        2 => Brush::Pool(i),
        3 => Brush::Air(i),
        _ => Brush::Sparks,
    }
}

#[derive(Default)]
pub struct Recorder {
    art: Vec<Arc<Art>>,
    sheets: Vec<Arc<Sheet>>,
    frames: Pen,
    count: usize,
}
impl Recorder {
    pub fn add(&mut self, v: &View) -> Result<()> {
        let w = v.flat.as_ref().context("this is not a 2D scene")?;
        let mut p = Pen::default();
        p.rows(&[Head {
            time: v.time,
            fade: v.fade,
            backdrop: v.backdrop,
            pixel: w.fit.pixel as u32,
            texels: w.fit.texels,
            scale: w.fit.scale,
            size: w.fit.size,
            at: w.at,
            rest: w.rest,
            back: w.back,
            ambient: w.ambient,
            haze: w.haze,
            air: w.air,
            lit: w.lit as u32,
            light_steps: w.light_steps,
            soak: w.soak,
            bounce: w.bounce,
            sparks: [w.sparks.count, w.sparks.layer],
        }]);
        p.rows(&w.art.iter().map(|a| place(&mut self.art, a, |a| a.id)).collect::<Vec<_>>());
        p.rows(&v.sheets.iter().map(|s| place(&mut self.sheets, s, |s| s.id)).collect::<Vec<_>>());
        p.rows(&w.sprites);
        p.rows(&w.runs.iter().map(|r| [[r.first, r.count], brush(r.brush)]).collect::<Vec<_>>());
        p.number(w.pools.len());
        for pool in &w.pools {
            p.rows(&[pool.gpu]);
            p.rows(&pool.heights);
        }
        p.rows(&w.values);
        p.rows(&w.airs);
        p.rows(&w.sparks.kinds);
        p.rows(&w.sparks.bursts);
        p.rows(&w.layers);
        p.rows(&w.glims);
        p.rows(&w.walls);
        p.rows(&w.solid);
        p.rows(&[w.look]);
        p.rows(&v.ui);
        p.rows(&v.frames);
        self.frames.bytes(&p.0);
        self.count += 1;
        Ok(())
    }
    pub fn done(self, out: [u32; 2], font: ([u32; 2], &[u8])) -> Vec<u8> {
        let mut p = Pen(WORD.to_vec());
        p.rows(&[[out, font.0]]);
        p.bytes(font.1);
        p.number(self.sheets.len());
        for s in &self.sheets {
            p.rows(&[[s.size[0], s.size[1], s.bytes]]);
            let all = s.size[0] * s.size[1] * s.bytes;
            p.bytes(&s.lock().px[..all as usize]);
        }
        p.number(self.art.len());
        for a in &self.art {
            p.bytes(a.name.as_bytes());
            p.rows(&[a.size]);
            levels(&mut p, Some(&a.color));
            levels(&mut p, a.normal.as_ref());
            levels(&mut p, a.glow.as_ref());
        }
        p.number(self.count);
        p.0.extend(self.frames.0);
        p.0
    }
}
fn place<T>(all: &mut Vec<Arc<T>>, one: &Arc<T>, id: impl Fn(&T) -> u64) -> u32 {
    let at = all.iter().position(|a| id(a) == id(one)).unwrap_or_else(|| {
        all.push(one.clone());
        all.len() - 1
    });
    at as u32
}

pub struct Tape {
    pub out: [u32; 2],
    pub font: ([u32; 2], Vec<u8>),
    art: Vec<Arc<Art>>,
    sheets: Vec<Arc<Sheet>>,
    all: Vec<u8>,
    pub frames: Vec<Range<usize>>,
}
impl Tape {
    pub fn read(all: Vec<u8>) -> Result<Self> {
        let mut r = Reader(&all);
        ensure!(r.take(8)? == WORD, "this is not a recording");
        let [out, size] = r.one::<[[u32; 2]; 2]>()?;
        let font = (size, r.bytes()?.to_vec());
        let (mut sheets, mut art, mut frames) = (vec![], vec![], vec![]);
        for _ in 0..r.number()? {
            let [w, h, bytes] = r.one::<[u32; 3]>()?;
            let px = r.bytes()?;
            sheets.push(Arc::new(if bytes == 1 {
                let s = Sheet::empty([w, h], bytes);
                s.put([0, 0, w, h], px);
                s
            } else {
                Sheet::picture([w, h], px.to_vec())
            }));
        }
        for id in 0..r.number()? as u64 {
            let name = String::from_utf8_lossy(r.bytes()?).into_owned();
            let (size, color) = (r.one()?, read_levels(&mut r)?.context("a picture without colours")?);
            let (normal, glow) = (read_levels(&mut r)?, read_levels(&mut r)?);
            art.push(Arc::new(Art { id, name, size, color, normal, glow }));
        }
        for _ in 0..r.number()? {
            let n = r.number()?;
            let from = all.len() - r.0.len();
            r.take(n)?;
            frames.push(from..from + n);
        }
        Ok(Self { out, font, art, sheets, frames, all })
    }
    pub fn view(&self, n: usize) -> Result<View> {
        let mut r = Reader(&self.all[self.frames.get(n).context("the recording has no such picture")?.clone()]);
        let h: Head = r.one()?;
        let pick = |n: u32| self.art.get(n as usize).cloned().context("a sprite without a picture");
        let art = r.rows()?.into_iter().map(pick).collect::<Result<_>>()?;
        let pick = |n: u32| self.sheets.get(n as usize).cloned().context("a sign without a sheet");
        let sheets = r.rows()?.into_iter().map(pick).collect::<Result<_>>()?;
        let sprites = r.rows()?;
        let run = |[[first, count], b]: [[u32; 2]; 2]| Run { first, count, brush: read_brush(b) };
        let runs = r.rows()?.into_iter().map(run).collect();
        let mut pools = vec![];
        for _ in 0..r.number()? {
            pools.push(PoolView { gpu: r.one()?, heights: r.rows()? });
        }
        let values = r.rows()?;
        let airs = r.rows()?;
        let [count, layer] = h.sparks;
        let sparks = SparkView { kinds: r.rows()?, bursts: r.rows()?, count, layer };
        let flat = FlatView {
            art,
            sprites,
            runs,
            owner: vec![],
            effects: vec![],
            values,
            pools,
            airs,
            sparks,
            layers: r.rows()?,
            glims: r.rows()?,
            walls: r.rows()?,
            solid: r.rows()?,
            fit: Fit { pixel: h.pixel != 0, texels: h.texels, scale: h.scale, size: h.size },
            at: h.at,
            rest: h.rest,
            back: h.back,
            ambient: h.ambient,
            haze: h.haze,
            air: h.air,
            lit: h.lit != 0,
            light_steps: h.light_steps,
            soak: h.soak,
            bounce: h.bounce,
            look: r.one()?,
        };
        let (ui, frames) = (r.rows()?, r.rows()?);
        let (time, fade, backdrop) = (h.time, h.fade, h.backdrop);
        Ok(View { flat: Some(Box::new(flat)), ui, frames, sheets, time, fade, backdrop, ..Default::default() })
    }
}
