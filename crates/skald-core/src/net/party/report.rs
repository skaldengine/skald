//! Was über eine Runde zu sagen ist, für Menschen und Agenten.
use super::Party;
use crate::net::Role;
use serde_json::{Value, json};
use skald_net::line::SEC;
use std::collections::BTreeMap;

impl Party {
    /// Zahlen für Menschen und Agenten
    pub fn report(&mut self) -> Value {
        let secs = (self.now - SEC) as f64 / SEC as f64;
        let round = |v: f64| (v * 1000.0).round() / 1000.0;
        let mut players = vec![];
        // Was der Server über jeden sagt. Bei `rollback` und nach seinem Ende nichts
        let of = |k: usize| -> BTreeMap<_, _> {
            let n = self.host.game.net.as_ref();
            n.map(|n| n.borrow_mut().stats_of(k).into_iter().collect()).unwrap_or_default()
        };
        for (k, g) in self.guests.iter().enumerate() {
            let Some(n) = &g.game.net else { continue };
            let s: BTreeMap<_, _> = n.borrow_mut().stats().into_iter().collect();
            let get = |k: &str| s.get(k).copied().unwrap_or(0.0);
            if let Role::Roll(r) = &n.borrow().role {
                players.push(json!({
                    "player": k + 1,
                    "frames_per_second": SEC / g.frame,
                    "ping_ms": get("ping").round(),
                    "received_kb_per_s": round(get("got_kb") / secs),
                    "sent_kb_per_s": round(get("sent_kb") / secs),
                    "steps": get("steps"),
                    "steps_computed_again": get("computed_again"),
                    "desyncs": get("desyncs"),
                    "last_desync": r.fault,
                    "bot": g.word,
                }));
                continue;
            }
            let there = of(k);
            let there = |k: &str| there.get(k).copied().unwrap_or(0.0);
            players.push(json!({
                "player": k + 1,
                "frames_per_second": SEC / g.frame,
                "ping_ms": get("ping").round(),
                "shown_delay_ms": get("delay").round(),
                "received_kb_per_s": round(get("got_kb") / secs),
                "sent_kb_per_s": round(get("sent_kb") / secs),
                "corrections": get("corrections"),
                "corrected_m": round(get("corrected_m")),
                "rays_per_step": round(there("rays_per_step")),
                "refused_inputs": there("denied"),
                "refused_messages": there("refused"),
                "bot": g.word,
                "others_off_m": { "mean": round(g.off.0 / g.off.1.max(1) as f64), "worst": round(g.off.2 as f64) },
            }));
        }
        let mut kinds: BTreeMap<String, [u64; 2]> = BTreeMap::new();
        let mut parts = BTreeMap::new();
        if let Some(n) = &self.host.game.net {
            let mut n = n.borrow_mut();
            parts.extend(n.stats().into_iter().filter(|s| ["sight_ms", "send_ms"].contains(&s.0)));
            let mut names: Vec<_> = n.rules.plans.iter().map(|p| p.name.clone()).collect();
            names.push("overhead".into());
            for v in n.role.serve().iter().flat_map(|s| &s.seats).filter_map(|s| s.view.as_ref()) {
                for (t, name) in v.tally.iter().zip(&names) {
                    let k = kinds.entry(name.clone()).or_default();
                    (k[0], k[1]) = (k[0] + t.bits, k[1] + t.updates);
                }
            }
        }
        let per = 1.0 / secs / self.guests.len().max(1) as f64;
        let kinds: BTreeMap<_, _> = kinds
            .into_iter()
            .filter(|k| k.1[0] > 0)
            .map(|(n, [bits, updates])| {
                let each = json!({
                    "bytes_per_s": (bits as f64 / 8.0 * per).round(),
                    "updates_per_s": (updates as f64 * per).round(),
                });
                (n, each)
            })
            .collect();
        let (sent, lost) = self.air.count();
        json!({
            "seconds": round(secs),
            "players": players,
            "state_per_player": kinds,
            "packets": { "sent": sent, "lost": lost },
            "server_step_ms": {
                "mean": round(self.work.1 / self.work.2.max(1) as f64 * 1000.0),
                "slowest": round(self.work.0 * 1000.0),
                "of_it_sight": round(parts.get("sight_ms").copied().unwrap_or(0.0)),
                "of_it_send": round(parts.get("send_ms").copied().unwrap_or(0.0)),
            },
        })
    }
}
