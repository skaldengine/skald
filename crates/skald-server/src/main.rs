//! `skald-server`: das Spiel neben diesem Programm für andere offen halten. Es braucht weder Bildschirm noch Grafikkarte
//! noch Tongerät, und unter Linux keine Pakete außer denen, die jedes System hat.
use anyhow::Result;
use skald_server::{
    MARK, finished, list, open_finished, relay, run,
    words::{Asked, parse},
};
use std::process::ExitCode;

struct Log;
impl log::Log for Log {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) && r.target().starts_with("skald") {
            // Die Zeit schreibt dazu, wer die Ausgabe sammelt
            eprintln!("{}{}", if r.level() < log::Level::Info { "! " } else { "" }, r.args());
        }
    }
    fn flush(&self) {}
}
fn main() -> ExitCode {
    log::set_boxed_logger(Box::new(Log)).ok();
    log::set_max_level(log::LevelFilter::Info);
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e:#}");
            ExitCode::FAILURE
        }
    }
}
fn start() -> Result<()> {
    let mut words = std::env::args_os().map(|a| a.to_string_lossy().into_owned());
    let name = words.next().unwrap_or_default();
    match parse(&name, words).map_err(anyhow::Error::msg)? {
        Asked::Help(t) => print!("{t}"),
        Asked::Version => println!("{MARK}"),
        Asked::Relay(o) => relay(&o)?,
        Asked::List(o) => list(&o)?,
        Asked::Host(o) => {
            let root = open_finished()?;
            let game = finished().map(|m| m.game.clone()).unwrap_or_default();
            run(&root, &game, &o)?;
        }
    }
    Ok(())
}
