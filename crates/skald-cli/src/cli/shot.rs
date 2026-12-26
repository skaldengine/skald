use super::values::{size, vec3};
use crate::engine::{Engine, Eye, Img, idle};
use anyhow::Result;
use glam::Vec3;
use skald_core::files::Workspace;
use std::path::PathBuf;

const SETTLE: u32 = 30;

#[derive(clap::Args)]
pub struct Shot {
    #[arg(long, help = "Scene, default is the start scene of the game")]
    scene: Option<String>,
    #[arg(long, value_parser = vec3, allow_hyphen_values = true, help = "Camera position x,y,z")]
    cam: Option<Vec3>,
    #[arg(long, value_parser = vec3, allow_hyphen_values = true, help = "Point to look at x,y,z")]
    target: Option<Vec3>,
    #[arg(long, help = "Field of view in degrees")]
    fov: Option<f32>,
    #[arg(long, default_value = "1920x1080", value_parser = size, help = "Size of the picture in pixels")]
    size: [u32; 2],
    #[arg(
        long,
        default_value_t = 48,
        help = "Frames before the picture, so that light and anti-aliasing settle. The game goes on meanwhile, 48 are 0.8 s: for something short, such as sparks, use --strip 0.1"
    )]
    frames: u32,
    #[arg(long, default_value_t = 0.0, help = "Seconds of game time before the picture")]
    at: f32,
    #[arg(long, default_value_t = 0, help = "Debug view 1 to 13, as in look")]
    debug: u32,
    #[arg(long, help = "Internal resolution relative to the output")]
    scale: Option<f32>,
    #[arg(
        long,
        default_value_t = 0,
        help = "Average the raw light of this many frames instead of denoising it: a noise-free picture to compare with"
    )]
    reference: u32,
    #[arg(long, default_value = "high", help = "Quality level: low, medium, high, ultra, cinematic")]
    quality: String,
    #[arg(long, value_name = "KEY=VALUE", help = "Any option of the settings, for example picture.motion_blur=50")]
    set: Vec<String>,
    #[arg(long, help = "Luau to run before the first frame, for example 'world:find(\"hero\"):play(\"slash\")'")]
    eval: Vec<String>,
    #[arg(long, value_delimiter = ',', help = "Several moments on one sheet, for example 0.1,0.2,0.3")]
    strip: Vec<f32>,
    #[arg(long, default_value_t = 4, help = "Columns of the sheet")]
    cols: u32,
    #[arg(long, default_value_t = 2, help = "Reduce the pictures on the sheet by this factor")]
    shrink: u32,
    #[arg(
        long,
        value_name = "SHARE",
        help = "The loading screen instead of the game, with the bar at this share from 0 to 1 and every line it can have"
    )]
    loading: Option<f32>,
    #[arg(
        long,
        value_name = "FRAMES",
        default_value_t = 0,
        help = "Afterwards go on for so many frames as a running game does, and print what each step takes on the card: mean and longest"
    )]
    play: u32,
    #[arg(long, help = "List graphics memory by name")]
    memory: bool,
    #[arg(short, long, default_value = "cache/shot.png", help = "Output file")]
    pub out: PathBuf,
}

