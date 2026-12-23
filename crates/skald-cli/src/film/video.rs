//! Bilder und Ton an ffmpeg geben. Beides entsteht getrennt und kommt erst am Ende zusammen.
use super::Film;
use anyhow::{Context, Result, ensure};
use skald_core::audio::RATE;
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

const QUIET: [&str; 3] = ["-v", "error", "-y"];

pub struct Video {
    ffmpeg: Child,
    sound: Option<Track>,
    out: PathBuf,
}
/// Tonspur als rohe Zahlen neben dem stummen Film
struct Track {
    file: BufWriter<File>,
    raw: PathBuf,
    silent: PathBuf,
    channels: usize,
}
impl Video {
    pub fn start(s: &Film) -> Result<Self> {
        let sound = if s.mute { None } else { Some(Track::create(&s.out, s.output.channels())?) };
        let mut c = Command::new("ffmpeg");
        c.args(QUIET).args(["-f", "rawvideo", "-pix_fmt", "rgba"]);
        c.args(["-s", &format!("{}x{}", s.size[0], s.size[1]), "-r", &s.fps.to_string(), "-i", "-"]);
        c.args(["-c:v", "libx264", "-preset", "medium", "-crf", &s.crf.to_string()]);
        c.args(["-pix_fmt", "yuv420p", "-movflags", "+faststart"]);
        let ffmpeg = c
            .arg(sound.as_ref().map_or(&s.out, |t| &t.silent))
            .stdin(Stdio::piped())
            .spawn()
            .context("ffmpeg not found. Install it, or give a folder for PNG pictures with --out")?;
        Ok(Self { ffmpeg, sound, out: s.out.clone() })
    }
    pub fn picture(&mut self, px: &[u8]) -> Result<()> {
        self.ffmpeg.stdin.as_mut().unwrap().write_all(px).context("ffmpeg stopped accepting pictures")
    }
    pub fn sound(&mut self, samples: &[f32]) -> Result<()> {
        if let Some(t) = &mut self.sound {
            for x in samples {
                t.file.write_all(&x.to_le_bytes())?;
            }
        }
        Ok(())
    }
    pub fn finish(mut self) -> Result<()> {
        drop(self.ffmpeg.stdin.take());
        ensure!(self.ffmpeg.wait()?.success(), "ffmpeg failed");
        match self.sound {
            Some(t) => t.join(&self.out),
            None => Ok(()),
        }
    }
}
impl Track {
    fn create(out: &Path, channels: usize) -> Result<Self> {
        let raw = out.with_extension("sound");
        let ext = out.extension().unwrap_or_default().to_string_lossy();
        let silent = out.with_extension(format!("silent.{ext}"));
        Ok(Self { file: BufWriter::new(File::create(&raw)?), raw, silent, channels })
    }
    /// Tonspur zum fertigen Bild, das Bild wird dabei nicht noch einmal komprimiert
    fn join(mut self, out: &Path) -> Result<()> {
        self.file.flush()?;
        drop(self.file);
        let mut c = Command::new("ffmpeg");
        c.args(QUIET).arg("-i").arg(&self.silent);
        c.args(["-f", "f32le", "-ar", &RATE.to_string(), "-ac", &self.channels.to_string(), "-i"]).arg(&self.raw);
        c.args(["-map", "0:v", "-map", "1:a", "-c:v", "copy"]);
        let bits = format!("{}k", 96 * self.channels);
        c.args(["-c:a", "aac", "-b:a", &bits, "-movflags", "+faststart"]);
        ensure!(
            c.arg(out).status().context("could not start ffmpeg")?.success(),
            "ffmpeg could not add the sound to {}",
            out.display()
        );
        std::fs::remove_file(self.silent)?;
        Ok(std::fs::remove_file(self.raw)?)
    }
}
