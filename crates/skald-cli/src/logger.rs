//! Meldungen der Engine mit der Zeit seit dem Start auf die Fehlerausgabe schreiben.
use log::{Level, LevelFilter, Metadata, Record};
use std::time::Instant;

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
            eprintln!("[{:6.2}] {mark}{}", self.0.elapsed().as_secs_f32(), r.args());
        }
    }
    fn flush(&self) {}
}
pub fn start() {
    log::set_boxed_logger(Box::new(Log(Instant::now()))).ok();
    log::set_max_level(LevelFilter::Info);
}
