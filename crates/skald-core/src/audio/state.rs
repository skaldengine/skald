//! Was gerade zu hören ist, für `skald sound` und zum Nachsehen.
use super::{Audio, item::Place};
use crate::world::World;
use serde_json::{Value, json};

fn round(x: f32) -> f32 {
    (x * 100.0).round() / 100.0
}
impl Audio {
    /// `most`: so viele Klänge höchstens, die lautesten zuerst
    pub fn state(&self, w: &World, most: usize) -> Value {
        let r = self.board.report();
        let names = self.book.desk.buses.iter().map(|b| b.name.as_str());
        let buses: serde_json::Map<_, _> = names
            .zip(&r.buses)
            .map(|(n, [level, peak, squeezed, ducked])| {
                let v = json!({
                    "level": round(*level), "peak": round(*peak),
                    "compressed": round(*squeezed), "ducked": round(*ducked),
                });
                (n.to_string(), v)
            })
            .collect();
        let mut all: Vec<_> = self.items.iter().collect();
        all.sort_by(|a, b| b.loud.total_cmp(&a.loud));
        let voices: Vec<Value> = all
            .iter()
            .take(most)
            .map(|i| {
                let mut v = json!({
                    "sound": i.name, "bus": i.bus_name, "db": round(skald_sound::db(i.loud)),
                    "heard": i.voice.is_some(), "time": round(i.clock),
                });
                if let Some(p) = i.at.filter(|_| !matches!(i.place, Place::Flat)) {
                    v["distance"] = round(p.distance(self.ear.pos)).into();
                }
                if i.heard.hidden > 0.01 {
                    v["hidden"] = round(i.heard.hidden).into();
                    v["around"] = i.heard.around.map(|a| round(a.1)).into();
                }
                let echoes: Vec<f32> = i.taps.iter().filter(|t| t.gain > 0.0).map(|t| round(t.delay / 48.0)).collect();
                if !echoes.is_empty() {
                    v["echoes_ms"] = json!(echoes);
                }
                v
            })
            .collect();
        let (files, loaded, bytes) = self.lib.stock();
        let (spots, near) = self.emit.count();
        let music = r.music.and_then(|(p, bar, beat)| {
            let (piece, part) = self.music.names(p)?;
            Some(json!({ "piece": piece, "part": part, "bar": bar + 1, "beat": beat + 1,
                "intensity": self.music.level() }))
        });
        let room = |r: &crate::acoustics::Room| {
            json!({
                "decay": r.decay.map(round), "size": round(r.size), "open": round(r.open),
                "level": round(r.level), "path": round(r.path),
            })
        };
        let space = w.acoustics.as_ref().map(|a| {
            let mut v = room(&a.here.room);
            v["rays"] = a.spent.into();
            v["walls"] = a.walls().iter().map(|w| round(w.0)).collect::<Vec<_>>().into();
            if !a.more.is_empty() {
                v["others"] = a.more.iter().map(|n| room(&n.room)).collect::<Vec<_>>().into();
            }
            v
        });
        json!({
            "output": self.board.speakers(), "device": self.board.device(),
            "loudness": { "momentary": round(r.loudness[0]), "short": round(r.loudness[1]),
                "integrated": round(r.loudness[2]), "peak": round(r.peak), "limited": round(r.limited) },
            "load": round(r.load * 100.0) / 100.0, "missed": r.missed,
            "voices": { "heard": r.voices, "all": self.items.len(), "halls": r.halls },
            "emitters": { "all": spots, "near": near },
            "files": { "all": files, "loaded": loaded, "mb": round(bytes as f32 / 1e6) },
            "buses": buses, "snapshots": self.blend.state(), "values": self.values.all(), "space": space,
            "music": music, "sounds": voices,
        })
    }
    /// Messung der Lautheit neu beginnen
    pub fn measure_again(&self) {
        self.board.measure_again();
    }
}
