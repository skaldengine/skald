use super::{Dev, cook::Cooked, files::Kind};
use crate::{
    crash::lost_card,
    engine::{
        Img,
        measure::{measure, r2},
    },
    see::judge::judge,
    session::{Session, warnings},
    unseen,
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_work::Steps;
use std::{collections::BTreeSet, time::Instant};

struct Snapshot {
    img: Img,
    gpu: f32,
    memory: u64,
}

fn drawn<T>(r: Result<T>) -> Result<Result<T, String>> {
    match r {
        Err(e) if lost_card(&e) => Err(e),
        r => Ok(r.map_err(|e| format!("{e:#}"))),
    }
}
impl Dev {
    pub(super) fn apply(
        &mut self,
        s: &mut Session,
        kinds: BTreeSet<Kind>,
        cooked: Vec<Cooked>,
        files: Vec<String>,
    ) -> Result<()> {
        let (t, mut steps) = (Instant::now(), Steps::new());
        let ms = || t.elapsed().as_secs_f32() * 1000.0;
        let blind = s.e.gpu.is_paper();
        let visual = !self.light && !blind && (!cooked.is_empty() || kinds.iter().any(|k| *k != Kind::Sound));
        let before = if visual { drawn(self.snapshot(s))?.ok() } else { None };
        steps.done("picture before");
        let mut errors = self.install(s, &kinds, cooked);
        steps.done("change");
        s.banner = (!errors.is_empty()).then(|| errors.join("\n"));
        let after = if visual { Some(drawn(self.snapshot(s))?) } else { None };
        steps.done("picture after");
        if let Some(Err(why)) = &after
            && !errors.contains(why)
        {
            errors.push(why.clone());
            s.banner = Some(errors.join("\n"));
        }
        errors.extend(s.e.game.script.faults());
        self.id += 1;
        let mut rep = json!({"id": self.id, "files": files, "errors": errors, "ms": ms().round()});
        if let Some(s) = self.waited.take() {
            rep["shaders_s"] = json!(r2(s));
        }
        if blind {
            rep["picture"] = json!(unseen::none());
        }
        let mut text = files.join(", ");
        if let (Some(a), Some(Ok(b))) = (before, after) {
            text += &self.compare(s, &a, &b, errors.is_empty(), &mut rep)?;
        }
        std::fs::write(self.dir.join("change.json"), serde_json::to_vec_pretty(&rep)?)?;
        if errors.is_empty() {
            log::info!("Reloaded: {text} ({:.0} ms)", ms());
            if steps.is_long() {
                log::info!("The reload took {steps}");
            }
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
