use super::{Dev, server::Request};
use crate::{acts, see::name::find, session::Session, tools::scene};
use anyhow::{Context, Result, anyhow, bail, ensure};
use glam::Vec3;
use serde_json::{Value, json};
use skald_core::{assets::Folder, world::World};
use skald_edit::actions::Args;
use std::time::Instant;

fn is_ours(r: &Request) -> bool {
    acts::is_command(&r.cmd) || [acts::permit::NAME, acts::witness::NAME, scene::NAME].contains(&r.cmd.as_str())
}
impl Dev {
    pub fn asked(&mut self) -> Vec<Request> {
        self.held.extend(self.requests.try_iter());
        let (ours, others) = std::mem::take(&mut self.held).into_iter().partition(is_ours);
        self.held = others;
        ours
    }
    pub fn asked_live(&mut self, names: &[&str]) -> Vec<Request> {
        let (all, others) = std::mem::take(&mut self.held).into_iter().partition(|r| names.contains(&r.cmd.as_str()));
        self.held = others;
        all
    }
    pub(super) fn others(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.held)
    }
    pub fn refuse(&mut self, why: &str) {
        for r in self.others() {
            let e = anyhow!("'{}' {why}", r.cmd);
            r.answer(Err(e), Instant::now());
        }
    }
    pub fn act(&mut self, s: Option<&Session>, r: &Request) -> Result<Value> {
        if r.cmd == scene::NAME {
            let folder = Folder::open(&self.root, &self.game)?;
            let mut p = self.project.take().unwrap_or_else(|| acts::project(&folder));
            let answer = scene::on_files(&mut p, &self.root, &self.game, &scene::read(&r.args)?, &r.by);
            self.project = Some(p).filter(|p| !p.is_dirty());
            return answer;
        }
        ensure!(!acts::is_shown(&r.cmd), "{}, not skald dev", acts::NO_EDITOR);
        let world = s.map(|s| s.e.game.world.borrow());
        let args = running(world.as_deref(), &r.cmd, Args(r.args.clone()))?;
        let args = seen(&r.cmd, args, || {
            let w = world.as_deref()?;
            let eye = &self.eye;
            let ends = [eye.pos.unwrap_or(w.cam.pos), eye.target.unwrap_or(w.cam.target)];
            Some((ends, eye.fov.unwrap_or(w.cam.fov)))
        });
        let folder = Folder::open(&self.root, &self.game)?;
        let mut p = self.project.take().unwrap_or_else(|| acts::project(&folder));
        let scene = world.as_ref().map(|w| w.scene_name.as_str());
        let answer = p.signed(&r.by, |p| acts::on_files(p, &folder, scene, &r.cmd, &args));
        self.project = Some(p).filter(|p| !p.is_dirty());
        answer
    }
}
impl Request {
    pub fn answer(self, answer: Result<Value>, since: Instant) {
        if self.cmd != "debug" || self.args.get("do") != Some(&json!("where")) {
            let ms = since.elapsed().as_secs_f32() * 1e3;
            log::info!("Command {} {} ({ms:.0} ms)", self.cmd, Value::Object(self.args));
        }
        let text = answer.map_or_else(|e| json!({"error": format!("{e:#}")}), |v| json!({"ok": v}));
        self.reply.send(text).ok();
    }
}
pub fn seen(name: &str, mut args: Args, view: impl FnOnce() -> Option<([Vec3; 2], f32)>) -> Args {
    if name != "cutscene.key" || args.get("pos").is_some() || args.get("look").is_some() {
        return args;
    }
    if let Some(([pos, look], fov)) = view() {
        let given = args.0.remove("fov");
        args.0.insert("pos".into(), json!(pos.to_array()));
        args.0.insert("look".into(), json!(look.to_array()));
        args.0.insert("fov".into(), given.unwrap_or(json!(fov)));
    }
    args
}
pub fn running(world: Option<&World>, name: &str, mut args: Args) -> Result<Args> {
    if name != "object.keep" || args.get("with").is_some() {
        return Ok(args);
    }
    let what = match args.get("what") {
        Some(Value::Array(all)) if all.len() == 1 => all[0].as_str(),
        Some(Value::Array(all)) => bail!(
            "every object has its own place in the running game, so keep the {} objects one after the other",
            all.len()
        ),
        one => one.and_then(Value::as_str),
    };
    let what = what.context("object.keep needs 'what': the object whose place should be kept")?;
    let world = world.context("the game has not loaded, so there are no values to keep. 'skald state' says why")?;
    let e =
        find(world, what).with_context(|| format!("'{what}' is not in the running game. 'skald query' lists all"))?;
    let link = world.tree.link(e.id);
    let place = if link.parent.is_some() { link.local } else { e.world_place() };
    let turn = match &e.char {
        Some(c) => [c.yaw.rem_euclid(360.0), 0.0, 0.0],
        None => {
            let (yaw, pitch, roll) = place.rot.to_euler(glam::EulerRot::YXZ);
            [yaw, pitch, roll].map(f32::to_degrees)
        }
    };
    let short = |all: [f32; 3]| json!(all.map(|v| (f64::from(v) * 1e3).round() / 1e3 + 0.0));
    let with = json!({"pos": short(place.pos.into()), "rot": short(turn), "scale": short(place.scale.into())});
    args.0.insert("with".into(), with);
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dev::By;
    use skald_core::{
        assets::Assets,
        files::Workspace,
        scene::{EntityDesc, object::Place as Spot},
        script::Game,
        world::AttachTo,
    };
    use skald_edit::Project;
    use std::{fs, path::PathBuf, time::Duration};

    const SCENE: &str = "[[entity]]\nname = \"lamp\"\nmodel = \"lamp\"\npos = [1, 0, 0]\n\n[[entity]]\nname = \"box\"\n\
                         model = \"box\"\n";
    const DRIVER: &str = include_str!("../../../skald-scene/tests/objects/game/scripts/components/driver.luau");

    struct Place(PathBuf);
    impl Place {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("skald-acts-{name}-{}", std::process::id())).join("game");
            fs::remove_dir_all(&dir).ok();
            fs::create_dir_all(dir.join("scenes")).unwrap();
            fs::create_dir_all(dir.join("scripts/components")).unwrap();
            fs::write(dir.join("game.toml"), "title = \"t\"\nstart = \"s\"\n").unwrap();
            fs::write(dir.join("scenes/s.toml"), SCENE).unwrap();
            fs::write(dir.join("scripts/components/driver.luau"), DRIVER).unwrap();
            fs::write(dir.join("scripts/components/broken.luau"), "return 1").unwrap();
            Self(dir)
        }
        fn open(&self) -> (Workspace, String) {
            Workspace::of(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."), &self.0)
        }
        fn scene(&self) -> String {
            fs::read_to_string(self.0.join("scenes/s.toml")).unwrap()
        }
    }
    impl Drop for Place {
        fn drop(&mut self) {
            fs::remove_dir_all(self.0.parent().unwrap()).ok();
        }
    }
    fn direct(place: &Place, name: &str, args: &Value) -> Result<Value, String> {
        let (root, game) = place.open();
        acts::call(&root, &game, name, args.clone().into()).map_err(|e| format!("{e:#}"))
    }
    fn through(d: &mut Dev, place: &Place, name: &str, args: &Value) -> Result<Value, String> {
        std::thread::scope(|s| {
            let client = s.spawn(|| direct(place, name, args));
            while !client.is_finished() {
                for r in d.asked() {
                    let answer = d.act(None, &r);
                    r.answer(answer, Instant::now());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            client.join().unwrap()
        })
    }

    #[test]
    fn the_same_answer_with_and_without_the_dev_mode() {
        let commands = [
            ("component.list", json!({})),
            ("component.list", json!({"from": "game", "full": true})),
            ("component.list", json!({"name": "ligt"})),
            ("object.list", json!({})),
            ("object.list", json!({"scene": "scenes/s.toml"})),
            ("object.get", json!({"what": "scenes/s.toml:1"})),
            ("object.get", json!({"what": "lamp"})),
            ("object.set", json!({"what": "lamp", "key": "pos", "value": [2, 0, 0], "dry": true})),
            ("object.set", json!({"what": "lamp", "key": "pos", "value": [2, 0, 0]})),
            ("object.set", json!({"what": "lamp", "scene": "z"})),
            ("object.delete", json!({"what": "box"})),
            ("scene.list", json!({"name": "s"})),
            ("git.state", json!({})),
        ];
        for (i, (name, args)) in commands.iter().enumerate() {
            let (alone, served) = (Place::new(&format!("alone{i}")), Place::new(&format!("served{i}")));
            for place in [&alone, &served] {
                fs::write(place.0.join("scenes/s.toml"), SCENE.replace("[[entity]]", "[[object]]")).unwrap();
            }
            let (root, game) = served.open();
            let mut d = Dev::start(&root, &game, By::Dev).unwrap();
            let (one, two) = (direct(&alone, name, args), through(&mut d, &served, name, args));
            assert_eq!(one, two, "{name} {args}");
            assert_eq!(alone.scene(), served.scene(), "{name} {args}");
        }
    }
    #[test]
    fn whoever_still_waits_hears_that_it_is_over() {
        let place = Place::new("over");
        let (root, game) = place.open();
        let mut d = Dev::start(&root, &game, By::Dev).unwrap();
        let client = std::thread::spawn(move || crate::dev::ask(&root, "state", Default::default()));
        while d.held.is_empty() {
            d.held.extend(d.requests.try_iter());
            std::thread::sleep(Duration::from_millis(2));
        }
        drop(d);
        let error = format!("{:#}", client.join().unwrap().unwrap_err());
        assert!(error.contains("has ended"), "{error}");
    }
    #[test]
    fn components_that_cannot_be_read_are_a_warning() {
        let place = Place::new("broken");
        let answer = direct(&place, "component.list", &json!({"from": "game"})).unwrap();
        assert_eq!(answer["components"].as_array().unwrap().len(), 1);
        assert!(answer["warnings"][0].as_str().unwrap().contains("broken.luau"), "{answer}");
        assert!(answer.get("changed").is_none(), "{answer}");
    }
    #[test]
    fn steps_are_taken_back_in_the_running_dev_mode() {
        let place = Place::new("undo");
        let alone = direct(&place, "edit.undo", &json!({})).unwrap_err();
        assert!(direct(&place, "editor.state", &json!({})).unwrap_err().contains("skald edit"));
        assert!(alone.contains("skald dev --headless"), "{alone}");

        let (root, game) = place.open();
        let mut d = Dev::start(&root, &game, By::Dev).unwrap();
        let mut p = Project::new(&place.0);
        p.open_scene("s").unwrap();
        let lamp = p.find("s", "lamp").unwrap();
        let mine = |p: &mut Project| p.transact("Move the lamp", |p| p.set(lamp, "pos", json!([5, 0, 0])));
        p.signed(&acts::voice::author(), mine).unwrap();
        p.save().unwrap();
        d.project = Some(p);
        assert_ne!(place.scene(), SCENE);
        let answer = through(&mut d, &place, "edit.undo", &json!({})).unwrap();
        assert_eq!((answer, place.scene().as_str()), (json!({"text": ["Move the lamp"]}), SCENE));

        through(&mut d, &place, "edit.redo", &json!({})).unwrap();
        fs::write(place.0.join("scenes/s.toml"), place.scene().replace("\"box\"\nm", "\"crate\"\nm")).unwrap();
        let again = through(&mut d, &place, "edit.undo", &json!({})).unwrap();
        assert_eq!(again, json!({"text": ["Move the lamp"]}));
        assert_eq!(place.scene(), SCENE.replace("\"box\"\nm", "\"crate\"\nm"));
        let foreign = through(&mut d, &place, "edit.undo", &json!({})).unwrap_err();
        assert!(foreign.contains("by hand") && place.scene().contains("crate"), "{foreign}");
    }
    #[test]
    fn what_runs_fills_in_its_values() {
        let none = running(None, "object.keep", json!({"what": "lamp"}).into()).unwrap_err().to_string();
        assert!(none.contains("has not loaded"), "{none}");
        let given = json!({"what": "lamp", "with": {"pos": [1, 2, 3]}});
        let same = running(None, "object.keep", given.clone().into()).unwrap();
        assert_eq!(Value::Object(same.0), given);
    }
    #[test]
    fn a_child_is_found_by_its_path_and_keeps_its_place_below_the_parent() {
        let place = Place::new("keep");
        ["scenes/bare.toml", "materials.toml"].map(|file| fs::write(place.0.join(file), "").unwrap());
        let (root, game) = place.open();
        let mut w = Game::world(&Assets::open(&root, &game).unwrap(), "bare").unwrap();
        let [car, lamp] = ["car", "lamp"].map(|name| {
            w.spawn(&EntityDesc { name: name.into(), pos: [10.0, 0.0, 0.0].into(), ..Default::default() }).unwrap()
        });
        let turned = glam::Quat::from_rotation_y(90f32.to_radians());
        let local = Spot { pos: glam::Vec3::Y, rot: turned, scale: glam::Vec3::ONE };
        w.hang_below(lamp, Some(car), local, AttachTo::Root).unwrap();
        assert_eq!(["car/lamp", "lamp"].map(|text| find(&w, text).map(|e| e.id)), [Some(lamp); 2]);
        let (child, top) = (w.query("car/lamp"), w.query("car"));
        assert_eq!(
            (&child["entities"][0]["path"], child["entities"].as_array().unwrap().len()),
            (&json!("car/lamp"), 1)
        );
        assert!(top["entities"][0].get("path").is_none(), "{top}");
        let args = running(Some(&w), "object.keep", json!({"what": "car/lamp"}).into()).unwrap();
        let with = json!({"pos": [0.0, 1.0, 0.0], "rot": [90.0, 0.0, 0.0], "scale": [1.0, 1.0, 1.0]});
        assert_eq!(args.0["with"], with);
        let listed = running(Some(&w), "object.keep", json!({"what": ["car/lamp"]}).into()).unwrap();
        assert_eq!(listed.0["with"], with);
        let both = running(Some(&w), "object.keep", json!({"what": ["car", "car/lamp"]}).into()).unwrap_err();
        assert!(both.to_string().contains("keep the 2 objects one after the other"), "{both}");
        let wrong = running(Some(&w), "object.keep", json!({"what": "bus"}).into()).unwrap_err().to_string();
        assert!(wrong.starts_with("'bus' is not in the running game"), "{wrong}");
    }
}
