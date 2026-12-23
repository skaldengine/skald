//! Ein Lauf: ein Spiel, ein Testspieler, ein Aufpasser. Gleicher Same, gleicher Lauf.
use super::{
    cover::Cover,
    detect::Watch,
    finding::{Finding, Kind},
    plan::Plan,
    player::Player,
    sight::Sight,
    style::Style,
};
use crate::{engine::idle, tools::crew::Seat};
use skald_core::{assets::Assets, input::Replay, script::Game};
use std::{
    collections::BTreeMap,
    panic::{AssertUnwindSafe, catch_unwind},
    time::Instant,
};

/// Abstand der Samen, wenn ein Lauf neu beginnt
const AGAIN: u64 = 1_000_000;

pub struct Order<'a> {
    pub number: usize,
    pub seed: u64,
    pub style: Style,
    pub scene: &'a str,
    /// Sekunden Spielzeit
    pub time: f32,
    /// Luau vor dem ersten Bild und nach jedem Szenenwechsel, für `--vary`
    pub before: Option<String>,
    pub variant: String,
    pub past: &'a Cover,
}
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Won,
    /// Alle Ziele erreicht
    Goals,
    /// Zeit um
    Time,
    /// Wegen eines Befunds abgebrochen
    Broken,
    /// Das Spiel hat sich beendet
    Quit,
}
pub struct Run {
    pub number: usize,
    pub seed: u64,
    pub style: &'static str,
    pub device: &'static str,
    pub variant: String,
    pub outcome: Outcome,
    pub t: f32,
    pub found: Vec<Finding>,
    pub replay: Replay,
    pub cover: Cover,
    pub deaths: Vec<(String, glam::Vec3, f32)>,
    pub hurt: f32,
    pub healed: f32,
    /// So viel Leben hatte der Gegner im besten Versuch noch, 0 bis 1
    pub foe: Option<f32>,
    /// Ziel → Sekunde, in der es erreicht war
    pub goals: BTreeMap<String, f32>,
    /// Rechenzeit je Bild ohne Zeichnen, Millisekunden: Mitte, 99 %, längstes und wo das war
    pub cost: [f32; 3],
    pub slow: (String, f32),
    pub secs: f32,
}

/// Wer im Titelbild auf „Beenden“ gerät, fängt mit anderem Zufall noch einmal an: davon lernt niemand etwas
pub fn run(a: &Assets, plan: &Plan, o: &Order, seat: &mut Seat) -> Run {
    let mut seed = o.seed;
    loop {
        let r = attempt(a, plan, &Order { seed, before: o.before.clone(), variant: o.variant.clone(), ..*o }, seat);
        if r.outcome != Outcome::Quit || r.t > 60.0 || seed >= o.seed + AGAIN * 8 {
            return r;
        }
        seed += AGAIN;
    }
}
fn attempt(a: &Assets, plan: &Plan, o: &Order, seat: &mut Seat) -> Run {
    let begun = Instant::now();
    // Jeder mit eigenen Spielständen, sonst setzt einer das Spiel des anderen fort
    let mut a = a.clone();
    a.saves = Default::default();
    let a = &a;
    let mut p = Player::new(o.style, o.seed, a.desk.settings.actions.clone());
    let (mut s, mut watch, mut cover) = (Sight::new(), Watch::default(), Cover::after(o.past));
    let mut cost = vec![];
    let mut slow = (String::new(), 0.0, 0.0f32);
    let mut game = None;
    // Auch ein Absturz ist ein Ergebnis
    let end = catch_unwind(AssertUnwindSafe(|| {
        play(a, plan, o, &mut game, (&mut p, &mut s, &mut watch, &mut cover), &mut |ms, s| {
            seat.loaded();
            cost.push(ms);
            if ms > slow.2 {
                slow = (s.scene.clone(), s.t, ms);
            }
        })
    }));
    let mut fail = |kind, text: String| {
        // Die erste Zeile sagt, was los ist, und macht zwei gleiche Fehler vergleichbar
        let about = text.lines().next().unwrap_or("").to_string();
        let (scene, at, frame, t) = (s.scene.clone(), s.pos, s.frame, s.t);
        watch.found.push(Finding { kind, scene, at, hero: at, text, frame, show: frame, t, about });
        Outcome::Broken
    };
    let outcome = match end {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => fail(Kind::ScriptError, format!("{e:#}")),
        Err(e) => {
            let text = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()));
            fail(Kind::Crash, text.unwrap_or_else(|| "The engine stopped without a message".into()))
        }
    };
    cost.sort_by(f32::total_cmp);
    let at = |k: f32| cost.get(((cost.len() as f32 * k) as usize).min(cost.len().max(1) - 1)).copied().unwrap_or(0.0);
    let goals = p.aims.known.iter().filter_map(|(n, k)| Some((n.clone(), k.done?))).collect();
    Run {
        number: o.number,
        seed: o.seed,
        style: o.style.name,
        device: p.device(),
        variant: o.variant.clone(),
        outcome,
        t: s.t,
        found: watch.found,
        replay: game.map(|g: Game| g.replay).unwrap_or_default(),
        cover,
        deaths: watch.deaths,
        hurt: watch.hurt,
        healed: watch.healed,
        foe: s.worn.map(|w| (w[1] / w[0].max(1e-3)).clamp(0.0, 1.0)),
        goals,
        cost: [at(0.5), at(0.99), slow.2],
        slow: (slow.0, slow.1),
        secs: begun.elapsed().as_secs_f32(),
    }
}
type Parts<'a> = (&'a mut Player, &'a mut Sight, &'a mut Watch, &'a mut Cover);

