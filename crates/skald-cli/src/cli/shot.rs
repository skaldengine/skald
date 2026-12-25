//! `skald shot`: ein Bild oder einen Bogen aus mehreren Zeitpunkten aufnehmen, ohne Fenster und ohne Dev-Modus.
use super::values::{size, vec3};
use crate::engine::{Engine, Eye, Img, idle};
use anyhow::Result;
use glam::Vec3;
use skald_core::files::Workspace;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Shot {
    /// Scene, default is the start scene of the game
    #[arg(long)]
    scene: Option<String>,
    /// Camera position x,y,z
    #[arg(long, value_parser = vec3, allow_hyphen_values = true)]
    cam: Option<Vec3>,
    /// Point to look at x,y,z
    #[arg(long, value_parser = vec3, allow_hyphen_values = true)]
    target: Option<Vec3>,
    /// Field of view in degrees
    #[arg(long)]
    fov: Option<f32>,
    /// Size of the picture in pixels
    #[arg(long, default_value = "1920x1080", value_parser = size)]
    size: [u32; 2],
    /// Frames before the picture, so that light and anti-aliasing settle. The game goes on meanwhile, 48 are 0.8 s:
    /// for something short, such as sparks, use --strip 0.1
    #[arg(long, default_value_t = 48)]
    frames: u32,
    /// Seconds of game time before the picture
    #[arg(long, default_value_t = 0.0)]
    at: f32,
    /// Debug view 1 to 13, as in look
    #[arg(long, default_value_t = 0)]
    debug: u32,
    /// Internal resolution relative to the output
    #[arg(long)]
    scale: Option<f32>,
    /// Average the raw light of this many frames instead of denoising it: a noise-free picture to compare with
    #[arg(long, default_value_t = 0)]
    reference: u32,
    /// Quality level: low, medium, high, ultra, cinematic
    #[arg(long, default_value = "high")]
    quality: String,
    /// Any option of the settings, for example picture.motion_blur=50
    #[arg(long, value_name = "KEY=VALUE")]
    set: Vec<String>,
    /// Luau to run before the first frame, for example 'world:find("held"):play("hieb1")'
    #[arg(long)]
    eval: Vec<String>,
    /// Several moments on one sheet, for example 0.1,0.2,0.3
    #[arg(long, value_delimiter = ',')]
    strip: Vec<f32>,
    /// Columns of the sheet
    #[arg(long, default_value_t = 4)]
    cols: u32,
    /// Reduce the pictures on the sheet by this factor
    #[arg(long, default_value_t = 2)]
    shrink: u32,
    /// The loading screen instead of the game, with the bar at this share from 0 to 1 and every line it can have
    #[arg(long, value_name = "SHARE")]
    loading: Option<f32>,
    /// List graphics memory by name
    #[arg(long)]
    memory: bool,
    /// Output file
    #[arg(short, long, default_value = "cache/shot.png")]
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
    let mut out = shoot(&mut e, s)?;
    let img = if out.len() == 1 {
        out.pop().unwrap()
    } else {
        Img::sheet(&out.iter().map(|i| i.half(s.shrink)).collect::<Vec<_>>(), s.cols)
    };
    img.save(&s.out)?;
    report(&e, s);
    Ok(())
}
/// Spiel laufen lassen und jeden Zeitpunkt aufnehmen
fn shoot(e: &mut Engine, s: &Shot) -> Result<Vec<Img>> {
    let eye = Eye { pos: s.cam, target: s.target, fov: s.fov, debug: s.debug };
    let strip = !s.strip.is_empty();
    // Ein Einzelbild bekommt Zeit, damit sich Licht und Kanten beruhigen. `lead`: so viele Bilder davor mitzeichnen
    let (at, extra, lead) =
        if strip { (s.strip.clone(), 0, s.frames.min(14)) } else { (vec![s.at], s.frames, s.frames.min(48)) };
    let (mut now, mut out) = (0, vec![]);
    for t in &at {
        let goal = (t / idle().dt).round() as u32 + extra;
        while now < goal || now == 0 {
            e.tick(idle())?;
            now += 1;
            // Kurz vor der Aufnahme mitzeichnen, damit Spuren und Verlauf stimmen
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
/// Denselben Moment so oft zeichnen, bis das Mittel des Lichts nicht mehr rauscht
fn reference(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Img> {
    e.r.quality.reference = true;
    let img = e.settle(eye, frames, false);
    e.r.quality.reference = false;
    img
}
/// Eckdaten zum Bild, Zeiten je Abschnitt und auf Wunsch der Speicher
fn report(e: &Engine, s: &Shot) {
    println!(
        "{} | {} entities, {} clusters, {} triangles",
        s.out.display(),
        e.game.world.borrow().entities.len(),
        e.r.stats.clusters,
        e.r.stats.tris
    );
    println!("{}", e.timings().iter().map(|(n, v)| format!("{n} {v:.2}")).collect::<Vec<_>>().join(" | "));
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
