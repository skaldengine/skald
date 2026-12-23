//! Bilder für Lampen: Projektorbilder (PNG) und Lichtprofile echter Leuchten (IES, LM-63).
use super::{Format, Texture, cook_single, volume};
use anyhow::{Context, Result, bail, ensure};
use half::f16;
use std::path::Path;

pub const LAMP_VERSION: u32 = 1;
/// Winkel zur Achse (0 bis 180°) und darum herum (0 bis 360°)
const W: usize = 256;
const H: usize = 64;

/// Aus einer `.ies` wird ein Profil (Rgba16f), aus allem anderen ein Farbbild
pub fn cook_lamp(path: &Path) -> Result<Texture> {
    if path.extension().is_some_and(|x| x == "ies") {
        let text = String::from_utf8_lossy(&std::fs::read(path)?).into_owned();
        return Profile::parse(&text).map(|p| p.texture()).with_context(|| format!("{}", path.display()));
    }
    let t = cook_single(path, Format::Bc7Srgb)?;
    let [w, h, _] = t.size;
    ensure!(
        w.is_power_of_two() && h.is_power_of_two(),
        "{}: a light picture needs an edge of 256, 512, 1024 or 2048 pixels, it has {w}×{h}",
        path.display()
    );
    Ok(t)
}

/// Lichtstärke nach Richtung
struct Profile {
    down: Vec<f32>,
    around: Vec<f32>,
    /// Je Winkel um die Achse eine Reihe, das Größte ist 1
    cd: Vec<Vec<f32>>,
}
impl Profile {
    fn parse(text: &str) -> Result<Self> {
        let (_, body) = text.split_once("TILT=").context("this is no IES file: TILT= is missing")?;
        let (tilt, body) = body.split_once('\n').context("the file ends after TILT=")?;
        ensure!(tilt.trim() == "NONE", "only IES files with TILT=NONE can be read, this one has TILT={}", tilt.trim());
        let words = body.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty());
        let mut n = words.map(|w| w.parse::<f32>().with_context(|| format!("'{w}' is not a number")));
        let mut next = || n.next().context("the file ends too early")?;
        let head: Vec<f32> = (0..13).map(|_| next()).collect::<Result<_>>()?;
        let (down, around, kind) = (head[3] as usize, head[4] as usize, head[5] as u32);
        ensure!(kind == 1, "only photometric type C can be read, this file has type {kind}");
        ensure!((2..=2000).contains(&down) && (1..=2000).contains(&around), "the number of angles makes no sense");
        let mut row = |k: usize| (0..k).map(|_| next()).collect::<Result<Vec<f32>>>();
        let (down, around) = (row(down)?, row(around)?);
        let mut cd = around.iter().map(|_| row(down.len())).collect::<Result<Vec<_>>>()?;
        let top = cd.iter().flatten().fold(0.0f32, |a, b| a.max(*b));
        if top <= 0.0 {
            bail!("this lamp gives no light");
        }
        cd.iter_mut().flatten().for_each(|c| *c = (*c / top).max(0.0));
        Ok(Self { down, around, cd })
    }
    /// Stärke in Richtung `t` von der Achse weg, `a` um sie herum, in Grad. Fehlende Seiten sind Spiegelbilder
    fn at(&self, t: f32, a: f32) -> f32 {
        let last = *self.around.last().unwrap();
        let a = a.rem_euclid(360.0);
        let a = match last as u32 {
            0 => 0.0,
            90 => 90.0 - ((a % 180.0) - 90.0).abs(),
            180 => 180.0 - (a - 180.0).abs(),
            _ => a,
        };
        if t > *self.down.last().unwrap() + 0.01 || t < self.down[0] - 0.01 {
            return 0.0;
        }
        let ((i, u), (j, v)) = (find(&self.around, a), find(&self.down, t));
        let row = |r: &Vec<f32>| r[j] + (r[(j + 1).min(r.len() - 1)] - r[j]) * v;
        let (x, y) = (row(&self.cd[i]), row(&self.cd[(i + 1).min(self.cd.len() - 1)]));
        x + (y - x) * u
    }
    fn texture(&self) -> Texture {
        let one = f16::from_f32(1.0).to_le_bytes();
        let mut data = Vec::with_capacity(W * H * 8);
        for y in 0..H {
            for x in 0..W {
                let v = self.at((x as f32 + 0.5) / W as f32 * 180.0, (y as f32 + 0.5) / H as f32 * 360.0);
                (0..3).for_each(|_| data.extend(f16::from_f32(v).to_le_bytes()));
                data.extend(one);
            }
        }
        volume([W as u32, H as u32, 1], Format::Rgba16f, data)
    }
}
/// Platz in einer steigenden Liste und wie weit es zum nächsten ist
fn find(v: &[f32], x: f32) -> (usize, f32) {
    let i = v.partition_point(|a| *a <= x).clamp(1, v.len().max(2) - 1) - 1;
    let (a, b) = (v[i], v[(i + 1).min(v.len() - 1)]);
    (i, if b > a { ((x - a) / (b - a)).clamp(0.0, 1.0) } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    const DOWNLIGHT: &str = "IESNA:LM-63-2002\n[TEST] made up\nTILT=NONE\n1 1000 1 3 1 1 2 0.1 0.1 0\n1 1 50\n\
        0 45 90\n0\n500 250 0\n";
    #[test]
    fn reads_a_downlight() {
        let p = Profile::parse(DOWNLIGHT).unwrap();
        assert_eq!([p.at(0.0, 10.0), p.at(45.0, 200.0), p.at(90.0, 0.0), p.at(120.0, 0.0)], [1.0, 0.5, 0.0, 0.0]);
        assert!((p.at(22.5, 77.0) - 0.75).abs() < 1e-4);
        assert_eq!(p.texture().data.len(), W * H * 8);
    }
    #[test]
    fn quarter_profiles_are_mirrored() {
        let t = "TILT=NONE\n1 -1 1 2 2 1 2 0 0 0 1 1 9\n0 90\n0 90\n1 1\n3 3\n";
        let p = Profile::parse(t).unwrap();
        for (a, v) in [(0.0, 1.0), (90.0, 3.0), (180.0, 1.0), (270.0, 3.0), (45.0, 2.0), (225.0, 2.0)] {
            assert!((p.at(10.0, a) - v / 3.0).abs() < 1e-4, "{a}");
        }
        assert!(Profile::parse("hello").is_err());
    }
}