fn play(
    a: &Assets,
    plan: &Plan,
    o: &Order,
    keep: &mut Option<Game>,
    (p, s, watch, cover): Parts,
    cost: &mut dyn FnMut(f32, &Sight),
) -> anyhow::Result<Outcome> {
    let dt = idle().dt;
    let g = keep.insert(Game::seeded(a, o.scene, Default::default(), o.seed)?);
    let (mut scene, mut varied) = (String::new(), false);
    while s.t < o.time {
        let new = g.world.borrow().scene_name.clone();
        if new != scene {
            // Jede Szene hat ihre eigenen Skripte und damit ihre eigenen Zahlen
            scene = new;
            varied = false;
        }
        if let Some(c) = o.before.as_ref().filter(|_| !varied || s.frame % 30 == 0) {
            // Nach dem Neustart einer Szene ist die Marke weg, dann gilt es von vorn. Nur was wirkt, wird aufgezeichnet
            varied = true;
            if g.script.ask(c)? == true {
                g.replay.evals.push((g.replay.frames.len(), c.clone()));
            }
        }
        s.look(&g.world.borrow(), plan, dt);
        s.read(&g.script, plan);
        if s.frame % 15 == 1 {
            p.aims.ask(&g.script, s, plan, &p.style);
        }
        let input = p.play(&g.world.borrow(), s, plan, cover, dt);
        cover.press(input.down, &g.replay.actions);
        g.world.borrow_mut().witness = Some(vec![]);
        let t = Instant::now();
        g.tick(a, input.clone(), [1920, 1080])?;
        cost(t.elapsed().as_secs_f32() * 1000.0, s);
        g.world.borrow_mut().audio.clear();
        let w = g.world.borrow();
        let died = watch.deaths.len();
        watch.frame(&w, s, &input, p, &plan.limits);
        if watch.deaths.len() > died {
            p.style.died();
        }
        for e in w.witness.iter().flatten() {
            // Wer ihn trifft, ist ein Gegner, auch wenn ihn niemand genannt hat
            if let skald_core::world::Event::Hit { entity, target, .. } = e
                && Some(*target) == s.hero
                && *entity != *target
            {
                p.fight.foes.insert(*entity);
            }
        }
        if s.hero.is_some() && s.frame % 6 == 0 {
            cover.note(&s.scene, s.pos);
        }
        if s.frame % 30 == 0 {
            watch.ways(s, p, plan);
            cover.tell(&w);
        }
        if watch.over {
            return Ok(Outcome::Broken);
        }
        if w.quit {
            return Ok(Outcome::Quit);
        }
        if s.won {
            return Ok(Outcome::Won);
        }
        let left = plan
            .goal
            .iter()
            .filter(|g| !g.optional)
            .any(|g| p.aims.known.get(&g.name).is_none_or(|k| k.done.is_none()));
        if !plan.goal.is_empty() && plan.won.is_none() && !left && p.style.curious < 0.5 {
            return Ok(Outcome::Goals);
        }
    }
    Ok(Outcome::Time)
}