pub fn run(root: &Workspace, game: &str, validate: bool, s: &Shot) -> Result<()> {
    if let Some(share) = s.loading {
        return crate::window::loading_screen(root, game, s.size, share, &s.set)?.save(&s.out);
    }
    let mut e = Engine::headless(root, game, s.scene.as_deref(), s.size, validate)?;
    e.wear(&s.quality, &s.set)?;
    if let Some(k) = s.scale {
        e.r.quality.scale = k;
    }
    for l in &s.eval {
        println!("{}", e.game.script.eval(l)?);
    }
    if s.cols >= 100 {
        e.r.tests = 1u64 << (s.cols - 60);
    }
    let mut out = shoot(&mut e, s)?;
    let img = if out.len() == 1 {
        out.pop().unwrap()
    } else {
        Img::sheet(&out.iter().map(|i| i.half(s.shrink)).collect::<Vec<_>>(), s.cols)
    };
    img.save(&s.out)?;
    report(&e, s);
    if s.play > 0 {
        println!("As a running game, {} frames, mean and longest: {}", s.play, play(&mut e, s)?);
    }
    Ok(())
}
fn play(e: &mut Engine, s: &Shot) -> Result<String> {
    let eye = Eye { pos: s.cam, target: s.target, fov: s.fov, debug: s.debug };
    let mut all: Vec<(String, f32, f32)> = vec![];
    e.gently();
    let names = [
        "nothing",
        "sun",
        "soft edge",
        "cloud shade",
        "lamps",
        "near layer",
        "noise",
        "second",
        "aniso",
        "air",
        "close",
        "mirror",
        "weather",
        "after lookup",
        "after material",
        "aniso 4",
        "aniso 2",
        "lamp shadow",
        "soft lamp",
        "second side",
        "faint .5%",
        "faint 2%",
    ];
    let mut sums = vec![(0.0f32, 0u32); names.len()];
    for _ in 0..6 {
        for (c, sum) in sums.iter_mut().enumerate() {
            e.r.tests = if c == 0 { 0 } else { 1u64 << (40 + c) };
            for k in 0..28 {
                e.tick(idle())?;
                e.draw(None, &eye)?;
                let t = e.timings().into_iter().find(|t| t.0 == "materials");
                if let Some(t) = t.filter(|_| k >= 8) {
                    *sum = (sum.0 + t.1, sum.1 + 1);
                }
            }
        }
    }
    e.r.tests = 0;
    for (name, (sum, n)) in names.iter().zip(&sums) {
        println!("materials without {name}: {:.3}", sum / *n as f32);
    }
    for k in 0..s.play + SETTLE {
        e.tick(idle())?;
        e.draw(None, &eye)?;
        for (name, ms) in e.timings().into_iter().filter(|_| k >= SETTLE) {
            match all.iter_mut().find(|a| a.0 == name) {
                Some(a) => (a.1, a.2) = (a.1 + ms, a.2.max(ms)),
                None => all.push((name, ms, ms)),
            }
        }
    }
    let line = |(name, sum, most): &(String, f32, f32)| format!("{name} {:.3} {most:.2}", sum / s.play as f32);
    Ok(all.iter().map(line).collect::<Vec<_>>().join(" | "))
}
fn shoot(e: &mut Engine, s: &Shot) -> Result<Vec<Img>> {
    let eye = Eye { pos: s.cam, target: s.target, fov: s.fov, debug: s.debug };
    let strip = !s.strip.is_empty();
    let (at, extra, lead) =
        if strip { (s.strip.clone(), 0, s.frames.min(14)) } else { (vec![s.at], s.frames, s.frames.min(48)) };
    let (mut now, mut out) = (0, vec![]);
    for t in &at {
        let goal = (t / idle().dt).round() as u32 + extra;
        while now < goal || now == 0 {
            e.tick(idle())?;
            now += 1;
            if now + lead >= goal {
                if strip {
                    e.label(&format!("{t:.2} s"));
                }
                e.draw(None, &eye)?;
            }
        }
        out.push(if s.reference > 0 { reference(e, &eye, s.reference)? } else { e.capture()? });
    }
    Ok(out)
}
fn reference(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Img> {
    e.r.quality.reference = true;
    let img = e.settle(eye, frames, false);
    e.r.quality.reference = false;
    img
}
fn report(e: &Engine, s: &Shot) {
    println!(
        "{} | {} entities, {} clusters, {} triangles",
        s.out.display(),
        e.game.world.borrow().entities.len(),
        e.r.stats.clusters,
        e.r.stats.tris
    );
    println!("{}", e.timings().iter().map(|(n, v)| format!("{n} {v:.2}")).collect::<Vec<_>>().join(" | "));
    let loads = e.r.shadow_loads();
    if !loads.is_empty() {
        let all: Vec<_> = loads.iter().map(|(name, load)| format!("{name} {load:.2}")).collect();
        println!("Lists of the shadow maps, 1 is full: {}", all.join(" | "));
    }
    if s.memory {
        let (u, t) = e.gpu.memory();
        println!("The driver reports {} of {} MB", u >> 20, t >> 20);
        for (n, c, b) in e.gpu.memory_by_name().iter().take(40) {
            println!("{:6} MB  {c:4}×  {n}", b >> 20);
        }
    }
    for x in e.gpu.messages.0.lock().iter().take(12) {
        println!("VULKAN: {x}");
    }
}
