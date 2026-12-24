//! Zahlen zur Verbindung, für `net.stats()`, `skald net stats` und Berichte.
use super::{Net, Role, roll::Way};
use skald_net::{
    conn::{Conn, Tally},
    share::Value,
};

impl Net {
    /// Zahlen zur Verbindung: Ping ms, Verlust, kB/s hinein und hinaus, Berichtigungen, gezeigte Verspätung ms
    pub fn stats(&mut self) -> Vec<(&'static str, f64)> {
        let secs = self.now.max(1) as f64 / 1e6;
        let most = self.players.len();
        let mut all = vec![];
        if let Some((direct, relayed)) = self.room().map(|r| r.ways()) {
            all.extend([("direct", direct as f64), ("relayed", relayed as f64)]);
        }
        if let Some(l) = &self.lasting {
            // Auf dem Thread, der schreibt. Das Spiel wartet darauf nicht
            all.push(("save_ms", l.took() * 1e3));
        }
        let sums = |all: &mut Vec<_>, c: &Conn| {
            all.extend([("ping", c.rtt() as f64 / 1e3), ("loss", c.pace.loss)]);
            all.extend([("sent_kb", c.tally.sent_bytes as f64 / 1e3), ("got_kb", c.tally.got_bytes as f64 / 1e3)]);
        };
        match &mut self.role {
            Role::Alone => {}
            Role::Serve(s) => {
                let mut sum = [0.0; 3];
                for k in 0..s.seats.len() {
                    let Some(c) = s.door.conn(k) else { continue };
                    sum[0] += c.tally.sent_bytes as f64;
                    sum[1] += c.tally.got_bytes as f64;
                    sum[2] += c.pace.loss;
                }
                let on = s.seats.iter().filter(|s| s.ready).count();
                all.extend([("clients", on as f64), ("sent_kb", sum[0] / 1e3), ("got_kb", sum[1] / 1e3)]);
                all.extend([("loss", sum[2] / on.max(1) as f64), ("things", self.stage.live.len() as f64)]);
                all.push(("refused", s.refused as f64));
                let steps = s.cost.steps.max(1) as f64;
                all.extend([("sight_ms", s.cost.sight / steps * 1e3), ("send_ms", s.cost.send / steps * 1e3)]);
                all.push(("rays_per_step", s.veil.rays.iter().sum::<u64>() as f64 / steps));
            }
            Role::Follow(f) => {
                let (fixes, off, delay) = (f.own.fixes, f.own.off, f.clock.delay);
                if let Some(c) = f.door.conn() {
                    sums(&mut all, c);
                }
                all.extend([("corrections", fixes as f64), ("corrected_m", off as f64), ("delay", delay / 1e3)]);
                all.push(("things", self.stage.live.len() as f64));
            }
            Role::Roll(r) => {
                match &mut r.way {
                    Way::Alone => {}
                    Way::Host(d) => {
                        let on: Vec<_> = (0..most).filter_map(|k| d.conn(k).map(|c| c.tally)).collect();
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
    /// Auf dem Server, was ihn der auf diesem Platz kostet und was er von ihm abweisen musste. Leer für alle, die an
    /// keiner Leitung sitzen
    pub fn stats_of(&mut self, k: usize) -> Vec<(&'static str, f64)> {
        let Role::Serve(s) = &mut self.role else { return vec![] };
        let (Some(c), Some(seat)) = (s.door.conn(k), s.seats.get(k)) else { return vec![] };
        let steps = s.cost.steps.max(1) as f64;
        vec![
            ("ping", c.rtt() as f64 / 1e3),
            ("loss", c.pace.loss),
            ("sent_kb", c.tally.sent_bytes as f64 / 1e3),
            ("got_kb", c.tally.got_bytes as f64 / 1e3),
            // Wie weit er gewöhnlich zurück ist, ms
            ("lag", seat.lag.unwrap_or(0.0) * 1e3),
            ("rays_per_step", s.veil.rays.get(k).copied().unwrap_or(0) as f64 / steps),
            // Dinge, für die beim letzten Mal kein Platz war
            ("waiting", seat.view.as_ref().map_or(0, |v| v.starved) as f64),
            // Eingaben, für die keine Zeit vergangen war, und Nachrichten, die zu schnell kamen
            ("denied", seat.queue.denied as f64),
            ("refused", seat.refused as f64),
        ]
    }
    /// Die gemeinsamen Werte in einer Zeile, für Meldungen
    pub fn shared(&self) -> String {
        let word = |v: &Value| match v {
            Value::None => "none".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => format!("{n}"),
            Value::Text(t) => t.clone(),
            v => format!("{v:?}"),
        };
        let all = self.rules.state().fields[1..].iter().zip(&self.stage.state);
        all.map(|(f, v)| format!("{} = {}", f.name, word(v))).collect::<Vec<_>>().join(", ")
    }
}
