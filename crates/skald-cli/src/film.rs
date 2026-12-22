//! Film aus dem laufenden Spiel: jeder Zeitschritt wird gerechnet und gezeichnet, egal wie lange das dauert.
use crate::engine::{Engine, Eye};
use anyhow::{Context, Result, ensure};
use skald_core::{
    audio::{Audio, RATE},
    input::Input,
};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

#[derive(clap::Args)]
pub struct Film {
    /// Scene, default is the start scene of the game
    #[arg(long)]
    pub scene: Option<String>,
    /// First second of game time
    #[arg(long, default_value_t = 0.0)]
    pub from: f32,
    /// Last second of game time
    #[arg(long)]
    pub to: f32,
    /// Size of the picture in pixels
    #[arg(long, default_value = "1920x1080", value_parser = crate::size)]
    pub size: [u32; 2],
    /// Frames per second, a divisor of 60
    #[arg(long, default_value_t = 60)]
    pub fps: u32,
    /// Internal resolution relative to the output
    #[arg(long, default_value_t = 1.0)]
    pub scale: f32,
    /// Draw every frame this many times: smooths light and edges
    #[arg(long, default_value_t = 3)]
    pub passes: u32,
    /// Permitted geometry error in pixels
    #[arg(long, default_value_t = 1.4)]
    pub lod: f32,
    /// Debug view 1 to 7, as in look
    #[arg(long, default_value_t = 0)]
    pub debug: u32,
    /// Quality for x264: smaller is better
    #[arg(long, default_value_t = 14)]
    pub crf: u32,
    /// Luau to run before the first frame. May be repeated
    #[arg(long)]
    pub eval: Vec<String>,
    /// Let a bot from bots/ play while the film is rendered
    #[arg(long)]
    pub bot: Option<String>,
    /// No sound track
    #[arg(long)]
    pub mute: bool,
    /// Output file. .mp4 and .mkv need ffmpeg, anything else is a folder for PNG pictures
    #[arg(long, short, default_value = "cache/film.mp4")]
    pub out: PathBuf,
}

pub fn run(mut e: Engine, s: &Film) -> Result<()> {
    ensure!((1..=60).contains(&s.fps) && 60 % s.fps == 0, "--fps {} does not work: 60 must be divisible by it", s.fps);
    ensure!(s.to > s.from, "--to must be later than --from");
    (e.r.quality.scale, e.r.quality.lod) = (s.scale, s.lod);
    if let Some(b) = &s.bot {
        e.game.set_bot(&e.a, Some(b))?;
    }
    for l in &s.eval {
        e.game.script.eval(l)?;
    }
    if let Some(d) = s.out.parent() {
        std::fs::create_dir_all(d)?;
    }
    let video = s.out.extension().is_some_and(|x| x == "mp4" || x == "mkv");
    // Bild und Ton entstehen getrennt und kommen erst am Ende zusammen
    let (raw, silent) = (
        s.out.with_extension("sound"),
        s.out.with_extension(format!("silent.{}", s.out.extension().unwrap_or_default().to_string_lossy())),
    );
    let mut sound = if video && !s.mute {
        e.audio = Some(Audio::tape(&e.a.sounds())?);
        Some(BufWriter::new(File::create(&raw)?))
    } else {
        None
    };
    let mut pipe = if video {
        let mut c = Command::new("ffmpeg");
        c.args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s"])
            .arg(format!("{}x{}", s.size[0], s.size[1]));
        c.args([
            "-r",
            &s.fps.to_string(),
            "-i",
            "-",
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-crf",
            &s.crf.to_string(),
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(if s.mute { &s.out } else { &silent });
        Some(
            c.stdin(Stdio::piped())
                .spawn()
                .context("ffmpeg not found. Install it, or give a folder for PNG pictures with --out")?,
        )
    } else {
        std::fs::create_dir_all(&s.out)?;
        None
    };
    let (dt, step) = (1.0 / 60.0, 60 / s.fps);
    let (from, to) = ((s.from * 60.0).round() as u32, (s.to * 60.0).round() as u32);
    let eye = Eye { debug: s.debug, ..Default::default() };
    let (t, mut n) = (Instant::now(), 0);
    for i in 0..to {
        e.tick(Input { dt, ..Default::default() })?;
        if let (Some(f), Some(a)) = (&mut sound, &mut e.audio) {
            let t = a.record(dt);
            if i >= from {
                for x in t {
                    f.write_all(&x.to_le_bytes())?;
                }
            }
        }
        // Eine Sekunde Vorlauf, damit Licht, Nebel und Kanten eingeschwungen sind
        if i + 60 < from || (i >= from && (i - from) % step != 0) {
            let l = std::mem::take(&mut e.game.world.borrow_mut().stamps);
            e.backlog.extend(l);
            continue;
        }
        let cut = e.game.world.borrow().cut;
        let img = e.settle(&eye, if i < from { 1 } else { s.passes }, cut)?;
        if i < from {
            continue;
        }
        match &mut pipe {
            Some(p) => p.stdin.as_mut().unwrap().write_all(&img.px).context("ffmpeg stopped accepting pictures")?,
            None => img.save(&s.out.join(format!("{n:05}.png")))?,
        }
        n += 1;
        if n % 120 == 0 {
            println!(
                "{n} frames, {:.1} s of film, rendering for {:.0} s",
                n as f32 / s.fps as f32,
                t.elapsed().as_secs_f32()
            );
        }
    }
    if let Some(mut p) = pipe {
        drop(p.stdin.take());
        ensure!(p.wait()?.success(), "ffmpeg failed");
    }
    if let Some(mut f) = sound {
        f.flush()?;
        drop(f);
        join(&silent, &raw, &s.out)?;
    }
    println!("{} | {n} frames in {:.0} s", s.out.display(), t.elapsed().as_secs_f32());
    Ok(())
}

/// Tonspur zum fertigen Bild, das Bild wird dabei nicht noch einmal komprimiert
fn join(silent: &Path, raw: &Path, out: &Path) -> Result<()> {
    let mut c = Command::new("ffmpeg");
    c.args(["-v", "error", "-y", "-i"])
        .arg(silent)
        .args(["-f", "f32le", "-ar", &RATE.to_string(), "-ac", "2", "-i"])
        .arg(raw);
    // Der Begrenzer fängt Spitzen ab, wenn viele Klänge zusammenfallen
    c.args([
        "-map",
        "0:v",
        "-map",
        "1:a",
        "-c:v",
        "copy",
        "-af",
        "alimiter=limit=0.95:level=false",
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-movflags",
        "+faststart",
    ])
    .arg(out);
    ensure!(
        c.status().context("could not start ffmpeg")?.success(),
        "ffmpeg could not add the sound to {}",
        out.display()
    );
    std::fs::remove_file(silent)?;
    Ok(std::fs::remove_file(raw)?)
}
