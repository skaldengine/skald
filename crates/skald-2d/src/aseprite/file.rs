//! Liest `.aseprite` und `.ase`: Ebenen, Bilder, Farben, Tags und Slices, wie sie in der Datei stehen. Der Aufbau ist
//! im Quelltext von Aseprite beschrieben, `docs/ase-file-specs.md`.
use super::Tag;
use anyhow::{Context, Result, bail, ensure};
use std::io::Read;

#[derive(Default)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub group: bool,
    /// Tiefe in Gruppen
    pub level: u16,
    pub blend: u16,
    /// 0 bis 255
    pub opacity: u8,
    /// Nur zum Abzeichnen
    pub reference: bool,
    /// Hintergrund: überall gedeckt
    pub back: bool,
}
/// Ein Stück gemaltes Bild auf einer Ebene
pub struct Cel {
    pub layer: usize,
    pub at: [i32; 2],
    pub opacity: u8,
    /// Verschiebt es in diesem einen Bild vor oder hinter andere Ebenen
    pub z: i32,
    pub art: Art,
}
pub enum Art {
    /// Breite, Höhe, Punkte in der Farbtiefe der Datei
    Points([u32; 2], Vec<u8>),
    /// Dasselbe wie auf dieser Ebene in einem früheren Bild
    Same(usize),
}
#[derive(Default)]
pub struct Frame {
    /// Sekunden
    pub time: f32,
    pub cels: Vec<Cel>,
}
/// Ein benannter Bereich: Ort im Bild, Mitte zum Strecken, Ankerpunkt
#[derive(Clone)]
pub struct Slice {
    pub name: String,
    pub rect: [i32; 4],
    pub middle: Option<[i32; 4]>,
    pub pivot: Option<[i32; 2]>,
}
#[derive(Default)]
pub struct File {
    pub size: [u32; 2],
    /// Bytes je Punkt: 4 Farbe, 2 Grau, 1 Nummer in der Palette
    pub depth: usize,
    /// Diese Nummer ist durchsichtig, außer auf dem Hintergrund
    pub clear: u8,
    pub palette: Vec<[u8; 4]>,
    pub layers: Vec<Layer>,
    pub frames: Vec<Frame>,
    pub(super) tags: Vec<Tag>,
    pub slices: Vec<Slice>,
}
struct Bytes<'a> {
    b: &'a [u8],
    at: usize,
}
impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let v = self.at.checked_add(n).and_then(|end| self.b.get(self.at..end)).context("the file ends too early")?;
        self.at += n;
        Ok(v)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        let v = self.take(2)?;
        Ok(u16::from_le_bytes([v[0], v[1]]))
    }
    fn u32(&mut self) -> Result<u32> {
        let v = self.take(4)?;
        Ok(u32::from_le_bytes([v[0], v[1], v[2], v[3]]))
    }
    fn i16(&mut self) -> Result<i32> {
        Ok(i32::from(self.u16()? as i16))
    }
    fn i32(&mut self) -> Result<i32> {
        Ok(self.u32()? as i32)
    }
    fn text(&mut self) -> Result<String> {
        let n = self.u16()? as usize;
        Ok(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
    fn rest(&mut self) -> &'a [u8] {
        let v = self.b.get(self.at..).unwrap_or_default();
        self.at = self.b.len();
        v
    }
}
/// Ist das eine Datei aus Aseprite?
pub fn is_own(b: &[u8]) -> bool {
    b.get(4..6) == Some(&[0xE0, 0xA5][..])
}
pub fn read(b: &[u8]) -> Result<File> {
    ensure!(is_own(b), "this is not a file from Aseprite");
    let mut r = Bytes { b, at: 6 };
    let count = r.u16()?;
    let size = [u32::from(r.u16()?), u32::from(r.u16()?)];
    let bits = r.u16()?;
    ensure!(matches!(bits, 8 | 16 | 32), "a colour depth of {bits} bits is unknown");
    ensure!(size[0] > 0 && size[1] > 0 && size[0].max(size[1]) <= 16384, "the picture has an unusable size");
    // Alte Dateien schreiben eine Deckkraft, die nichts bedeutet
    let fades = r.u32()? & 1 != 0;
    r.at = 28;
    let mut f = File { size, depth: bits as usize / 8, clear: r.u8()?, ..Default::default() };
    r.at = 128;
    for _ in 0..count {
        let from = r.at;
        let long = r.u32()? as usize;
        ensure!(r.u16()? == 0xF1FA && long >= 16, "the file is damaged");
        let old = r.u16()?;
        let mut frame = Frame { time: f32::from(r.u16()?) / 1000.0, ..Default::default() };
        r.take(2)?;
        let new = r.u32()?;
        let chunks = if new == 0 { u32::from(old) } else { new };
        for _ in 0..chunks {
            let long = r.u32()? as usize;
            let kind = r.u16()?;
            let own = r.take(long.checked_sub(6).context("the file is damaged")?)?;
            f.chunk(kind, &mut Bytes { b: own, at: 0 }, &mut frame, fades)?;
        }
        f.frames.push(frame);
        r.at = from + long;
    }
    ensure!(!f.frames.is_empty(), "there are no frames in it");
    Ok(f)
}
impl File {
    fn chunk(&mut self, kind: u16, r: &mut Bytes, frame: &mut Frame, fades: bool) -> Result<()> {
        match kind {
            0x2004 => {
                let (flags, kind, level) = (r.u16()?, r.u16()?, r.u16()?);
                r.take(4)?;
                let (blend, opacity) = (r.u16()?, r.u8()?);
                r.take(3)?;
                self.layers.push(Layer {
                    name: r.text()?,
                    visible: flags & 1 != 0,
                    group: kind == 1,
                    level,
                    blend,
                    // Gruppen haben eine Deckkraft erst in neuen Dateien, und selten eine andere als die volle
                    opacity: if fades && kind != 1 { opacity } else { 255 },
                    reference: flags & 64 != 0,
                    back: flags & 8 != 0,
                });
            }
            0x2005 => {
                let (layer, at, opacity) = (r.u16()? as usize, [r.i16()?, r.i16()?], r.u8()?);
                let (kind, z) = (r.u16()?, r.i16()?);
                r.take(5)?;
                let art = match kind {
                    1 => Art::Same(r.u16()? as usize),
                    0 | 2 => {
                        let size = [u32::from(r.u16()?), u32::from(r.u16()?)];
                        let want = size[0] as usize * size[1] as usize * self.depth;
                        let mut px = vec![];
                        if kind == 0 {
                            px.extend_from_slice(r.rest());
                        } else {
                            let from = flate2::read::ZlibDecoder::new(r.rest());
                            from.take(want as u64).read_to_end(&mut px).context("a picture in it is damaged")?;
                        }
                        ensure!(px.len() >= want, "a picture in it is damaged");
                        Art::Points(size, px)
                    }
                    _ => {
                        let name = self.layers.get(layer).map_or("?", |l| l.name.as_str());
                        bail!("layer '{name}' is a tilemap, convert it to a normal layer in Aseprite")
                    }
                };
                frame.cels.push(Cel { layer, at, opacity, z, art });
            }
            0x2019 => {
                let (count, first, last) = (r.u32()? as usize, r.u32()? as usize, r.u32()? as usize);
                ensure!(count <= 1 << 16 && last < 1 << 16, "the palette is damaged");
                r.take(8)?;
                self.palette.resize(count.max(last + 1), [0, 0, 0, 255]);
                for i in first..=last {
                    let named = r.u16()? & 1 != 0;
                    self.palette[i] = [r.u8()?, r.u8()?, r.u8()?, r.u8()?];
                    if named {
                        r.text()?;
                    }
                }
            }
            // Die alte Palette steht aus Rücksicht auf alte Programme noch daneben
            0x0004 | 0x0011 if self.palette.is_empty() => {
                let mut i = 0;
                for _ in 0..r.u16()? {
                    i += r.u8()? as usize;
                    let n = r.u8()? as usize;
                    let n = if n == 0 { 256 } else { n };
                    for _ in 0..n {
                        let c = [r.u8()?, r.u8()?, r.u8()?];
                        let c = if kind == 0x0011 { c.map(|v| (u32::from(v) * 255 / 63).min(255) as u8) } else { c };
                        self.palette.resize(self.palette.len().max(i + 1), [0, 0, 0, 255]);
                        self.palette[i] = [c[0], c[1], c[2], 255];
                        i += 1;
                    }
                }
            }
            0x2018 => {
                let n = r.u16()?;
                r.take(8)?;
                for _ in 0..n {
                    let (from, to, way, repeat) = (u32::from(r.u16()?), u32::from(r.u16()?), r.u8()?, r.u16()?);
                    r.take(10)?;
                    self.tags.push(Tag { name: r.text()?, from, to, way, once: repeat == 1 });
                }
            }
            0x2022 => {
                let (n, flags) = (r.u32()?, r.u32()?);
                r.take(4)?;
                let name = r.text()?;
                // Slices dürfen wandern, hier zählt ihr erster Ort
                if n > 0 {
                    r.take(4)?;
                    let rect = [r.i32()?, r.i32()?, r.i32()?, r.i32()?];
                    let middle = if flags & 1 != 0 { Some([r.i32()?, r.i32()?, r.i32()?, r.i32()?]) } else { None };
                    let pivot = if flags & 2 != 0 { Some([r.i32()?, r.i32()?]) } else { None };
                    self.slices.push(Slice { name, rect, middle, pivot });
                }
            }
            _ => {}
        }
        Ok(())
    }
    /// Farbe eines Punktes. `solid`: Auf dem Hintergrund ist keine Nummer durchsichtig
    pub fn color(&self, px: &[u8], i: usize, solid: bool) -> [u8; 4] {
        match self.depth {
            4 => [px[i * 4], px[i * 4 + 1], px[i * 4 + 2], px[i * 4 + 3]],
            2 => [px[i * 2], px[i * 2], px[i * 2], px[i * 2 + 1]],
            _ if px[i] == self.clear && !solid => [0; 4],
            _ => self.palette.get(px[i] as usize).copied().unwrap_or([0, 0, 0, 255]),
        }
    }
}
