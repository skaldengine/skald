//! `sprites/<name>.toml`: ein Bogen mit Bildern, ihre Bewegungen, Normalen und Leuchtendes. Ohne diese Datei gilt das
//! Bild `sprites/<name>.png` als ein einziges, stehendes Bild.
use crate::{
    Atlas, Clip, ClipDesc, Paper, Relief, aseprite,
    puppet::{BoneDesc, MotionDesc, PartDesc, Puppet, ReachDesc, figure},
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SheetDesc {
    /// PNG neben dieser Datei, ohne Endung. Ohne Angabe heißt es wie sie
    pub image: String,
    pub normal: String,
    pub glow: String,
    /// Normalen aus dem Bild selbst rechnen, wenn es keine gemalten gibt
    pub relief: Option<Relief>,
    /// Glanz, 0 matt bis 1 wie poliert. Die Deckkraft des Normalenbilds sagt, wo es glänzt
    pub gloss: f32,
    /// Größe eines Bildes im Bogen in Punkten, ohne Angabe das ganze
    pub cell: Option<[u32; 2]>,
    /// Der Punkt im Bild, der am Ort des Dings steht, von oben links gezählt. Ohne Angabe unten in der Mitte
    pub foot: Option<[f32; 2]>,
    /// Punkte je Meter, wenn dieses Bild gröber oder feiner gemalt ist als die Szene
    pub texels: Option<f32>,
    /// Ränder, die beim Vergrößern bleiben, wie sie sind: links, oben, rechts, unten
    pub nine: Option<[u32; 4]>,
    /// Datei aus Aseprite oder das JSON, das es neben einen Bogen schreibt: Bilder und Bewegungen kommen von dort
    pub aseprite: String,
    /// Bewegung am Anfang. Ohne Angabe `idle`, sonst die erste
    pub start: String,
    pub clip: BTreeMap<String, ClipDesc>,
    /// Figur aus Teilen an Knochen, statt fertiger Bilder
    pub bone: BTreeMap<String, BoneDesc>,
    pub part: BTreeMap<String, PartDesc>,
    pub reach: BTreeMap<String, ReachDesc>,
    pub motion: BTreeMap<String, MotionDesc>,
}

/// Fertig zum Zeichnen
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub name: String,
    pub atlas: Atlas,
    /// Verschiebung je Zelle in Punkten: Aseprite schneidet leere Ränder ab
    pub shift: Vec<[f32; 2]>,
    /// Bilder in einer Zeile des Bogens, damit zählt `row` in `[clip.x]`
    pub columns: u32,
    pub clips: Vec<Clip>,
    pub start: usize,
    /// Größe eines ganzen Bildes und der Punkt, an dem es steht
    pub size: [f32; 2],
    pub foot: [f32; 2],
    pub texels: Option<f32>,
    pub gloss: f32,
    pub nine: Option<[u32; 4]>,
    pub puppet: Option<Puppet>,
    /// Alle gelesenen Dateien
    pub files: Vec<String>,
}
/// Rand um jedes Bild in Punkten. Er trägt Umrisse und die weichen Stufen beim Verkleinern
const PAD: u32 = 4;
/// Bilder, die ohne eine Datei mit Text gelten. Alle nach der ersten kommen aus Aseprite
pub const ENDINGS: &[&str] = &["png", "aseprite", "ase"];

