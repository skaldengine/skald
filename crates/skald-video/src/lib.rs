mod avi;
mod player;
#[cfg(test)]
mod tests;

pub use player::Player;

use anyhow::{Context, Result, ensure};
use skald_files::{Stream, exists, open};
use std::{
    io::{Cursor, Read, Seek, SeekFrom},
    path::Path,
    sync::{Mutex, PoisonError},
};
use zune_jpeg::{
    JpegDecoder,
    zune_core::{colorspace::ColorSpace, options::DecoderOptions},
};

pub const KIND: &str = "avi";
pub const OTHERS: [&str; 8] = ["mp4", "mkv", "webm", "mov", "m4v", "ogv", "wmv", "mpg"];

pub struct Film {
    pub size: [u32; 2],
    pub rate: f64,
    places: Vec<(u64, u32)>,
    file: Mutex<Stream<'static>>,
}
impl Film {
    pub fn open(path: &Path) -> Result<Self> {
        let name = path.file_name().unwrap_or_default().display();
        ensure!(exists(path), "{}", missing(path));
        let mut file = open(path).with_context(|| format!("videos/{name} cannot be read"))?;
        let d = avi::read(&mut file).with_context(|| {
            format!("videos/{name} is no film that Skald plays. Convert the original again with 'skald video FILE'")
        })?;
        Ok(Self { size: d.size, rate: d.rate, places: d.places, file: Mutex::new(file) })
    }
    pub fn count(&self) -> usize {
        self.places.len()
    }
    pub fn secs(&self) -> f64 {
        self.count() as f64 / self.rate
    }
    pub fn number(&self, at: f64) -> usize {
        ((at * self.rate + 1e-4).max(0.0) as usize).min(self.count() - 1)
    }
    pub fn picture(&self, n: usize, px: &mut Vec<u8>) -> Result<()> {
        let (at, len) = *self.places.get(n).context("the film has no such picture")?;
        let mut jpeg = vec![];
        {
            let mut f = self.file.lock().unwrap_or_else(PoisonError::into_inner);
            f.seek(SeekFrom::Start(at))?;
            (&mut *f).take(len.into()).read_to_end(&mut jpeg)?;
        }
        ensure!(jpeg.len() == len as usize, "picture {} is cut off", n + 1);
        unpack(&jpeg, self.size, px).with_context(|| format!("picture {} is damaged", n + 1))
    }
}
fn missing(path: &Path) -> String {
    let name = path.file_stem().unwrap_or_default().display();
    match OTHERS.iter().find(|k| exists(path.with_extension(k))) {
        Some(k) => {
            format!("videos/{name}.{k} cannot be played as it is. Convert it once with 'skald video videos/{name}.{k}'")
        }
        None => format!(
            "the folder videos/ has no film '{name}'. 'skald video FILE.mp4 --name {name}' makes videos/{name}.{KIND}"
        ),
    }
}
fn unpack(jpeg: &[u8], size: [u32; 2], px: &mut Vec<u8>) -> Result<()> {
    let o = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut d = JpegDecoder::new_with_options(Cursor::new(jpeg), o);
    d.decode_headers()?;
    let i = d.info().context("it has no size")?;
    let [w, h] = [i.width as u32, i.height as u32];
    ensure!([w, h] == size, "it has {w} × {h} points, and the film says {} × {}", size[0], size[1]);
    px.resize(size[0] as usize * size[1] as usize * 4, 255);
    Ok(d.decode_into(px)?)
}
