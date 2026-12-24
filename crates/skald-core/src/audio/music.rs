//! `music`: Stücke aus `music/<name>.toml` abspielen. Der Mischer wechselt genau auf dem Schlag, hier werden nur die
//! Teile bereitgelegt.
use super::book::{Book, Music};
use crate::world::Tune;
use skald_sound::{
    Board, Library, gain,
    mixer::{self, Feed, Grid, Msg},
    synth,
};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Player {
    book: Arc<Book>,
    /// Name des Stücks, das läuft
    name: Option<String>,
    /// Diese Teile müssen noch bereitgelegt werden
    want: Vec<usize>,
    level: f32,
}
fn feeds(names: &[&str], board: &mut Board, lib: &mut Library, wait: bool, looped: bool) -> Option<Vec<Feed>> {
    let one = |n: &&str| {
        if let Some(k) = n.strip_prefix(synth::PREFIX) {
            return synth::make(k, 1, synth::START).map(Feed::Synth);
        }
        if lib.versions(n) == 0 {
            // Fehlt die Datei, spielen die übrigen Spuren trotzdem
            return synth::make("wind", 1, [0.0; 4]).map(Feed::Synth);
        }
        board.feed(&lib.get(n, 0, wait)?, looped, 0.0).ok()
    };
    names.iter().map(one).collect()
}
impl Player {
    pub fn renew(&mut self, b: &Arc<Book>, board: &mut Board) {
        self.book = b.clone();
        if self.name.as_ref().is_some_and(|n| !b.music.contains_key(n)) {
            self.stop(board, 1.0);
        }
    }
    fn piece(&self) -> Option<&Music> {
        self.book.music.get(self.name.as_ref()?)
    }
    pub fn used(&mut self, part: usize) {
        self.want.push(part);
    }
    pub fn stop(&mut self, board: &mut Board, fade: f32) {
        if self.name.take().is_some() {
            self.want.clear();
            board.send(Msg::Music(mixer::Tune::Stop(fade)));
        }
    }
    /// Aufhören, auch die Spannung beginnt wieder bei null
    pub fn rest(&mut self, board: &mut Board, fade: f32) {
        self.stop(board, fade);
        self.level = 0.0;
    }
    pub fn tell(&mut self, t: Tune, book: &Arc<Book>, board: &mut Board, lib: &mut Library, wait: bool) {
        let r = self.obey(t, book, board, lib, wait);
        if let Err(e) = r {
            log::warn!("Music: {e:#}");
        }
    }
    fn obey(&mut self, t: Tune, b: &Arc<Book>, board: &mut Board, lib: &mut Library, wait: bool) -> anyhow::Result<()> {
        use anyhow::{Context, bail};
        let none = "no music is playing, start it with music:play";
        match t {
            Tune::Play { name, .. } if self.name.as_ref() == Some(&name) => {}
            Tune::Play { name, fade, part } => {
                let Some(m) = b.music.get(&name) else {
                    let have: Vec<_> = b.music.keys().map(|s| s.as_str()).collect();
                    bail!("music/{name}.toml is missing. Available: {}", have.join(", "));
                };
                let first = m.index(part.as_ref().unwrap_or(&m.start))?;
                (self.book, self.name) = (b.clone(), Some(name));
                board.send(Msg::Music(mixer::Tune::Load(Box::new(m.score()), fade)));
                board.send(Msg::Music(mixer::Tune::Level(self.level)));
                board.send(Msg::Music(mixer::Tune::Go(first, Grid::Now, fade)));
                self.want = (0..m.part.len()).collect();
                self.want.swap(0, first);
            }
            Tune::Part { name, at, fade } => {
                let p = self.piece().context(none)?.index(&name)?;
                board.send(Msg::Music(mixer::Tune::Go(p, at, fade)));
            }
            Tune::Level(x) => {
                self.level = x.clamp(0.0, 1.0);
                board.send(Msg::Music(mixer::Tune::Level(self.level)));
            }
            Tune::Sting(n) => {
                let m = self.piece().context(none)?;
                let s = m.sting.get(&n).with_context(|| {
                    let have: Vec<_> = m.sting.keys().map(|s| s.as_str()).collect();
                    format!("there is no sting '{n}'. Available: {}", have.join(", "))
                })?;
                if let Some(mut f) = feeds(&[&s.sound], board, lib, wait, false) {
                    board.send(Msg::Music(mixer::Tune::Sting(Box::new(f.remove(0)), s.at, gain(s.volume))));
                }
            }
            Tune::Stop { fade } => self.stop(board, fade),
        }
        Ok(())
    }
    /// Teile bereitlegen, sobald ihre Dateien geladen sind
    pub fn run(&mut self, board: &mut Board, lib: &mut Library, wait: bool) {
        let mut todo = std::mem::take(&mut self.want);
        todo.retain(|p| {
            let Some(part) = self.piece().and_then(|m| m.part.values().nth(*p)) else { return false };
            let names: Vec<&str> = part.track.iter().map(|t| t.sound.as_str()).collect();
            let Some(f) = feeds(&names, board, lib, wait, false) else { return true };
            board.send(Msg::Music(mixer::Tune::Arm(*p, f)));
            false
        });
        self.want = todo;
    }
    /// Name des Stücks und des Teils mit dieser Nummer
    pub fn names(&self, part: usize) -> Option<(&str, &str)> {
        Some((self.name.as_deref()?, self.piece()?.part.keys().nth(part)?))
    }
    pub fn level(&self) -> f32 {
        self.level
    }
}
