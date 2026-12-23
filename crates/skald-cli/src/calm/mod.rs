//! `skald calm`: Wie ruhig ist das Bild, wenn sich die Kamera bewegt? Feste Fahrten aus calm.toml werden mit Bildern
//! verglichen, die aus vielen Durchgängen gemittelt sind. Auf Wunsch wird jede Ursache einzeln abgeschaltet.
mod causes;
mod paths;
mod score;

use crate::{
    engine::{Engine, Eye, Img, measure::r2},
    upscale::tape::{self, Act, LEAD},
};
use anyhow::{Context, Result, ensure};
use causes::{Before, Cause};
use paths::{Begin, Path};
use score::{Field, Unrest, Way, r3};
use serde_json::{Value, json};
use skald_core::{files::Workspace, input::Replay, script::Game};
use skald_render::{Method, T_WIND};
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Opts {
    /// Camera paths from calm.toml. Default: all
    paths: Vec<String>,
    /// Switch these causes off one at a time: shapes, leaves, noise, indirect, wind, … or all
    #[arg(long, value_delimiter = ',')]
    without: Vec<String>,
    /// Frames to compare. 30 more run before them so that every history is filled
    #[arg(long, default_value_t = 20)]
    frames: usize,
    #[arg(long, default_value_t = 60.0)]
    fps: f32,
    /// Size of the output in pixels
    #[arg(long, default_value = "1920x1080", value_parser = crate::cli::values::size)]
    size: [u32; 2],
    /// Settings of the player while measuring, for example graphics.preset=low. May be repeated
    #[arg(long, value_name = "KEY=VALUE")]
    set: Vec<String>,
    /// Passes averaged for the reference picture
    #[arg(long, default_value_t = 32)]
    passes: u32,
    /// Also save this part of six frames in a row: x,y,width,height in pixels
    #[arg(long, value_delimiter = ',')]
    crop: Vec<u32>,
    /// Folder for the pictures
    #[arg(short, long, default_value = "cache/calm")]
    pub out: PathBuf,
}

/// So viele Bilder hintereinander zeigt der Bogen
const SHOWN: usize = 6;
/// Erlaubter Geometriefehler im Vergleichsbild: so klein, dass kein Wechsel zu sehen ist. Passt das nicht in die Listen
/// der Karte, wird es gröber, höchstens bis `COARSE`
const FINE: f32 = 0.7;
const COARSE: f32 = 3.0;

/// Nummer des Wassers in [`Truth::group`]
const WATER: u16 = 1;

/// Eine Fahrt, bereit zum Abspielen
struct Ride<'a> {
    path: &'a Path,
    tape: Replay,
    from: usize,
    fps: f32,
}
/// Wie es sein sollte
struct Truth {
    light: Vec<Field>,
    way: Vec<Way>,
    /// Modell je Bildpunkt am Ende der Fahrt
    group: Vec<u16>,
    names: Vec<String>,
    crops: Vec<Img>,
    last: Option<Img>,
    /// Erlaubter Geometriefehler
    lod: f32,
}

pub fn run(root: &Workspace, game: &str, validate: bool, o: &Opts) -> Result<()> {
    let mut e = Engine::headless(root, game, None, o.size, validate)?;
    let causes = causes::pick(&o.without)?;
    let mut all = vec![];
    for p in paths::load(&e.a, &o.paths)? {
        all.push(measure(&mut e, o, &p, &causes).with_context(|| format!("path '{}'", p.name))?);
    }
    let mean = |k: &str| r2(all.iter().filter_map(|j| j[k].as_f64()).sum::<f64>() as f32 / all.len().max(1) as f32);
    let sum = json!({"paths": all.len(), "flicker_percent": mean("flicker_percent"),
        "dry_flicker_percent": mean("dry_flicker_percent"), "blink_percent": mean("blink_percent"),
        "detail_percent": mean("detail_percent")});
    println!("{}", json!({"mean": sum}));
    e.gpu.messages.0.lock().iter().take(12).for_each(|x| println!("VULKAN: {x}"));
    Ok(())
}

