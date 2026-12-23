//! Zahlen zur Verbindung, für `net.stats()`, `skald net stats` und Berichte.
use super::{Net, Role, roll::Way};
use skald_net::conn::{Conn, Tally};

impl Net {
    /// Zahlen zur Verbindung: Ping ms, Verlust, kB/s hinein und hinaus, Berichtigungen, gezeigte Verspätung ms
    pub fn stats(&mut self) -> Vec<(&'static str, f64)> {
        let secs = self.now.max(1) as f64 / 1e6;
        let most = self.players.len();
        let mut all = vec![];
        let sums = |all: &mut Vec<_>, c: &Conn| {
            all.extend([("ping", c.rtt() as f64 / 1e3), ("loss", c.pace.loss)]);
            all.extend([("sent_kb", c.tally.sent_bytes as f64 / 1e3), ("got_kb", c.tally.got_bytes as f64 / 1e3)]);
        };
        match &mut self.role {
            Role::Alone => {}
            Role::Serve(s) => {
                let n = s.seats.len();
                let sum = (0..n).filter_map(|k| s.door.conn(k)).fold([0.0; 3], |a, c| {
                    [a[0] + c.tally.sent_bytes as f64, a[1] + c.tally.got_bytes as f64, a[2] + c.pace.loss]
                });
                let on = s.seats.iter().filter(|s| s.ready).count();
                all.extend([("clients", on as f64), ("sent_kb", sum[0] / 1e3), ("got_kb", sum[1] / 1e3)]);
                all.extend([("loss", sum[2] / on.max(1) as f64), ("things", self.stage.live.len() as f64)]);
                all.push(("refused", s.refused as f64));
            }
            Role::Follow(f) => {
                let (fixes, off, delay) = (f.own.fixes, f.own.off, f.clock.delay);
                f.door.conn().map_or((), |c| sums(&mut all, c));
                all.extend([("corrections", fixes as f64), ("corrected_m", off as f64), ("delay", delay / 1e3)]);
                all.push(("things", self.stage.live.len() as f64));
            }
            Role::Roll(r) => {
                match &mut r.way {
                    Way::Alone => {}
                    Way::Host(d) => {
                        let on: Vec<_> = (0..most).filter_map(|k| d.conn(k)).map(|c| c.tally.clone()).collect();
                        let sum = |f: fn(&Tally) -> u64| on.iter().map(f).sum::<u64>() as f64 / 1e3;
                        all.extend([("clients", on.len() as f64), ("sent_kb", sum(|t| t.sent_bytes))]);
                        all.push(("got_kb", sum(|t| t.got_bytes)));
                    }
                    Way::Guest(d) => d.conn().map_or((), |c| sums(&mut all, c)),
                }
                all.extend([("steps", r.roll.tick as f64), ("computed_again", r.again as f64)]);
                all.extend([("late_inputs", r.roll.late as f64), ("desyncs", r.desyncs as f64)]);
            }
        }
        all.push(("seconds", secs));
        all
    }
}
