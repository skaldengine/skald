use anyhow::Result;
use skald_editor::{Editor, egui::ColorImage};
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, gpu_location_readback};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

const WIDTH: u32 = 1280;
const STEP: usize = 200;
const AGAIN: Duration = Duration::from_secs(25);

struct Parts {
    mid: Option<Image>,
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
    run: Option<(u64, Goal)>,
    last: Option<(Instant, PathBuf)>,
    keeps: bool,
}
impl Snap {
    pub fn new(gpu: &Arc<Gpu>, keeps: bool) -> Self {
        Self { gpu: gpu.clone(), parts: None, run: None, last: None, keeps }
    }
    pub fn waits(&self) -> bool {
        self.run.is_some()
    }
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
        let (w, h, far) = size(p.w(), p.h());
        if self.parts.as_ref().is_none_or(|x| (x.small.w(), x.small.h(), x.mid.is_some()) != (w, h, far)) {
            self.drop_parts();
            let make =
                |k: u32| self.gpu.image(&ImageDesc::d2("snap", skald_editor::paint::FORMAT, w * k, h * k).color());
            let buf = self.gpu.buffer("snap", w as u64 * h as u64 * 4, gpu_location_readback())?;
            self.parts = Some(Parts { mid: if far { Some(make(2)?) } else { None }, small: make(1)?, buf });
        }
        let x = self.parts.as_ref().unwrap();
        let cmd = self.gpu.begin()?;
        if let Some(mid) = &x.mid {
            cmd.blit(p, mid);
        }
        cmd.blit(x.mid.as_ref().unwrap_or(p), &x.small);
        cmd.copy_to_buffer(&x.small, &x.buf);
        self.gpu.submit(cmd, None)?;
        Ok(())
    }
    fn fetch(&mut self, ed: &mut Editor) {
        let (Some((_, goal)), Some(x)) = (self.run.take(), &self.parts) else { return };
        let (w, h) = (x.small.w() as usize, x.small.h() as usize);
        let px = &x.buf.read()[..w * h * 4];
        ed.album.put(goal.step, fewer(px, w, h, w.div_ceil(STEP)));
        if let Some(to) = goal.scene {
            let px = px.to_vec();
            ed.pictures.forget(&to);
            std::thread::spawn(move || {
                let save = || -> Result<()> {
                    let rgb: Vec<u8> = px.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2]]).collect();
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
            x.mid.into_iter().chain([x.small]).for_each(|i| self.gpu.destroy_image(i));
            self.gpu.destroy_buffer(x.buf);
        }
    }
}
impl Drop for Snap {
    fn drop(&mut self) {
        self.drop_parts();
    }
}
fn size(w: u32, h: u32) -> (u32, u32, bool) {
    let wide = w.clamp(32, WIDTH);
    (wide, (wide * h / w.max(1)).clamp(32, WIDTH), w > wide * 2)
}
fn fewer(px: &[u8], w: usize, h: usize, k: usize) -> ColorImage {
    let (a, b) = (w / k, h / k);
    let mut out = Vec::with_capacity(a * b * 4);
    for y in 0..b {
        for x in 0..a {
            for c in 0..3 {
                let row = |y: usize| (0..k).map(move |i| px[(y * w + x * k + i) * 4 + c] as usize).sum::<usize>();
                out.push(((0..k).map(|i| row(y * k + i)).sum::<usize>() / (k * k)) as u8);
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
        let i = fewer(&px, 4, 2, 2);
        assert_eq!((i.resolution(), i.pixels()[0].to_array()), ([2, 1], [25, 0, 100, 255]));
    }
    #[test]
    fn a_picture_is_never_made_larger() {
        assert_eq!(size(900, 600), (900, 600, false));
        assert_eq!(size(1920, 1080), (1280, 720, false));
        assert_eq!(size(3840, 2160), (1280, 720, true));
    }
}
