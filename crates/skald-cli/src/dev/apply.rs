//! Änderungen einspielen, mit dem Stand davor vergleichen und den Bericht für `change` schreiben.
use super::{Dev, cook::Cooked, files::Kind};
use crate::{
    engine::{
        Img,
        measure::{measure, r2},
    },
    see::judge::judge,
    session::{Session, warnings},
};
use anyhow::Result;
use serde_json::{Value, json};
use std::{collections::BTreeSet, time::Instant};

/// Bild, Zeit der Grafikkarte (ms) und Grafikspeicher zu einem Zeitpunkt
struct Snapshot {
    img: Img,
    gpu: f32,
    memory: u64,
}

impl Dev {
    pub(super) fn apply(
        &mut self,
        s: &mut Session,
        kinds: BTreeSet<Kind>,
        cooked: Vec<Cooked>,
        files: Vec<String>,
    ) -> Result<()> {
        let t = Instant::now();
        let ms = || t.elapsed().as_secs_f32() * 1000.0;
        let visual = !self.light && (!cooked.is_empty() || kinds.iter().any(|k| *k != Kind::Sound));
        let before = if visual { Some(self.snapshot(s)?) } else { None };
        let mut errors = self.install(s, &kinds, cooked);
        s.banner = (!errors.is_empty()).then(|| errors.join("\n"));
        errors.extend(s.e.game.script.faults());
        self.id += 1;
        let mut rep = json!({"id": self.id, "files": files, "errors": errors, "ms": ms().round()});
        let mut text = files.join(", ");
        if let Some(a) = before {
            let b = self.snapshot(s)?;
            text += &self.compare(s, &a, &b, errors.is_empty(), &mut rep)?;
        }
        std::fs::write(self.dir.join("change.json"), serde_json::to_vec_pretty(&rep)?)?;
        if errors.is_empty() {
            log::info!("Reloaded: {text} ({:.0} ms)", ms());
        } else {
            errors.iter().for_each(|e| log::error!("{e}"));
        }
        s.note = Some((text, Instant::now()));
        self.last = Some(rep);
        Ok(())
    }
    fn snapshot(&mut self, s: &mut Session) -> Result<Snapshot> {
        let img = self.picture(s, 24, !self.eye.free())?;
        let gpu = measure(&mut s.e, &self.eye, 6)?.total;
        Ok(Snapshot { img, gpu, memory: s.e.gpu.memory().0 })
    }
    /// Bilder speichern und den Bericht ergänzen. Rückgabe: kurze Zusammenfassung.
    fn compare(&self, s: &Session, a: &Snapshot, b: &Snapshot, good: bool, rep: &mut Value) -> Result<String> {
        let v = judge(&a.img, &b.img);
        let p = |n: &str| self.dir.join(n);
        a.img.save(&p("before.png"))?;
        b.img.save(&p("after.png"))?;
        Img::sheet(&[a.img.half(2), b.img.half(2), v.map.half(2)], 3).save(&p("compare.png"))?;
        rep["changed_percent"] = json!(r2(v.seen * 100.0));
        rep["difference"] = v.json();
        rep["gpu_ms"] = json!({"before": r2(a.gpu), "after": r2(b.gpu)});
        rep["vram_mb"] = json!({"before": a.memory >> 20, "after": b.memory >> 20});
        rep["images"] = json!([p("compare.png"), p("after.png")]);
        let mut w = warnings(s, b.gpu);
        let (old, new) = (a.gpu, b.gpu);
        if new > old * 1.12 && new - old > 0.4 {
            w.insert(0, format!("This change costs {:.1} ms more per frame ({old:.1} → {new:.1})", new - old));
        }
        if good && v.seen == 0.0 {
            w.push(
                "Nothing visible has changed in the picture. Is it the right view? \
                 'skald look --at <entity>' sets it"
                    .into(),
            );
        }
        rep["warnings"] = json!(w);
        Ok(format!(": {:.1} % changed, {new:.1} ms", v.seen * 100.0))
    }
}
