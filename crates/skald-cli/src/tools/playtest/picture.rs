use super::{finding::Kind, plan::Plan, report::Item, sight::hero};
use crate::engine::{Engine, Eye};
use anyhow::Result;
use skald_core::files::Workspace;
use skald_core::{input::Replay, script::Game};
use std::path::Path;

const SETTLE: usize = 40;

pub fn take(root: &Workspace, game: &str, plan: &Plan, dir: &Path, items: &mut [Item], most: usize) -> Result<()> {
    if items.is_empty() || most == 0 {
        return Ok(());
    }
    let mut e = Engine::headless(root, game, None, [1280, 720], false)?;
    for i in items.iter_mut().take(most) {
        (e.a.saves, e.a.trials) = Default::default();
        let p = dir.join(&i.replay);
        let r = Replay::load(&p, &e.a.actions_in(&Replay::scene_in(&p)?)?)?;
        let last = i.finding.frame;
        let Ok(g) = Game::play(&e.a, &r, last.saturating_sub(1)) else {
            i.reproduced = Some(false);
            continue;
        };
        i.reproduced = Some(if i.finding.kind == Kind::ScriptError {
            Game::play(&e.a, &r, last).is_err()
        } else {
            let w = g.world.borrow();
            hero(&w, plan).and_then(|h| w.get(h)).is_none_or(|e| e.pos.distance(i.finding.hero) < 0.5)
        });
        let show = i.finding.show;
        e.replace(if show < last { Game::play(&e.a, &r, show)? } else { g })?;
        for _ in 0..SETTLE {
            e.draw(None, &Eye::default())?;
        }
        let name = format!("{}.png", i.id);
        e.capture()?.save(&dir.join(&name))?;
        i.picture = Some(name);
    }
    Ok(())
}
