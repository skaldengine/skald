//! Kleine Bilder der Szene nebenbei: für die Startseite und für jeden Schritt im Verlauf. Niemand wartet darauf, die
//! Karte verkleinert, und abgeholt wird, wenn sie fertig ist.
use anyhow::Result;
use skald_editor::{Editor, egui::ColorImage};
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, gpu_location_readback};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

const WIDTH: u32 = 384;
/// So oft wird das Bild auf der Startseite höchstens erneuert
const AGAIN: Duration = Duration::from_secs(25);

struct Parts {
    /// Halbe Verkleinerung, damit nichts flimmert, dann ganz
    mid: Image,
    small: Image,
    buf: Buffer,
}
#[derive(Clone, PartialEq)]
struct Goal {
    step: u64,
    scene: Option<PathBuf>,
}
pub struct Snap {
    gpu: Arc<Gpu>,
    parts: Option<Parts>,
    /// Bild unterwegs: bis zu welchem Auftrag, wofür
    run: Option<(u64, Goal)>,
    last: Option<(Instant, PathBuf)>,
    /// Skripte und Tests ändern die Bilder der Startseite nicht
    keeps: bool,
}
impl Snap {
    pub fn new(gpu: &Arc<Gpu>, keeps: bool) -> Self {
        Self { gpu: gpu.clone(), parts: None, run: None, last: None, keeps }
    }
    pub fn waits(&self) -> bool {
        self.run.is_some()
    }
    /// Einmal je Bild, wenn die Szene ruhig dasteht
    pub fn step(&mut self, ed: &mut Editor, picture: Option<&Image>, calm: bool) -> Result<()> {
        if let Some((n, _)) = &self.run {
            if self.gpu.is_done(*n) {
                self.fetch(ed);
            }
            return Ok(());
        }
        let (Some(p), true) = (picture, calm) else { return Ok(()) };
        let step = ed.docs.p.step_id();
        let to = ed.dir().join("scenes").join(format!("{}.png", ed.docs.scene));
        let due = self.last.as_ref().is_none_or(|(t, f)| *f != to || t.elapsed() > AGAIN);
        // Eine Ansicht von oben ohne Himmel taugt nicht als Bild der Szene
        let due = self.keeps && due && ed.look.side.is_none() && ed.look.debug == 0;
        if !due && !ed.album.wants(step) {
            return Ok(());
        }
        self.take(p)?;
        if due {
            self.last = Some((Instant::now(), to.clone()));
        }
        self.run = Some((self.gpu.newest(), Goal { step, scene: due.then_some(to) }));
        Ok(())
    }
    fn take(&mut self, p: &Image) -> Result<()> {
        let h = (WIDTH * p.h() / p.w().max(1)).clamp(32, 1024);
        if self.parts.as_ref().is_none_or(|x| x.small.h() != h) {
            self.drop_parts();
            let make =
                |k: u32| self.gpu.image(&ImageDesc::d2("snap", skald_editor::paint::FORMAT, WIDTH * k, h * k).color());
            let size = WIDTH as u64 * h as u64 * 4;
            let buf = self.gpu.buffer("snap", size, gpu_location_readback())?;
            self.parts = Some(Parts { mid: make(2)?, small: make(1)?, buf });
        }
        let x = self.parts.as_ref().unwrap();
        let cmd = self.gpu.begin()?;
        cmd.blit(p, &x.mid);
        cmd.blit(&x.mid, &x.small);
        cmd.copy_to_buffer(&x.small, &x.buf);
        self.gpu.submit(cmd, None)?;
        Ok(())
    }
    fn fetch(&mut self, ed: &mut Editor) {
        let (Some((_, goal)), Some(x)) = (self.run.take(), &self.parts) else { return };
        let (w, h) = (WIDTH as usize, x.small.h() as usize);
        let px = &x.buf.read()[..w * h * 4];
        ed.album.put(goal.step, half(px, w, h));
        if let Some(to) = goal.scene {
            let rgb: Vec<u8> = px.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2]]).collect();
            ed.pictures.forget(&to);
            // Auf der Platte ist es gleich, bis dahin zeigt die Startseite das alte
            std::thread::spawn(move || {
                let save = || -> Result<()> {
                    std::fs::create_dir_all(to.parent().unwrap())?;
                    let side = to.with_extension("tmp.png");
                    image::save_buffer(&side, &rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8)?;
                    Ok(std::fs::rename(&side, &to)?)
                };
                if let Err(e) = save() {
                    log::warn!("The picture of the scene could not be saved: {e:#}");
                }
            });
        }
    }
    fn drop_parts(&mut self) {
        if let Some(x) = self.parts.take() {
            [x.mid, x.small].into_iter().for_each(|i| self.gpu.destroy_image(i));
            self.gpu.destroy_buffer(x.buf);
        }
    }
}
impl Drop for Snap {
    fn drop(&mut self) {
        self.drop_parts();
    }
}
/// Je vier Bildpunkte werden einer
fn half(px: &[u8], w: usize, h: usize) -> ColorImage {
    let (a, b) = (w / 2, h / 2);
    let at = |x: usize, y: usize, c: usize| px[(y * w + x) * 4 + c] as u32;
    let mut out = Vec::with_capacity(a * b * 4);
    for y in 0..b {
        for x in 0..a {
            for c in 0..3 {
                let sum = at(2 * x, 2 * y, c)
                    + at(2 * x + 1, 2 * y, c)
                    + at(2 * x, 2 * y + 1, c)
                    + at(2 * x + 1, 2 * y + 1, c);
                out.push((sum / 4) as u8);
            }
            out.push(255);
        }
    }
    ColorImage::from_rgba_unmultiplied([a, b], &out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_pixels_become_one() {
        let px: Vec<u8> = (0..4 * 2).flat_map(|i| [i * 10, 0, 100, 7]).collect();
        let i = half(&px, 4, 2);
        assert_eq!((i.resolution(), i.pixels()[0].to_array()), ([2, 1], [25, 0, 100, 255]));
    }
}
