//! `skald listen`: Ton ohne Lautsprecher und ohne Grafikkarte rechnen oder eine Datei ansehen. Schreibt WAV, Bild und
//! Kennzahlen, bei gleicher Eingabe immer dieselben.
use crate::engine::idle;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_core::{
    assets::Assets,
    audio::{Audio, RATE, Speakers},
    script::Game,
};
use skald_sound::{Source, clip, look};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

#[derive(clap::Args)]
pub struct Listen {
    /// Look at this sound file instead of rendering a scene. A name from sounds/ also works
    file: Option<String>,
    /// Scene, default is the scene of the bot or the start scene of the game
    #[arg(long)]
    scene: Option<String>,
    /// Let a bot from bots/ play
    #[arg(long)]
    bot: Option<String>,
    /// Seconds to render
    #[arg(long, default_value_t = 10.0)]
    seconds: f32,
    /// First second to keep
    #[arg(long, default_value_t = 0.0)]
    from: f32,
    /// Luau to run before the first frame. May be repeated
    #[arg(long)]
    eval: Vec<String>,
    /// stereo, headphones, 5.1 or 7.1
    #[arg(long, default_value = "stereo", value_parser = speakers)]
    output: Speakers,
    /// WAV file. The picture gets the same name with .png
    #[arg(long, short, default_value = "cache/listen.wav")]
    pub out: PathBuf,
    /// Width of the picture in pixels
    #[arg(long, default_value_t = 1400)]
    width: u32,
}
pub fn speakers(s: &str) -> Result<Speakers, String> {
    serde_json::from_value(json!(s)).map_err(|_| "expected stereo, headphones, 5.1 or 7.1".into())
}
pub fn listen(root: &Workspace, game: &str, o: &Listen) -> Result<()> {
    let v = match &o.file {
        Some(f) => file(root, game, o, f)?,
        None => scene(root, game, o)?,
    };
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(())
}
/// Bild und Kennzahlen. `x`: Kanäle abwechselnd
pub fn show(x: &[f32], channels: usize, title: &str, png: &Path, width: u32) -> Result<Value> {
    ensure!(!x.is_empty(), "there is no sound to look at");
    if let Some(d) = png.parent() {
        std::fs::create_dir_all(d)?;
    }
    look::picture(x, channels, title, width).save(png).with_context(|| png.display().to_string())?;
    let mut v = serde_json::to_value(look::facts(x, channels))?;
    let m = look::mono(x, channels);
    let bands = [(80.0, 400.0), (400.0, 3500.0), (3500.0, 12000.0)].map(|(a, b)| look::decay_in(&m, a, b));
    if bands.iter().any(|b| b.is_some()) {
        v["decays"] = json!(bands);
    }
    v["picture"] = json!(png);
    Ok(v)
}
fn file(root: &Workspace, game: &str, o: &Listen, f: &str) -> Result<Value> {
    let dirs = [root.game(game).join("sounds"), root.join("cache/art/sounds")];
    let named =
        || dirs.iter().flat_map(|d| clip::KINDS.iter().map(move |k| d.join(format!("{f}.{k}")))).find(|p| p.exists());
    let p = Some(PathBuf::from(f)).filter(|p| p.exists()).or_else(named);
    let p = p.with_context(|| format!("the file {f} is missing, also in {}", dirs[0].display()))?;
    let bytes = std::fs::read(&p)?;
    let size = bytes.len();
    let s = Source::new(bytes).with_context(|| p.display().to_string())?;
    let c = s.channels();
    let x: Vec<f32> = s.samples()?.iter().flat_map(|x| x[..c].to_vec()).collect();
    let name = p.file_name().unwrap_or_default().to_string_lossy();
    let mut v = show(&x, c, &name, &o.out.with_extension("png"), o.width)?;
    (v["file"], v["kilobytes"]) = (json!(p), json!(size / 1024));
    Ok(v)
}
fn scene(root: &Workspace, game: &str, o: &Listen) -> Result<Value> {
    ensure!(o.seconds > 0.0 && o.seconds <= 3600.0, "--seconds must be between 0 and 3600");
    let mut a = Assets::open(root, game)?;
    let m = a.all_models()?;
    a.ready(&m)?;
    a.load_infos(&m)?;
    let start = o.bot.as_ref().and_then(|b| super::bot_scene(root, game, b));
    let scene = o.scene.clone().or(start).unwrap_or_else(|| a.info.start.clone());
    let mut g = Game::new(&a, &scene, Default::default())?;
    if let Some(b) = &o.bot {
        g.set_bot(&a, Some(b))?;
    }
    for e in &o.eval {
        g.script.eval(e)?;
    }
    let mut s = Audio::tape_for(&a.sounds(), o.output)?;
    let c = s.channels();
    let (mut x, mut mixing, mut front) = (vec![], 0.0, 0.0);
    for i in 0..(o.seconds * 60.0).round() as u32 {
        g.tick(&a, idle(), [1920, 1080])?;
        let mut w = g.world.borrow_mut();
        let t = Instant::now();
        s.update(&mut w);
        front += t.elapsed().as_secs_f32();
        let t = Instant::now();
        let new = s.record(idle().dt);
        mixing += t.elapsed().as_secs_f32();
        w.tape.get_or_insert_default().add(&stereo(&new, c));
        if i as f32 / 60.0 >= o.from {
            x.extend(new);
        }
        if w.store.contains_key("_test") {
            break;
        }
    }
    if let Some(d) = o.out.parent() {
        std::fs::create_dir_all(d)?;
    }
    clip::save(&o.out, &x, c)?;
    let title = format!("{game}/{scene}");
    let mut v = show(&x, c, &title, &o.out.with_extension("png"), o.width)?;
    let secs = x.len() as f32 / c as f32 / RATE as f32;
    v["wav"] = json!(o.out);
    // Anteil eines Kerns, den Mischer und Vorbereitung brauchen
    v["cost"] =
        json!({ "mixer_percent": mixing / (secs + o.from) * 100.0, "frame_ms": front / (secs + o.from) / 0.06 });
    v["state"] = s.state(&g.world.borrow(), 12);
    Ok(v)
}
/// Nur vorn links und rechts
pub fn stereo(x: &[f32], channels: usize) -> Vec<f32> {
    if channels == 2 { x.to_vec() } else { x.chunks(channels).flat_map(|f| [f[0], f[1]]).collect() }
}
