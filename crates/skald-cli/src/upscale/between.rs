//! Zwischenbilder prüfen: Jeder Schritt wird einmal wirklich gezeichnet. Danach wird nur jeder zweite gezeichnet und
//! der dazwischen errechnet. Verglichen wird das errechnete Bild mit dem gezeichneten desselben Augenblicks.
use super::{Opts, record, runs, score::Score, sheet, tape::replay, wait};
use crate::engine::{Engine, Eye, Img, measure};
use anyhow::{Context, Result};
use glam::Mat4;
use serde_json::{Value, json};
use skald_core::input::Replay;
use std::collections::{BTreeMap, HashMap};

pub fn run(e: &mut Engine, o: &Opts) -> Result<()> {
    let (m, mode) = runs(e, o)?.swap_remove(0);
    (e.r.upscaling.name, e.r.quality.scale, e.r.reference) = (m.id().into(), mode.1, 1);
    let (tape, from) = record(e, o)?;
    wait(e, m)?;
    let truth = truth(e, &tape, from)?;
    let (made, drawn, numbers) = made(e, &tape, from)?;
    // Auch gezeichnete Bilder gleichen sich nicht ganz, wenn dazwischen welche fehlen: der Maßstab für die errechneten
    let mut again = Score::default();
    drawn.iter().for_each(|(k, i)| again.add(i, &truth[*k], None));
    // Zu Bild k gehören das davor und das danach; genau die sieht der Spieler ohne Zwischenbilder
    let (mut s, mut old, mut mix) = (Score::default(), Score::default(), Score::default());
    let mut rows = [vec![], vec![], vec![]];
    let mut last: Option<usize> = None;
    let (mut keep, mut worst) = (None, (0.0, 0));
    for (k, i) in &made {
        let before = last.map(|l| (&made[&l], &truth[l]));
        s.add(i, &truth[*k], before);
        old.add(&truth[k - 1], &truth[*k], None);
        let half = blend(&truth[k - 1], &truth[k + 1]);
        mix.add(&half, &truth[*k], None);
        let mut one = Score::default();
        one.add(i, &truth[*k], None);
        let wrong = one.result()["wrong_percent"].as_f64().unwrap_or(0.0);
        if keep.is_none() || wrong > worst.0 {
            (worst, keep) = ((wrong, *k), Some([truth[*k].clone(), i.clone(), half.clone()]));
        }
        rows.iter_mut().zip([truth[*k].clone(), i.clone(), half]).for_each(|(r, i)| r.push(i));
        last = Some(*k);
    }
    let names = ["drawn", "generated", "both frames blended"];
    for (n, i) in ["drawn", "generated", "blended"].iter().zip(keep.context("no frame was generated")?) {
        i.save(&o.out.join(format!("{n}.png")))?;
    }
    let p = o.out.join("between.png");
    let rows = names.iter().zip(&rows).map(|(n, r)| (n.to_string(), sheet::pick(r, o))).collect();
    sheet::strip(e, rows)?.save(&p)?;
    println!(
        "{}",
        json!({"images": [p], "generated": s.result(), "previous_frame_again": old.result(),
        "both_blended": mix.result(), "drawn_every_second_time": again.result(), "worst_frame": worst.1, "worst_frame_wrong_percent": worst.0,
        "compared": made.len(), "upscaler": m.id(), "mode": mode.0, "cost": numbers})
    );
    Ok(())
}
fn blend(a: &Img, b: &Img) -> Img {
    Img { w: a.w, h: a.h, px: a.px.iter().zip(&b.px).map(|(a, b)| ((*a as u16 + *b as u16) / 2) as u8).collect() }
}
fn truth(e: &mut Engine, tape: &Replay, from: usize) -> Result<Vec<Img>> {
    let mut v = vec![];
    replay(e, tape, from, |e, k| {
        e.draw(None, &Eye::default())?;
        if k >= 0 {
            v.push(e.capture()?);
        }
        Ok(())
    })?;
    Ok(v)
}
type Pics = BTreeMap<usize, Img>;
/// Nur die geraden Schritte zeichnen. Rückgabe: errechnete Bilder zu den ungeraden, die gezeichneten, die Kosten
fn made(e: &mut Engine, tape: &Replay, from: usize) -> Result<(Pics, Pics, Value)> {
    e.r.upscaling.frames = 1;
    let (mut out, mut drawn, mut ms) = (Pics::new(), Pics::new(), 0.0);
    // Stand beim letzten gezeichneten Bild
    let (mut was, mut cut, mut dt) = (HashMap::<u32, Mat4>::new(), false, 0.0);
    let r = replay(e, tape, from, |e, k| {
        {
            let mut w = e.game.world.borrow_mut();
            (cut, dt) = (cut | w.cut, dt + w.dt);
            if k & 1 != 0 {
                let mut s = std::mem::take(&mut w.stamps);
                e.backlog.append(&mut s);
                return Ok(());
            }
            for x in &mut w.entities {
                x.prev = was.get(&x.id).copied().unwrap_or(x.prev);
            }
            (w.dt, w.cut) = (dt, cut);
        }
        e.draw(None, &Eye::default())?;
        was = e.game.world.borrow().entities.iter().map(|x| (x.id, x.xform())).collect();
        (cut, dt) = (false, 0.0);
        if k >= 2 {
            e.gpu.wait_submitted()?;
            if let Some((w, h, px)) = e.r.capture_between()? {
                out.insert(k as usize - 1, Img { w, h, px });
            }
            drawn.insert(k as usize, e.capture()?);
            ms += e.timings().iter().filter(|t| t.0 == "frame generation").map(|t| t.1).sum::<f32>();
        }
        Ok(())
    });
    let mb = e.gpu.memory_by_name().iter().filter(|x| x.0.starts_with("framegen")).map(|x| x.2).sum::<u64>() >> 20;
    e.r.upscaling.frames = 0;
    r?;
    let ms = measure::r2(ms / out.len().max(1) as f32);
    Ok((out, drawn, json!({"gpu_ms": ms, "extra_mb": mb})))
}
