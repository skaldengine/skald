//! Meldungen für die Konsole. Dieselben Zeilen, die auch im Terminal stehen, dazu die des Editors.
use std::{
    collections::VecDeque,
    sync::{Mutex, OnceLock},
    time::SystemTime,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Level {
    Error,
    Warn,
    Info,
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Origin {
    Skald,
    Script,
    You,
    Agent(String),
}
impl Origin {
    pub fn of(text: &str) -> Self {
        let script = text.starts_with("[script]") || text.contains(".luau:");
        if script { Self::Script } else { Self::Skald }
    }
    pub fn title(&self) -> &str {
        match self {
            Self::Skald => "Skald",
            Self::Script => "Scripts",
            Self::You => "You",
            Self::Agent(name) => name,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Line {
    pub level: Level,
    pub text: String,
    pub at: SystemTime,
    /// So oft kam dieselbe Zeile hintereinander
    pub times: u32,
    pub who: Origin,
}
/// Mehr Zeilen merkt sich die Konsole nicht
const MOST: usize = 5000;

#[derive(Default)]
pub struct Log {
    pub lines: VecDeque<Line>,
    /// Zählt jede neue Zeile
    pub count: u64,
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
    pub failed: bool,
}
static INBOX: OnceLock<Mutex<Vec<Line>>> = OnceLock::new();

/// Eine Zeile von irgendeinem Thread
pub fn post(level: Level, text: String) {
    post_as(Origin::of(&text), level, text);
}
pub fn post_as(who: Origin, level: Level, text: String) {
    if let Some(i) = INBOX.get()
        && let Ok(mut i) = i.lock()
    {
        i.push(Line { level, text, at: SystemTime::now(), times: 1, who });
    }
}

impl Log {
    /// Ab jetzt mitschreiben
    pub fn listen() {
        INBOX.get_or_init(Default::default);
    }
    /// Einmal je Bild
    pub fn pump(&mut self) {
        let Some(i) = INBOX.get() else { return };
        let new = i.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
        new.into_iter().for_each(|l| self.push(l));
    }
    pub fn push(&mut self, l: Line) {
        self.count += 1;
        match l.level {
            Level::Error => {
                self.errors += 1;
                self.failed |= l.who != Origin::You;
            }
            Level::Warn => self.warnings += 1,
            Level::Info => self.infos += 1,
        }
        if let Some(b) = self.lines.back_mut()
            && (b.level, &b.text, &b.who) == (l.level, &l.text, &l.who)
        {
            b.times += 1;
            b.at = l.at;
            return;
        }
        if self.lines.len() >= MOST {
            self.lines.pop_front();
        }
        self.lines.push_back(l);
    }
    pub fn clear(&mut self) {
        self.lines.clear();
        (self.errors, self.warnings, self.infos) = (0, 0, 0);
    }
}
impl From<log::Level> for Level {
    fn from(l: log::Level) -> Self {
        match l {
            log::Level::Error => Level::Error,
            log::Level::Warn => Level::Warn,
            _ => Level::Info,
        }
    }
}
