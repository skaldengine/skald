//! Film aus dem laufenden Spiel: jeder Zeitschritt wird gerechnet und gezeichnet, egal wie lange das dauert.
mod video;

use crate::engine::{Engine, Eye, Img, idle};
use anyhow::{Result, ensure};
use skald_core::audio::{Audio, Speakers};
use skald_core::files::Workspace;
use std::{path::PathBuf, time::Instant};
use video::Video;

#[derive(clap::Args)]
pub struct Film {
    /// Scene, default is the scene of the bot or the start scene of the game
    #[arg(long)]
    scene: Option<String>,
    /// First second of game time
    #[arg(long, default_value_t = 0.0)]
    from: f32,
    /// Last second of game time
    #[arg(long)]
    to: f32,
    /// Size of the picture in pixels
    #[arg(long, default_value = "1920x1080", value_parser = crate::cli::values::size)]
    size: [u32; 2],
    /// Frames per second, a divisor of 60
    #[arg(long, default_value_t = 60)]
    fps: u32,
    /// Internal resolution relative to the output
    #[arg(long, default_value_t = 1.0)]
    scale: f32,
    /// Draw every frame this many times: smooths light and edges
    #[arg(long, default_value_t = 3)]
    passes: u32,
    /// Permitted geometry error in pixels
    #[arg(long, default_value_t = 1.4)]
    lod: f32,
    /// Debug view 1 to 13, as in look
    #[arg(long, default_value_t = 0)]
    debug: u32,
    /// Quality for x264: smaller is better
    #[arg(long, default_value_t = 14)]
    crf: u32,
    /// Quality level: low, medium, high, ultra, cinematic
    #[arg(long, default_value = "high")]
    quality: String,
    /// Any option of the settings, for example picture.motion_blur=50
    #[arg(long, value_name = "KEY=VALUE")]
    set: Vec<String>,
    /// Luau to run before the first frame. May be repeated
    #[arg(long)]
    eval: Vec<String>,
    /// Let a bot from bots/ play while the film is rendered
    #[arg(long)]
    bot: Option<String>,
    /// Sound for stereo, headphones, 5.1 or 7.1
    #[arg(long, default_value = "stereo", value_parser = crate::tools::listen::speakers)]
    output: Speakers,
    /// No sound track
    #[arg(long)]
    mute: bool,
    /// Output file. .mp4 and .mkv need ffmpeg, anything else is a folder for PNG pictures
    #[arg(long, short, default_value = "cache/film.mp4")]
    pub out: PathBuf,
}

/// Wohin die fertigen Bilder gehen
enum Target {
    Video(Video),
    Folder(PathBuf),
}
impl Target {
    fn picture(&mut self, n: usize, img: &Img) -> Result<()> {
        match self {
            Target::Video(v) => v.picture(&img.px),
            Target::Folder(d) => img.save(&d.join(format!("{n:05}.png"))),
        }
    }
}

pub fn run(root: &Workspace, game: &str, validate: bool, s: &Film) -> Result<()> {
    // Ohne --scene beginnt der Film dort, wo der Testspieler anfangen will
    let start = s.bot.as_ref().and_then(|b| crate::tools::bot_scene(root, game, b));
    let mut e = Engine::headless(root, game, s.scene.as_deref().or(start.as_deref()), s.size, validate)?;
    ensure!((1..=60).contains(&s.fps) && 60 % s.fps == 0, "--fps {} does not work: 60 must be divisible by it", s.fps);
    ensure!(s.to > s.from, "--to must be later than --from");
    e.wear(&s.quality, &s.set)?;
    (e.r.quality.scale, e.r.quality.lod) = (s.scale, s.lod);
    if let Some(b) = &s.bot {
        e.game.set_bot(&e.a, Some(b))?;
    }
    for l in &s.eval {
        e.game.script.eval(l)?;
    }
    let mut target = open(&mut e, s)?;
    let t = Instant::now();
    let n = render(&mut e, s, &mut target)?;
    if let Target::Video(v) = target {
        v.finish()?;
    }
    println!("{} | {n} frames in {:.0} s", s.out.display(), t.elapsed().as_secs_f32());
    Ok(())
}
/// Video oder Ordner, je nach Endung. Zum Video schreibt die Engine den Ton mit.
fn open(e: &mut Engine, s: &Film) -> Result<Target> {
    if let Some(d) = s.out.parent() {
        std::fs::create_dir_all(d)?;
    }
    if !s.out.extension().is_some_and(|x| x == "mp4" || x == "mkv") {
        std::fs::create_dir_all(&s.out)?;
        return Ok(Target::Folder(s.out.clone()));
    }
    if !s.mute {
        let mut a = Audio::tape_for(&e.a.sounds(), s.output)?;
        // Ein Film spielt voll ausgesteuert. Nur wer selbst einen Regler nennt, hört es wie der Spieler
        if s.set.iter().any(|o| o.starts_with("sound.")) {
            a.volumes(&e.game.world.borrow().desk.settings.volumes(), false);
        }
        e.audio = Some(a);
    }
    Ok(Target::Video(Video::start(s)?))
}
/// Rückgabe: Anzahl der Bilder
fn render(e: &mut Engine, s: &Film, target: &mut Target) -> Result<usize> {
    let step = 60 / s.fps;
    let (from, to) = ((s.from * 60.0).round() as u32, (s.to * 60.0).round() as u32);
    let eye = Eye { debug: s.debug, ..Default::default() };
    let (t, mut n, mut rough, mut load) = (Instant::now(), 0, 1f32, 0f32);
    for i in 0..to {
        e.tick(idle())?;
        if let (Some(a), Target::Video(v)) = (&mut e.audio, &mut *target) {
            // Auch vor dem ersten Bild mitlaufen lassen, damit Bild und Ton zusammenbleiben
            let sound = a.record(idle().dt);
            if i >= from {
                v.sound(&sound)?;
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
        target.picture(n, &img)?;
        n += 1;
        let g = e.r.res.streaming();
        (rough, load) = (rough.max(g.rough), load.max(e.r.stats.load));
        if n % 120 == 0 {
            println!(
                "{n} frames, {:.1} s of film, rendering for {:.0} s",
                n as f32 / s.fps as f32,
                t.elapsed().as_secs_f32()
            );
        }
    }
    // Sonst sieht man es dem Film nur an
    if rough > 1.05 {
        println!("Graphics memory was short: some models are up to {rough:.1} times coarser than --lod asks for");
    }
    if load > 1.0 {
        println!(
            "Some geometry is missing, the lists were {load:.1} times too short. Try a larger --lod or a smaller --size"
        );
    }
    Ok(n)
}