impl Sheet {
    /// `read` liefert eine Datei aus dem Ordner des Spiels
    pub fn load(name: &str, has: impl Fn(&str) -> bool, read: impl Fn(&str) -> Result<Vec<u8>>) -> Result<Self> {
        let file = format!("sprites/{name}.toml");
        let dir = name.rsplit_once('/').map_or("sprites".to_string(), |(d, _)| format!("sprites/{d}"));
        let mut files = vec![];
        let d = if has(&file) {
            let t = String::from_utf8(read(&file)?).with_context(|| file.clone())?;
            files.push(file.clone());
            toml::from_str::<SheetDesc>(&t).with_context(|| format!("error in {file}"))?
        } else {
            SheetDesc::default()
        };
        let own = name.rsplit('/').next().unwrap_or(name).to_string();
        // Ohne eigenes Wort: das Bild mit demselben Namen, als PNG oder aus Aseprite
        let mut source = d.aseprite.clone();
        if source.is_empty() && d.image.is_empty() && !has(&format!("{dir}/{own}.png")) {
            let of = |end: &&&str| has(&format!("{dir}/{own}.{end}"));
            let end = ENDINGS[1..].iter().find(of);
            let end = end.with_context(|| format!("there is neither {file} nor {dir}/{own}.png nor .aseprite"))?;
            source = format!("{own}.{end}");
        }
        if ENDINGS[1..].iter().any(|e| source.ends_with(&format!(".{e}"))) {
            let f = format!("{dir}/{source}");
            let nothing = d.image.is_empty() && d.normal.is_empty() && d.glow.is_empty();
            ensure!(nothing, "{file}: {f} has the pictures, normal and glow are layers with these names in it");
            ensure!(d.cell.is_none(), "{file}: the size of a picture comes from {f}, leave out cell");
            let trim = d.nine.is_none();
            let open = |b: Vec<u8>| if d.bone.is_empty() { aseprite::open(&b, trim) } else { aseprite::pieces(&b) };
            let p = read(&f).and_then(open).with_context(|| f.clone())?;
            files.push(f);
            let d = SheetDesc { nine: d.nine.or(p.nine), foot: d.foot.or(p.foot), ..d };
            let mut s = Self::build(name, &d, p.papers, Some(p.ase)).with_context(|| file)?;
            s.files = files;
            return Ok(s);
        }
        let mut paper = |n: &str| -> Result<Option<Paper>> {
            if n.is_empty() {
                return Ok(None);
            }
            let f = format!("{dir}/{n}.png");
            let p = read(&f).and_then(|b| Paper::read(&b)).with_context(|| format!("{file}: {f}"))?;
            files.push(f);
            Ok(Some(p))
        };
        let color = paper(if d.image.is_empty() { &own } else { &d.image })?;
        let (normal, glow) = (paper(&d.normal)?, paper(&d.glow)?);
        let ase = if d.aseprite.is_empty() {
            None
        } else {
            let end = if d.aseprite.contains('.') { "" } else { ".json" };
            let f = format!("{dir}/{}{end}", d.aseprite);
            let a = read(&f).and_then(|b| aseprite::parse(&b)).with_context(|| format!("{file}: {f}"))?;
            files.push(f);
            Some(a)
        };
        let mut s = Self::build(name, &d, [color, normal, glow], ase).with_context(|| file)?;
        s.files = files;
        Ok(s)
    }
    /// Aus schon gelesenen Bildern: Farbe, Normalen, Leuchten
    pub fn build(name: &str, d: &SheetDesc, mut p: [Option<Paper>; 3], ase: Option<aseprite::Ase>) -> Result<Self> {
        let color = p[0].as_ref().context("the picture is missing")?;
        for (o, what) in p[1..].iter().zip(["normal", "glow"]) {
            if let Some(o) = o {
                ensure!(
                    (o.w, o.h) == (color.w, color.h),
                    "{what} is {} × {} points, the picture {} × {}. They have to be the same size",
                    o.w,
                    o.h,
                    color.w,
                    color.h
                );
            }
        }
        let plain = d.part.is_empty() && d.reach.is_empty() && d.motion.is_empty();
        ensure!(plain || !d.bone.is_empty(), "part, reach and motion need bones, [bone.name]");
        let (mut puppet, mut foot) = (None, d.foot);
        let (cells, shift, size, mut clips, columns) = match ase {
            a if !d.bone.is_empty() => {
                let f = figure(d, color, a)?;
                (puppet, foot) = (Some(f.puppet), Some(f.foot));
                let shift = vec![[0.0; 2]; f.cells.len()];
                (f.cells, shift, f.size, f.clips, 1)
            }
            Some(a) => {
                let fits = |c: &[u32; 4]| c[0] + c[2] <= color.w && c[1] + c[3] <= color.h;
                ensure!(a.cells.iter().all(fits), "the JSON of Aseprite belongs to a larger picture");
                (a.cells, a.shift, a.size, a.clips, 1)
            }
            None => {
                let [w, h] = d.cell.unwrap_or([color.w, color.h]);
                ensure!(w > 0 && h > 0 && w <= color.w && h <= color.h, "cell is larger than the picture");
                let (nx, ny) = (color.w / w, color.h / h);
                let cells = (0..nx * ny).map(|i| [i % nx * w, i / nx * h, w, h]).collect::<Vec<_>>();
                let n = cells.len();
                (cells, vec![[0.0; 2]; n], [w as f32, h as f32], vec![], nx)
            }
        };
        for (n, c) in &d.clip {
            if let (None, Some(o)) = (&c.frames, clips.iter_mut().find(|o| o.name == *n)) {
                // Ein Tag mit Zusätzen
                o.follow(c)?;
                continue;
            }
            clips.retain(|o: &Clip| o.name != *n);
            clips.push(Clip::new(n, c, columns, cells.len() as u32)?);
        }
        if clips.is_empty() {
            let one = ClipDesc::default();
            clips.push(Clip::new("still", &one, columns, cells.len() as u32)?);
        }
        for c in &clips {
            if let Some(n) = &c.next {
                ensure!(clips.iter().any(|o| o.name == *n), "[clip.{}] next: there is no clip '{n}'", c.name);
            }
        }
        let names = || clips.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
        let start = match d.start.as_str() {
            "" => clips.iter().position(|c| c.name == "idle").unwrap_or(0),
            n => {
                clips.iter().position(|c| c.name == n).with_context(|| format!("start: no clip '{n}': {}", names()))?
            }
        };
        let over = puppet.as_ref().is_some_and(|p| p.motions[start].over);
        ensure!(!over, "start: '{}' lies over another motion, it cannot be the first", d.start);
        if let Some(n) = d.nine {
            ensure!((n[0] + n[2]) as f32 <= size[0] && (n[1] + n[3]) as f32 <= size[1], "nine leaves no middle");
        }
        if p[1].is_none()
            && let Some(r) = &d.relief
        {
            p[1] = Some(r.normal(p[0].as_ref().unwrap(), &cells));
        }
        // Wiederholte Bilder und solche mit festen Rändern grenzen an sich selbst
        let atlas = Atlas::pack([&p[0], &p[1], &p[2]], &cells, PAD, d.nine.is_some());
        Ok(Self {
            name: name.into(),
            atlas,
            shift,
            columns,
            clips,
            start,
            size,
            foot: foot.unwrap_or([size[0] * 0.5, size[1]]),
            texels: d.texels,
            gloss: d.gloss,
            nine: d.nine,
            puppet,
            files: vec![],
        })
    }
    pub fn clip(&self, name: &str) -> Option<usize> {
        self.clips.iter().position(|c| c.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_sheet_with_clips() {
        let d: SheetDesc = toml::from_str("cell = [8, 8]\n[clip.run]\nframes = '0-1'\nrow = 1").unwrap();
        let s = Sheet::build("a", &d, [Some(Paper::new(16, 16)), None, None], None).unwrap();
        assert_eq!((s.atlas.cells.len(), s.clips[0].frames[0].0, s.foot), (4, 2, [4.0, 8.0]));
        assert_eq!(s.columns, 2);
        let bad = Sheet::build("a", &d, [Some(Paper::new(16, 16)), Some(Paper::new(8, 8)), None], None);
        assert!(format!("{:#}", bad.unwrap_err()).contains("same size"));
    }
    #[test]
    fn a_plain_picture_needs_no_text() {
        let s = Sheet::build("a", &Default::default(), [Some(Paper::new(5, 3)), None, None], None).unwrap();
        assert_eq!((s.clips[0].name.as_str(), s.size), ("still", [5.0, 3.0]));
    }
}
