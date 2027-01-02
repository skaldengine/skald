use super::{Dev, files::Kind};
use crate::{
    crash::lost_card,
    engine::{
        Eye, Img,
        measure::{measure, r2},
    },
    see::judge::judge,
    session::{Session, warnings},
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::{script::Game, world::Former};
use skald_render::MaterialDesc;
use std::{
    collections::BTreeSet,
    mem::replace,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(5);
const ROOM: u64 = 2 << 30;
const STOPPED: &str = "The scripts stand still at a line, so there is no comparison picture yet. Go on with 'skald debug \
                       go' and run 'skald change' again";

pub(super) struct Snapshot {
    img: Img,
    gpu: f32,
    memory: u64,
}
pub(super) enum Before {
    Taken(Box<Snapshot>),
    Game(Box<Game>),
    Looks(Box<Former>),
    Materials(Vec<(String, MaterialDesc)>),
    Same,
}
pub(super) struct Photo {
    before: Option<Before>,
    eye: Eye,
    at: [usize; 2],
    scene: String,
    memory: u64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum When {
    First,
    World,
    Materials,
}
pub(super) fn when(kinds: &BTreeSet<Kind>, cooked: bool, saved: &[String], free: u64) -> When {
    let only = |k: Kind| !cooked && kinds.len() == 1 && kinds.contains(&k);
    let plain = |f: &String| ["scenes/", "scripts/", "prefabs/"].iter().any(|d| f.starts_with(d));
    if only(Kind::World) && free >= ROOM && !saved.is_empty() && saved.iter().all(plain) {
        When::World
    } else if only(Kind::Materials) {
        When::Materials
    } else {
        When::First
    }
}
fn drawn<T>(r: Result<T>) -> Result<Result<T, String>> {
    match r {
        Err(e) if lost_card(&e) => Err(e),
        r => Ok(r.map_err(|e| format!("{e:#}"))),
    }
}
fn moment(s: &Session) -> [usize; 2] {
    [s.e.game.replay.frames.len(), s.e.game.replay.evals.len()]
}

impl Dev {
    pub(super) fn first_photo(&mut self, s: &mut Session) -> Result<Option<Before>> {
        Ok(drawn(self.snapshot(s))?.ok().map(|p| Before::Taken(Box::new(p))))
    }
    pub(super) fn photo_of(&self, s: &Session, before: Option<Before>, memory: u64) -> Photo {
        let scene = s.e.game.world.borrow().scene_name.clone();
        Photo { before, eye: self.eye, at: moment(s), scene, memory }
    }
    pub(super) fn keep_former(&mut self, s: &Session, old: Game) {
        if !self.keeps {
            return;
        }
        let mut more: BTreeSet<String> = {
            let w = old.world.borrow();
            let cast = w.scene.descs().filter_map(|d| d.character.as_ref());
            let models = w.scene.models().filter(|m| s.e.a.cook.has_mesh(m));
            let paints = w.scene.paints().filter(|p| self.mats.iter().any(|m| m.0 == **p));
            models.chain(paints).chain(cast).cloned().collect()
        };
        {
            let w = s.e.game.world.borrow();
            let cast = w.scene.descs().filter_map(|d| d.character.as_ref());
            for n in w.scene.models().chain(w.scene.paints()).chain(cast) {
                more.remove(n);
            }
        }
        old.world.borrow_mut().scene.brought.extend(more);
        self.former = Some(Before::Game(Box::new(old)));
    }
    pub fn develop(&mut self, s: &mut Session) -> Result<()> {
        let (Some(rep), true) = (&mut self.last, self.photo.is_some()) else { return Ok(()) };
        if s.e.is_stopped() {
            rep["note"] = json!(STOPPED);
            return Ok(());
        }
        let (mut rep, Some(p)) = (rep.clone(), self.photo.take()) else { return Ok(()) };
        if let Some(r) = rep.as_object_mut() {
            r.remove("note");
        }
        let (t, eye) = (Instant::now(), replace(&mut self.eye, p.eye));
        let r = self.compared(s, p, &mut rep);
        self.eye = eye;
        log::info!("The pictures before and after the change took {:.2} s", t.elapsed().as_secs_f32());
        std::fs::write(self.dir.join("change.json"), serde_json::to_vec_pretty(&rep)?)?;
        self.last = Some(rep);
        r
    }
    fn compared(&mut self, s: &mut Session, p: Photo, rep: &mut Value) -> Result<()> {
        let elsewhere = s.e.game.world.borrow().scene_name != p.scene;
        let (mut live, mut late) = (None, None);
        if elsewhere || moment(s) != p.at {
            match s.e.game.as_it_was(&s.e.a, p.at, PATIENCE) {
                Ok(g) => live = Some(s.e.exchange(g)?),
                Err(e) => late = Some(format!("The game has gone on since the change, and {e:#}")),
            }
        }
        let after = drawn(self.snapshot(s));
        let same = matches!(p.before, Some(Before::Same));
        let before = match p.before.filter(|_| late.is_none() || !elsewhere) {
            Some(b) => self.earlier(s, b, p.memory),
            None => Ok(None),
        };
        if let Some(g) = live {
            s.e.exchange(g)?;
            s.e.game.world.borrow_mut().cut = true;
        }
        let (after, before) = (after?, before?);
        let good = rep["errors"].as_array().is_none_or(Vec::is_empty);
        match &after {
            Err(why) => {
                let errors = rep["errors"].as_array_mut();
                errors.into_iter().filter(|e| !e.contains(&json!(why))).for_each(|e| e.push(json!(why)));
                s.banner.get_or_insert_with(|| why.clone());
            }
            Ok(b) => {
                if let Some(a) = before.as_ref().or(same.then_some(b)) {
                    let text = self.compare(s, a, b, good, rep)?;
                    log::info!("The change{text}");
                }
            }
        }
        if let (Some(late), Some(w)) = (late, rep.get_mut("warnings").and_then(Value::as_array_mut)) {
            w.insert(0, json!(format!("{late}. So the picture after the change shows a later moment")));
        } else if before.is_none() && !same && elsewhere {
            rep["warnings"] = json!(["Another scene runs by now, so there is no comparison picture"]);
        }
        Ok(())
    }
    fn earlier(&mut self, s: &mut Session, b: Before, memory: u64) -> Result<Option<Snapshot>> {
        let shot = match b {
            Before::Taken(a) => return Ok(Some(*a)),
            Before::Same => return Ok(None),
            Before::Game(old) => {
                let new = s.e.exchange(*old)?;
                let shot = drawn(self.snapshot(s));
                s.e.exchange(new)?;
                s.e.game.world.borrow_mut().cut = true;
                shot
            }
            Before::Looks(mut f) => {
                s.e.game.world.borrow_mut().trade_looks(&mut f);
                let shot = drawn(self.snapshot(s));
                s.e.game.world.borrow_mut().trade_looks(&mut f);
                shot
            }
            Before::Materials(old) => {
                let shot = match s.e.use_materials(&old) {
                    Ok(()) => drawn(self.snapshot(s)),
                    Err(e) => Ok(Err(format!("{e:#}"))),
                };
                s.e.use_materials(&self.mats)?;
                shot
            }
        };
        Ok(shot?.ok().map(|a| Snapshot { memory, ..a }))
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

#[test]
fn the_picture_before_comes_first_only_where_the_old_state_is_lost() {
    let of = |kinds: &[Kind], saved: &[&str]| {
        let saved: Vec<String> = saved.iter().map(|f| f.to_string()).collect();
        when(&kinds.iter().cloned().collect(), false, &saved, u64::MAX)
    };
    assert_eq!(of(&[Kind::World], &["scenes/a.toml", "scripts/a.luau"]), When::World);
    assert_eq!(of(&[Kind::Materials], &["materials.toml"]), When::Materials);
    for (kinds, file) in [
        (&[Kind::World][..], "lands/a.toml"),
        (&[Kind::World], "biomes/wood.toml"),
        (&[Kind::World], "game.toml"),
        (&[Kind::Shader], "shaders/a.slang"),
        (&[Kind::Anims], "anims/a.toml"),
        (&[Kind::World, Kind::Materials], "scenes/a.toml"),
    ] {
        assert_eq!(of(kinds, &[file]), When::First, "{file}");
    }
    let (world, saved) = (BTreeSet::from([Kind::World]), ["scenes/a.toml".to_string()]);
    assert_eq!(when(&world, true, &saved, u64::MAX), When::First, "a model has come with it");
    assert_eq!(when(&world, false, &saved, 1 << 30), When::First, "two games need memory");
}
