//! `skald upscale`: alle Verfahren zum Hochskalieren an derselben bewegten Szene messen und nebeneinander zeigen.
//! Verglichen wird mit einem Bild, das bei voller Auflösung aus vielen Durchgängen gemittelt ist.
mod between;
mod score;
mod sheet;

use crate::engine::{Engine, Eye, Img, measure};
use anyhow::{Context, Result, ensure};
use score::Score;
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_core::{
    input::{Input, Replay},
    script::Game,
};
use skald_render::Method;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Opts {
    /// Only list the upscalers, their modes and whether they work here
    #[arg(long)]
    list: bool,
    /// Scene, default is the scene of the bot or the start scene of the game
    #[arg(long)]
    scene: Option<String>,
    /// Let a bot from bots/ play
    #[arg(long)]
    bot: Option<String>,
    /// Luau to run before the first frame. May be repeated
    #[arg(long)]
    eval: Vec<String>,
    /// Second of game time at which the comparison begins
    #[arg(long, default_value_t = 1.0)]
    at: f32,
    /// Check frame generation instead: frames in between, computed and really drawn. Uses the first method and mode
    #[arg(long)]
    between: bool,
    /// Frames per second. With --between, half of them are drawn and half are computed
    #[arg(long)]
    fps: Option<f32>,
    /// Frames to compare. 30 more run before them so that every history is filled
    #[arg(long, default_value_t = 24)]
    frames: usize,
    /// Size of the output in pixels
    #[arg(long, default_value = "2560x1440", value_parser = crate::cli::values::size)]
    size: [u32; 2],
    /// Upscalers: skald, fsr, xess, dlss. Default: all that work here
    #[arg(long, value_delimiter = ',')]
    methods: Vec<String>,
    /// Modes: native, quality, balanced, performance, ultra
    #[arg(long, value_delimiter = ',', default_value = "quality,performance")]
    modes: Vec<String>,
    /// Part of the picture for the sheet, not reduced: x,y,width,height in pixels
    #[arg(long, value_delimiter = ',')]
    crop: Vec<u32>,
    /// Moments on the sheet
    #[arg(long, default_value_t = 4)]
    shown: usize,
    /// Passes averaged for the reference picture
    #[arg(long, default_value_t = 48)]
    passes: u32,
    /// Folder for the pictures
    #[arg(short, long, default_value = "cache/upscale")]
    pub out: PathBuf,
}

/// Bilder, die ungemessen vorweglaufen, damit jeder Verlauf voll ist
const LEAD: usize = 30;

pub fn run(root: &Workspace, game: &str, validate: bool, o: &Opts) -> Result<()> {
    let start = o.bot.as_ref().and_then(|b| crate::tools::bot_scene(root, game, b));
    let mut e = Engine::headless(root, game, o.scene.as_deref().or(start.as_deref()), o.size, validate)?;
    if o.list {
        println!("{}", serde_json::to_string_pretty(&e.r.upscalers)?);
        return Ok(());
    }
    if o.between { between::run(&mut e, o) } else { compare(&mut e, o) }?;
    for x in e.gpu.messages.0.lock().iter().take(12) {
        println!("VULKAN: {x}");
    }
    Ok(())
}
fn compare(e: &mut Engine, o: &Opts) -> Result<()> {
    let runs = runs(e, o)?;
    let (tape, from) = record(e, o)?;
    let truth = truth(e, o, &tape, from)?;
    let mut rows = vec![("reference".to_string(), sheet::pick(&truth, o))];
    let mut out = vec![];
    for (m, mode) in runs {
        let name = format!("{} {}", m.id(), mode.0);
        let (pics, j) = trial(e, o, &tape, from, (m, &mode), &truth)?;
        println!("{}", json!({"run": name, "result": j}));
        out.push(j);
        pics.last().context("no frames")?.save(&o.out.join(format!("{}_{}.png", m.id(), mode.0)))?;
        rows.push((name, sheet::pick(&pics, o)));
    }
    truth.last().context("no frames")?.save(&o.out.join("reference.png"))?;
    let p = o.out.join("strip.png");
    sheet::strip(e, rows)?.save(&p)?;
    println!("{}", json!({"images": [p], "results": out}));
    Ok(())
}

