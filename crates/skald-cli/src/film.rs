//! Film aus dem laufenden Spiel: jeder Zeitschritt wird gerechnet und gezeichnet, egal wie lange das dauert.
use crate::engine::{Engine, Eye};
use anyhow::{Context, Result, ensure};
use skald_core::input::Input;
use std::{io::Write, path::PathBuf, process::{Command, Stdio}, time::Instant};

#[derive(clap::Args)]
pub struct Film {
    #[arg(long)]
    pub scene: Option<String>,
    /// Beginn in Sekunden Spielzeit
    #[arg(long, default_value_t = 0.0)]
    pub from: f32,
    /// Ende in Sekunden Spielzeit
    #[arg(long)]
    pub to: f32,
    #[arg(long, default_value = "1920x1080", value_parser = crate::size)]
    pub size: [u32; 2],
    /// Bilder je Sekunde, ein Teiler von 60
    #[arg(long, default_value_t = 60)]
    pub fps: u32,
    /// Renderauflösung im Verhältnis zur Ausgabe
    #[arg(long, default_value_t = 1.0)]
    pub scale: f32,
    /// Jedes Bild so oft zeichnen: glättet Licht und Kanten
    #[arg(long, default_value_t = 3)]
    pub passes: u32,
    /// Erlaubter Geometriefehler in Bildpunkten
    #[arg(long, default_value_t = 1.4)]
    pub lod: f32,
    /// Kontrollansicht wie bei look
    #[arg(long, default_value_t = 0)]
    pub debug: u32,
    /// Qualität für x264: kleiner ist besser
    #[arg(long, default_value_t = 14)]
    pub crf: u32,
    /// Luau vor dem ersten Bild
    #[arg(long)]
    pub eval: Vec<String>,
    /// Zieldatei. Mit .mp4 oder .mkv über ffmpeg, sonst ein Ordner für PNG-Bilder
    #[arg(long, short, default_value = "cache/film.mp4")]
    pub out: PathBuf,
}

pub fn run(mut e: Engine, s: &Film) -> Result<()> {
    ensure!((1..=60).contains(&s.fps) && 60 % s.fps == 0, "--fps {} geht nicht: 60 muss sich dadurch teilen lassen", s.fps);
    ensure!(s.to > s.from, "--to muss nach --from liegen");
    (e.r.quality.scale, e.r.quality.lod) = (s.scale, s.lod);
    for l in &s.eval {
        e.game.script.eval(l)?;
    }
    if let Some(d) = s.out.parent() {
        std::fs::create_dir_all(d)?;
    }
    let video = s.out.extension().is_some_and(|x| x == "mp4" || x == "mkv");
    let mut pipe = if video {
        let mut c = Command::new("ffmpeg");
        c.args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s"]).arg(format!("{}x{}", s.size[0], s.size[1]));
        c.args(["-r", &s.fps.to_string(), "-i", "-", "-c:v", "libx264", "-preset", "medium", "-crf", &s.crf.to_string(), "-pix_fmt", "yuv420p", "-movflags", "+faststart"]).arg(&s.out);
        Some(c.stdin(Stdio::piped()).spawn().context("ffmpeg nicht gefunden. Installiere es oder gib mit --out einen Ordner für PNG-Bilder an")?)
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
            Some(p) => p.stdin.as_mut().unwrap().write_all(&img.px).context("ffmpeg nimmt keine Bilder mehr an")?,
            None => img.save(&s.out.join(format!("{n:05}.png")))?,
        }
        n += 1;
        if n % 120 == 0 {
            println!("{n} Bilder, {:.1} s Film, {:.0} s gerechnet", n as f32 / s.fps as f32, t.elapsed().as_secs_f32());
        }
    }
    if let Some(mut p) = pipe {
        drop(p.stdin.take());
        ensure!(p.wait()?.success(), "ffmpeg ist gescheitert");
    }
    println!("{} | {n} Bilder in {:.0} s", s.out.display(), t.elapsed().as_secs_f32());
    Ok(())
}
