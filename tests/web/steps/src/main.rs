use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game};
use std::{path::Path, time::Instant};

const SETTLE: usize = 60;

fn make(home: &Path, kinds: &[String]) -> Result<()> {
    for k in kinds {
        skald_start::create(&home.join("cache/web/games").join(k), k, skald_start::kind(k)?)?;
    }
    Ok(())
}

fn play(home: &Path, kind: &str, bot: &str, most: usize) -> Result<Value> {
    let begun = Instant::now();
    let (root, name) = Workspace::of(home, &home.join("cache/web/games").join(kind));
    let mut a = Assets::open(&root, &name)?;
    let m = a.all_models()?;
    a.ready(&m)?;
    a.load_infos(&m)?;
    a.saves = Default::default();
    let mut g = Game::new(&a, "start", Default::default())?;
    let load = begun.elapsed().as_secs_f64() * 1000.0;
    g.set_bot(&a, Some(bot))?;
    let (mut all, mut settle, mut scene, mut said) = (vec![], SETTLE, String::new(), Value::Null);
    while all.len() < most {
        let now = g.world.borrow().scene_name.clone();
        if now != scene {
            (scene, settle) = (now, SETTLE);
        }
        let t = Instant::now();
        g.tick(&a, Input { dt: 1.0 / 60.0, ..Default::default() }, [1920, 1080])?;
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if settle > 0 {
            settle -= 1;
        } else {
            all.push(ms);
        }
        let mut w = g.world.borrow_mut();
        w.audio.clear();
        if let Some(r) = w.store.get("_test") {
            said = r.clone();
            break;
        }
    }
    ensure!(all.len() > 200, "only {} steps, this says nothing: {said}", all.len());
    let sum: f64 = all.iter().sum();
    all.sort_by(f64::total_cmp);
    let at = |part: f64| all[((all.len() - 1) as f64 * part) as usize];
    Ok(json!({ "kind": kind, "bot": bot, "steps": all.len(), "said": said, "hands": skald_work::hands(),
        "load": load, "mean": sum / all.len() as f64, "p50": at(0.5), "p95": at(0.95), "p99": at(0.99), "worst": at(1.0) }))
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let home = std::env::current_dir()?;
    match args.first().map(String::as_str) {
        Some("make") => make(&home, &args[1..]),
        Some("play") => {
            let [_, kind, bot, most] = &args[..] else { anyhow::bail!("play KIND BOT STEPS") };
            println!("{}", play(&home, kind, bot, most.parse().context("STEPS is a number")?)?);
            Ok(())
        }
        _ => anyhow::bail!("make KIND … or play KIND BOT STEPS"),
    }
}