/// Name der Stufe und Renderauflösung im Verhältnis zur Ausgabe
type Mode = (String, f32);
/// Gewünschte Paare aus Verfahren und Stufe
fn runs(e: &Engine, o: &Opts) -> Result<Vec<(Method, Mode)>> {
    let all = &e.r.upscalers;
    let mut v = vec![];
    for (m, info) in Method::ALL.into_iter().zip(all) {
        let works = info.missing.is_none();
        let asked = o.methods.contains(&info.id);
        ensure!(!asked || works, "The upscaler '{}' does not work here: {}", info.id, info.note);
        if asked || o.methods.is_empty() && works {
            for n in &o.modes {
                let have = || info.modes.iter().map(|m| &m.0[..]).collect::<Vec<_>>().join(", ");
                let mode = info.modes.iter().find(|m| m.0 == *n);
                v.push((
                    m,
                    mode.cloned().with_context(|| format!("Mode '{n}' does not exist. Available: {}", have()))?,
                ));
            }
        }
    }
    let known = |n: &String| all.iter().any(|i| i.id == *n);
    if let Some(n) = o.methods.iter().find(|n| !known(n)) {
        anyhow::bail!("Upscaler '{n}' does not exist. Available: skald, fsr, xess, dlss");
    }
    ensure!(!v.is_empty(), "Nothing to compare: name at least one of --methods and --modes");
    Ok(v)
}
/// Einmal durchspielen und die Eingaben festhalten. Rückgabe: Aufzeichnung und Bild, bei dem es losgeht
fn record(e: &mut Engine, o: &Opts) -> Result<(Replay, usize)> {
    if let Some(b) = &o.bot {
        e.game.set_bot(&e.a, Some(b))?;
    }
    for l in &o.eval {
        e.game.eval(l)?;
    }
    let fps = o.fps.unwrap_or(if o.between { 120.0 } else { 60.0 }).clamp(20.0, 480.0);
    let from = (o.at * fps).round().max(1.0) as usize;
    for _ in 0..from + LEAD + o.frames {
        e.game.tick(&e.a, Input { dt: 1.0 / fps, ..Default::default() }, o.size)?;
        e.game.world.borrow_mut().audio.clear();
    }
    Ok((e.game.replay.clone(), from))
}
/// Zurück an den Anfang, dann jedes Bild weiterrechnen und `f` überlassen. Bildnummern unter 0 sind Vorlauf
fn replay(
    e: &mut Engine,
    tape: &Replay,
    from: usize,
    mut f: impl FnMut(&mut Engine, isize) -> Result<()>,
) -> Result<()> {
    let g = Game::play(&e.a, tape, from)?;
    e.replace(g)?;
    e.r.restart();
    for (k, i) in tape.frames[from..].iter().enumerate() {
        e.tick(i.clone())?;
        e.game.world.borrow_mut().cut |= k == 0;
        f(e, k as isize - LEAD as isize)?;
    }
    Ok(())
}
/// Das Bild, wie es sein sollte: volle Auflösung, viele Durchgänge
fn truth(e: &mut Engine, o: &Opts, tape: &Replay, from: usize) -> Result<Vec<Img>> {
    let old = (e.r.quality, e.r.upscaling.clone(), std::mem::replace(&mut e.r.reference, 2));
    // Ohne Nachschärfen: Das gemittelte Bild ist so scharf, wie die Bildpunkte es erlauben
    (e.r.quality.scale, e.r.quality.sharpen) = (1.0, 0.0);
    e.r.upscaling.name = Method::Skald.id().into();
    let mut v = vec![];
    let r = replay(e, tape, from, |e, k| {
        if k < -1 {
            return e.draw(None, &Eye::default()).map(|_| ());
        }
        let i = e.settle(&Eye::default(), o.passes, true)?;
        if k >= 0 {
            v.push(i);
        }
        Ok(())
    });
    (e.r.quality, e.r.upscaling, e.r.reference) = old;
    r.map(|_| v)
}
/// Zeichnen, bis das eingestellte Verfahren wirklich arbeitet: Manche bauen sich neben dem Spiel auf
fn wait(e: &mut Engine, m: Method) -> Result<()> {
    let start = std::time::Instant::now();
    loop {
        e.draw(None, &Eye::default())?;
        if e.r.upscaler() == m {
            return Ok(());
        }
        let it = &e.r.upscalers[m as usize];
        ensure!(it.missing.is_none(), "The upscaler '{}' does not work here: {}", it.id, it.note);
        ensure!(start.elapsed().as_secs() < 120, "The upscaler '{}' was not ready after two minutes", it.id);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
/// Ein Verfahren in einer Stufe: Bilder und Zahlen
fn trial(
    e: &mut Engine,
    o: &Opts,
    tape: &Replay,
    from: usize,
    (m, mode): (Method, &Mode),
    truth: &[Img],
) -> Result<(Vec<Img>, Value)> {
    let old = (e.r.quality, e.r.upscaling.clone(), std::mem::replace(&mut e.r.reference, 1));
    (e.r.quality.scale, e.r.upscaling.name) = (mode.1, m.id().into());
    let (mut pics, mut score, mut up, mut all) = (vec![], Score::default(), 0.0, 0.0);
    wait(e, m)?;
    let r = replay(e, tape, from, |e, k| {
        e.draw(None, &Eye::default())?;
        ensure!(e.r.upscaler() == m, "The upscaler '{}' gave up in the middle, see the log", m.id());
        if k < 0 {
            return Ok(());
        }
        let i = e.capture()?;
        let before = pics.last().map(|p| (p, &truth[k as usize - 1]));
        score.add(&i, &truth[k as usize], before);
        pics.push(i);
        let t = e.timings();
        up += t.iter().filter(|t| t.0 == "upscale").map(|t| t.1).sum::<f32>() / o.frames as f32;
        all += e.gpu_ms() / o.frames as f32;
        Ok(())
    });
    let res = e.r.render_size();
    let mb = e.gpu.memory_by_name().iter().filter(|x| x.0.starts_with(m.id())).map(|x| x.2).sum::<u64>() >> 20;
    (e.r.quality, e.r.upscaling, e.r.reference) = old;
    r?;
    let mut j = score.result();
    let (up, all) = (measure::r2(up), measure::r2(all));
    let more = json!({"upscaler": m.id(), "mode": mode.0, "render": res, "output": o.size, "upscale_ms": up,
        "gpu_ms": all, "extra_mb": mb});
    j.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    Ok((pics, j))
}