fn measure(e: &mut Engine, o: &Opts, p: &Path, causes: &[&'static Cause]) -> Result<Value> {
    let g = Game::new(&e.a, &p.scene, Default::default())?;
    e.replace(g)?;
    e.choose(&o.set)?;
    let (from, eval) = ((p.at * o.fps).round().max(1.0) as usize, [p.eval.clone()]);
    let act = Act { bot: p.bot.as_deref(), eval: &eval, fps: o.fps };
    let ride = Ride { path: p, tape: tape::record(e, &act, from, o.frames)?, from, fps: o.fps };
    let truth = truth(e, o, &ride, None)?;
    let (u, mut j, pics) = trial(e, o, &ride, None, &truth)?;
    j["dry_flicker_percent"] = r3(u.apart(&truth.group, WATER)).into();
    let more = json!({"path": p.name, "restless": u.by(&truth.group, &truth.names)});
    j.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let file = |n: &str| o.out.join(format!("{}{n}.png", p.name));
    let last = pics.last().context("no frames")?;
    last.save(&file(""))?;
    u.map(last).save(&file("_map"))?;
    truth.last.iter().try_for_each(|i| i.save(&file("_ref")))?;
    let strip = |t: &Truth, pics: &[Img], n: &str| {
        let mut v = t.crops.clone();
        v.extend(pics.iter().rev().take(SHOWN).rev().map(|i| i.cut(&o.crop)));
        if o.crop.is_empty() { Ok(()) } else { Img::sheet(&v, SHOWN as u32).save(&file(n)) }
    };
    strip(&truth, &pics, "_strip")?;
    j["reference_lod"] = r2(truth.lod).into();
    println!("{j}");
    let all = u.flicker();
    for c in causes {
        let own = if c.both { Some(self::truth(e, o, &ride, Some(c))?) } else { None };
        let truth = own.as_ref().unwrap_or(&truth);
        let (u, mut k, pics) = trial(e, o, &ride, Some(c), truth)?;
        strip(truth, &pics, &format!("_strip_{}", c.name))?;
        let dry = r3(u.apart(&truth.group, WATER));
        let more = json!({"path": p.name, "without": c.name, "meaning": c.text, "dry_flicker_percent": dry,
            "share_percent": ((1.0 - u.flicker() / all.max(1e-9)) * 100.0).round()});
        k.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        println!("{k}");
    }
    if !causes.is_empty() {
        // Zeiten und kleine Anteile gelten nur, wenn dieselbe Messung zweimal dasselbe ergibt
        let (u, mut k, _) = trial(e, o, &ride, None, &truth)?;
        let ms = |j: &Value| j["gpu_ms"].as_f64().unwrap_or_default();
        let apart = json!({"flicker_percent": r3(u.flicker() - all), "gpu_ms": r3(ms(&k) - ms(&j))});
        let more = json!({"path": p.name, "again": true, "changed_by": apart});
        k.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        println!("{k}");
    }
    Ok(j)
}

/// Eine Fahrt Bild für Bild. `f` bekommt die Nummer, unter 0 ist Vorlauf
fn drive(e: &mut Engine, r: &Ride, mut f: impl FnMut(&mut Engine, isize) -> Result<()>) -> Result<()> {
    let mut begin: Option<Begin> = None;
    if r.path.still {
        e.r.tests |= T_WIND;
    }
    tape::replay(e, &r.tape, r.from, |e, k| {
        let b = begin.get_or_insert_with(|| r.path.begin(e));
        {
            let mut w = e.game.world.borrow_mut();
            w.ui.items.clear();
            r.path.place(b, (k + LEAD as isize) as f32 / r.fps, &mut w.cam);
        }
        f(e, k)
    })
}
/// Als Einzelbild holt der Renderer Geometrie, die fehlte, erst nach dem Bild: denselben Augenblick zeichnen, bis nichts
/// mehr kommt
fn complete(e: &mut Engine) -> Result<()> {
    for _ in 0..12 {
        if !e.r.filled {
            break;
        }
        e.settle(&Eye::default(), 1, false)?;
    }
    Ok(())
}
/// Das Bild, wie es sein sollte: volle Auflösung, viele Durchgänge. Dazu, woher jeder Bildpunkt kam
fn truth(e: &mut Engine, o: &Opts, r: &Ride, c: Option<&Cause>) -> Result<Truth> {
    // Mit einem Durchgang geht es nur um Zeiten, dann darf im Vergleich etwas fehlen
    let mut lod = if o.passes > 1 { FINE } else { COARSE };
    loop {
        if let Some(t) = truth_at(e, o, r, c, lod)? {
            return Ok(t);
        }
        lod *= 1.35;
        ensure!(lod < COARSE, "The scene has too many clusters for a complete reference. Try a smaller --size");
    }
}
/// `None`: Es fehlte etwas, weil nicht alle Cluster in die Listen passten
fn truth_at(e: &mut Engine, o: &Opts, r: &Ride, c: Option<&Cause>, lod: f32) -> Result<Option<Truth>> {
    let old = Before::of(e);
    c.into_iter().for_each(|c| c.switch_off(e, lod));
    // Ohne Nachschärfen: Das gemittelte Bild ist so scharf, wie die Bildpunkte es erlauben
    (e.r.quality.scale, e.r.quality.sharpen) = (1.0, 0.0);
    // Jeder Augenblick für sich: Im Vergleichsbild wechselt nichts
    (e.r.quality.lod, e.r.quality.fade) = (lod, 0.0);
    (e.r.upscaling.name, e.r.reference) = (Method::Skald.id().into(), 2);
    let mut t = Truth { light: vec![], way: vec![], group: vec![], names: vec![], crops: vec![], last: None, lod };
    let mut full = false;
    let run = drive(e, r, |e, k| {
        if full {
            return Ok(());
        }
        // Das erste Bild weiß noch nicht, was verdeckt ist, und braucht viel mehr Platz als alle danach
        full = o.passes > 1 && e.r.stats.load > 1.0 && k + LEAD as isize >= 5;
        if k < -1 {
            return e.draw(None, &Eye::default()).map(drop);
        }
        e.draw(None, &Eye::default())?;
        if k >= 0 {
            t.way.push(e.r.movement()?);
        }
        complete(e)?;
        // Zusammen mit dem Bild davor eine gerade Zahl, siehe Renderer::average
        e.r.average();
        let i = e.settle(&Eye::default(), o.passes | 1, false)?;
        if k >= 0 {
            t.light.push(score::luma(&i));
            if !o.crop.is_empty() && k as usize + SHOWN >= o.frames {
                t.crops.push(i.cut(&o.crop));
            }
        }
        if k + 1 == o.frames as isize {
            t.last = Some(i);
            (t.group, t.names) = groups(e)?;
        }
        Ok(())
    });
    old.restore(e);
    run.map(|_| (!full).then_some(t))
}
/// Zu welchem Modell gehört jeder Bildpunkt? Nummer 0 ist der Himmel, 1 das Wasser
fn groups(e: &mut Engine) -> Result<(Vec<u16>, Vec<String>)> {
    let i = e.settle(&Eye::default(), 1, false)?;
    let s = crate::see::scan::Scan::of(e, i)?;
    let wet = e.r.water()?;
    let w = e.game.world.borrow();
    let mut names = vec!["sky".to_string(), "water".to_string()];
    let mut known = std::collections::HashMap::from([(0u32, 0u16)]);
    let mut of = |id: &u32| {
        *known.entry(*id).or_insert_with(|| {
            let n = w.get(*id).map_or("?", |e| &e.model).to_string();
            names.iter().position(|m| *m == n).unwrap_or_else(|| {
                names.push(n);
                names.len() - 1
            }) as u16
        })
    };
    let group = s.owner.iter().zip(wet).map(|(id, wet)| if wet { WATER } else { of(id) }).collect();
    Ok((group, names))
}
/// Dieselbe Fahrt, wie der Spieler sie sieht
fn trial(e: &mut Engine, o: &Opts, r: &Ride, c: Option<&Cause>, t: &Truth) -> Result<(Unrest, Value, Vec<Img>)> {
    let old = Before::of(e);
    e.r.reference = 1;
    c.into_iter().for_each(|c| c.switch_off(e, t.lod));
    let (mut u, mut pics, mut ms, mut load) = (Unrest::default(), vec![], 0.0, 0.0f32);
    let run = drive(e, r, |e, k| {
        e.draw(None, &Eye::default())?;
        if k < 0 {
            return Ok(());
        }
        load = load.max(e.r.stats.load);
        let i = e.capture()?;
        ms += e.gpu_ms() / o.frames as f32;
        u.add(&score::luma(&i), &t.light[k as usize], &t.way[k as usize], i.w as usize);
        if k as usize + SHOWN >= o.frames {
            pics.push(i);
        }
        Ok(())
    });
    old.restore(e);
    run?;
    let mut j = u.result();
    j["gpu_ms"] = r2(ms).into();
    j["lists_percent"] = (load * 100.0).round().into();
    Ok((u, j, pics))
}
