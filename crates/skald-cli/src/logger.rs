//! Meldungen der Engine mit der Zeit seit dem Start auf die Fehlerausgabe schreiben. Die letzten bleiben im Speicher,
//! damit ein Absturzbericht sie zeigen kann.
use log::{Level, LevelFilter, Metadata, Record};
use std::{collections::VecDeque, sync::Mutex, time::Instant};

/// So viele Zeilen bleiben
const KEEP: usize = 200;
static LAST: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

struct Log(Instant);
impl log::Log for Log {
    fn enabled(&self, m: &Metadata) -> bool {
        m.level() <= Level::Info
    }
    fn log(&self, r: &Record) {
        if self.enabled(r.metadata()) && r.target().starts_with("skald") {
            let mark = if r.level() < Level::Info { "! " } else { "" };
            #[cfg(feature = "dev")]
            skald_editor::log::post(r.level().into(), r.args().to_string());
            let line = format!("[{:6.2}] {mark}{}", self.0.elapsed().as_secs_f32(), r.args());
            eprintln!("{line}");
            if let Ok(mut l) = LAST.lock() {
                if l.len() == KEEP {
                    l.pop_front();
                }
                l.push_back(line);
            }
        }
    }
    fn flush(&self) {}
}
pub fn start() {
    log::set_boxed_logger(Box::new(Log(Instant::now()))).ok();
    log::set_max_level(LevelFilter::Info);
}
/// Die letzten Meldungen. Wartet nicht: Der Absturz kann mitten in einer Meldung geschehen sein
pub fn last() -> String {
    LAST.try_lock().map(|l| l.iter().map(|l| format!("{l}\n")).collect()).unwrap_or_default()
}
