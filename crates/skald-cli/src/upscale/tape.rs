//! Dieselbe bewegte Szene mehrmals: einmal aufzeichnen, dann beliebig oft Bild für Bild abspielen.
use crate::engine::Engine;
use anyhow::Result;
use skald_core::{
    input::{Input, Replay},
    script::Game,
};

/// Bilder, die ungemessen vorweglaufen, damit jeder Verlauf voll ist
pub const LEAD: usize = 30;

/// Was in der Szene geschieht
pub struct Act<'a> {
    pub bot: Option<&'a str>,
    pub eval: &'a [String],
    pub fps: f32,
}
/// Einmal durchspielen und die Eingaben festhalten, bis `from` und danach noch `more` Bilder
pub fn record(e: &mut Engine, a: &Act, from: usize, more: usize) -> Result<Replay> {
    if let Some(b) = a.bot {
        e.game.set_bot(&e.a, Some(b))?;
    }
    for l in a.eval {
        e.game.eval(l)?;
    }
    for _ in 0..from + LEAD + more {
        e.game.tick(&e.a, Input { dt: 1.0 / a.fps, ..Default::default() }, e.size)?;
        e.game.world.borrow_mut().audio.clear();
    }
    // Die Aufnahme kennt nur die Einstellungen vom Anfang der Szene, --set kam danach
    let settings = e.game.world.borrow().desk.settings.saved.clone();
    Ok(Replay { settings, ..e.game.replay.clone() })
}
/// Zurück an den Anfang, dann jedes Bild weiterrechnen und `f` überlassen. Bildnummern unter 0 sind Vorlauf
pub fn replay(
    e: &mut Engine,
    tape: &Replay,
    from: usize,
    mut f: impl FnMut(&mut Engine, isize) -> Result<()>,
) -> Result<()> {
    let g = Game::play(&e.a, tape, from)?;
    e.replace(g)?;
    e.r.restart();
    for (k, i) in tape.frames[from..].iter().enumerate() {
        let mut i = i.clone();
        // Ein Skript soll in jedem Durchlauf dasselbe erfahren. Was die Karte in diesem antwortet, zählt deshalb nicht
        i.cells.get_or_insert_with(Default::default);
        e.tick(i)?;
        e.game.world.borrow_mut().cut |= k == 0;
        f(e, k as isize - LEAD as isize)?;
    }
    Ok(())
}
