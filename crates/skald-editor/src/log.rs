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
    pub times: u32,
    pub who: Origin,
}
const MOST: usize = 5000;

#[derive(Default)]
pub struct Log {
    pub lines: VecDeque<Line>,
    pub count: u64,
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
    pub failed: bool,
}
static INBOX: OnceLock<Mutex<Vec<Line>>> = OnceLock::new();

pub fn post(level: Level, text: String) {
    post_as(Origin::of(&text), level, text);
}
pub fn post_as(who: Origin, level: Level, text: String) {
    if let Some(i) = INBOX.get()
        && let Ok(mut i) = i.lock()
    {
        i.push(Line { level, text, at: SystemTime::now(), times: 1, who });
    } else {
        return;
    }
    crate::wake::draw();
}

impl Log {
    pub fn listen() {
        INBOX.get_or_init(Default::default);
    }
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
    pub fn forget_scripts(&mut self) {
        self.pump();
        self.lines.retain(|l| l.who != Origin::Script);
        let of = |level| self.lines.iter().filter(|l| l.level == level).map(|l| l.times as usize).sum();
        (self.errors, self.warnings, self.infos) = (of(Level::Error), of(Level::Warn), of(Level::Info));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_game_begins_without_the_messages_of_scripts() {
        let mut log = Log::default();
        for (level, text) in [
            (Level::Error, "[script] coin: a nil value"),
            (Level::Error, "The model 'rock' is missing"),
            (Level::Error, "The model 'rock' is missing"),
            (Level::Info, "[script] hello"),
        ] {
            log.push(Line { level, text: text.into(), at: SystemTime::now(), times: 1, who: Origin::of(text) });
        }
        assert_eq!((log.errors, log.infos, log.lines.len()), (3, 1, 3));
        log.forget_scripts();
        assert_eq!((log.errors, log.infos, log.lines.len()), (2, 0, 1));
    }
}
