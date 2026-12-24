//! `skald net relay`: der Vermittler, für alle, die einen eigenen kleinen Rechner im Netz haben.
use crate::signal;
use anyhow::{Context, Result, ensure};
use serde_json::json;
use skald_net::{
    line::Udp,
    relay::{Limits, PORT, Relay},
};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct Opts {
    pub port: u16,
    /// Räume zugleich
    pub rooms: usize,
    /// kB/s durch einen Raum und insgesamt
    pub room_rate: f64,
    pub rate: f64,
    pub local: bool,
    pub seconds: Option<f32>,
}
impl Default for Opts {
    fn default() -> Self {
        Self { port: PORT, rooms: 1000, room_rate: 1500.0, rate: 12_000.0, local: false, seconds: None }
    }
}
/// Öfter schreibt er nicht, wie viel los ist
const NEWS: Duration = Duration::from_secs(10);

pub fn run(o: &Opts) -> Result<()> {
    ensure!(o.rooms > 0 && o.room_rate > 0.0 && o.rate > 0.0, "--rooms, --room-rate and --rate have to be more than 0");
    signal::watch();
    let mut u = Udp::open(o.port, o.local)
        .with_context(|| format!("UDP port {} cannot be opened, another program uses it", o.port))?;
    println!("{}", json!({ "event": "open", "port": o.port }));
    let limits = Limits { rooms: o.rooms, room_rate: o.room_rate * 1000.0, rate: o.rate * 1000.0, ..Limits::default() };
    let (mut r, begin) = (Relay::new(limits), Instant::now());
    let (mut told, mut old, mut passed) = (begin, (0, 0), 0);
    while !signal::asked() && o.seconds.is_none_or(|s| begin.elapsed().as_secs_f32() < s) {
        r.pump(&mut u, begin.elapsed().as_micros() as u64 + 1);
        if told.elapsed() > NEWS {
            let (new, secs) = (r.count(), told.elapsed().as_secs_f64());
            if new != old || r.passed != passed {
                let kb = ((r.passed - passed) as f64 / secs / 100.0).round() / 10.0;
                // Weder Adressen noch Codes: Was hier steht, darf jeder lesen
                println!("{}", json!({ "rooms": new.0, "connections": new.1, "kb_per_second": kb }));
            }
            (told, old, passed) = (Instant::now(), new, r.passed);
        }
        // Ein Paket wartet hier höchstens so lange
        std::thread::sleep(Duration::from_millis(1));
    }
    signal::done();
    Ok(())
}
