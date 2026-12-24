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

/// So schnell geht ein Stück, dessen Datei sich geändert hat, in seine neue Fassung über (s)
const CHANGED: f32 = 0.5;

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
    // Erst öffnen, wenn alle da sind. Sonst begänne das Entpacken der ersten in jedem Bild von vorn
    let mut late = false;
    for n in names.iter().filter(|n| !n.starts_with(synth::PREFIX)) {
        late |= lib.versions(n) > 0 && lib.get(n, 0, wait).is_none() && !lib.is_broken(n, 0);
    }
    if late {
        return None;
    }
    let one = |n: &&str| {
        let f = match n.strip_prefix(synth::PREFIX) {
            Some(k) => synth::make(k, 1, synth::START).map(Feed::Synth),
            None => lib.get(n, 0, wait).and_then(|s| {
                let r = board.feed(&s, looped, 0.0);
                r.inspect_err(|e| log::warn!("Music: the track '{n}' stays silent: {e:#}")).ok()
            }),
        };
        // Fehlt die Datei oder ist sie kaputt, spielen die übrigen Spuren trotzdem
        f.or_else(|| synth::make("wind", 1, [0.0; 4]).map(Feed::Synth))
    };
    names.iter().map(one).collect()
}
impl Player {
    pub fn renew(&mut self, b: &Arc<Book>, board: &mut Board) {
        let old = std::mem::replace(&mut self.book, b.clone());
        let Some(name) = &self.name else { return };
        let was = old.music.get(name);
        let Some(m) = b.music.get(name) else { return self.stop(board, 1.0) };
        if was.is_some_and(|w| format!("{w:?}") == format!("{m:?}")) {
            return;
        }
        // Im Mischer liegen noch die alten Teile, und unter ihren Nummern stehen jetzt vielleicht andere
        let part = board.report().music.and_then(|p| was?.part.keys().nth(p.0));
        let first = part.and_then(|p| m.index(p).ok()).or_else(|| m.index(&m.start).ok());
        self.begin(m, first.unwrap_or(0), CHANGED, board);
    }
    fn begin(&mut self, m: &Music, first: usize, fade: f32, board: &mut Board) {
        board.send(Msg::Music(mixer::Tune::Load(Box::new(m.score()), fade)));
        board.send(Msg::Music(mixer::Tune::Level(self.level)));
        board.send(Msg::Music(mixer::Tune::Go(first, Grid::Now, fade)));
        self.want = (0..m.part.len()).collect();
        self.want.swap(0, first);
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
                self.begin(m, first, fade, board);
            }
            Tune::Part { name, at, fade } => {
                let p = self.piece().context(none)?.index(&name)?;
                board.send(Msg::Music(mixer::Tune::Go(p, at, fade)));
            }
            Tune::Level(x) => {
                anyhow::ensure!(x.is_finite(), "music:intensity did not get a number");
                self.level = x.clamp(0.0, 1.0);
                board.send(Msg::Music(mixer::Tune::Level(self.level)));
            }
            Tune::Sting(n) => {
                let m = self.piece().context(none)?;
                let s = m.sting.get(&n).with_context(|| {
                    let have: Vec<_> = m.sting.keys().map(|s| s.as_str()).collect();
                    format!("there is no sting '{n}'. Available: {}", have.join(", "))
                })?;
                // Stille an seiner Stelle hielte einen der acht Plätze für immer besetzt
                let there = s.sound.starts_with(synth::PREFIX) || lib.get(&s.sound, 0, wait).is_some();
                anyhow::ensure!(there, "'{}' is missing, broken or still loading, no sting '{n}'", s.sound);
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

#[cfg(test)]
mod tests {
    use super::*;
    use skald_sound::{
        Target,
        mixer::{Back, Speakers},
    };
    fn book(parts: &[&str]) -> Arc<Book> {
        let one = |n: &&str| format!("[part.{n}]\nbars = 1\n[[part.{n}.track]]\nsound = \"synth:wind\"\n");
        let text: String = parts.iter().map(one).collect();
        let m: Music = toml::from_str(&format!("bpm = 240\nstart = \"calm\"\n{text}")).unwrap();
        Arc::new(Book { music: [("song".to_string(), m)].into(), ..Default::default() })
    }
    /// Welcher Teil läuft nach so vielen Zehntelsekunden?
    fn hear(p: &mut Player, board: &mut Board, lib: &mut Library, tenths: usize) -> Option<String> {
        for _ in 0..tenths {
            while let Some(b) = board.back() {
                if let Back::Used(k) = b {
                    p.used(k);
                }
            }
            p.run(board, lib, true);
            board.record(4800);
        }
        Some(p.names(board.report().music?.0)?.1.into())
    }
    #[test]
    fn a_changed_piece_goes_on_in_the_part_that_was_playing() {
        let mut board = Board::open(Target::Tape(Speakers::Stereo)).unwrap();
        let mut lib = Library::new(|p| crate::files::read(p));
        let mut p = Player::default();
        let go = Tune::Play { name: "song".into(), fade: 0.0, part: Some("fight".into()) };
        p.tell(go, &book(&["calm", "fight"]), &mut board, &mut lib, true);
        assert_eq!(hear(&mut p, &mut board, &mut lib, 5).as_deref(), Some("fight"));
        p.renew(&book(&["calm", "fight"]), &mut board);
        assert!(p.want.is_empty(), "nothing in it is different, but it begins again");
        // Jetzt ist der Kampf der dritte Teil statt der zweite
        p.renew(&book(&["boss", "calm", "fight"]), &mut board);
        for _ in 0..3 {
            assert_eq!(hear(&mut p, &mut board, &mut lib, 9).as_deref(), Some("fight"));
        }
        p.renew(&book(&["boss", "calm"]), &mut board);
        assert_eq!(hear(&mut p, &mut board, &mut lib, 5).as_deref(), Some("calm"));
    }
}
