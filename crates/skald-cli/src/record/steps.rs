use super::ear::Ear;
use crate::perf;
use skald_core::script::Game;
use skald_profile::{KEEP, Recording, Rule, Tape};
use skald_work::Part;

const STEP: f32 = 1000.0 / 60.0;

pub struct Steps {
    tape: Tape,
    ear: Ear,
    scene: &'static str,
}
impl Default for Steps {
    fn default() -> Self {
        Self { tape: Tape::new(Rule::STEPS, KEEP), ear: Ear::default(), scene: "" }
    }
}
impl Steps {
    pub fn note(&mut self, g: &Game, secs: f32, parts: &[Part]) {
        let f = self.tape.open();
        f.take(parts);
        (f.at, f.ms) = (f64::from(secs), parts.first().map_or(0.0, |p| p.ms));
        self.ear.note(g, f);
        f.drawn.things = g.world.borrow().entities.len() as u32;
        let (scene, at, ms) = (f.scene, f.at, f.ms);
        let was = std::mem::replace(&mut self.scene, scene);
        if was != scene && !was.is_empty() {
            self.tape.event("changing the scene to", scene, at + f64::from(ms) / 1000.0, ms * 0.99, 0);
        }
        self.tape.judge(0);
    }
    pub fn found(&self) -> u32 {
        self.tape.found
    }
    pub fn recording(&self, game: &str) -> Recording {
        let (game, machine) = (game.into(), perf::machine());
        Recording { game, machine, target_ms: STEP, steps_only: true, ..Recording::of(&self.tape, KEEP) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::idle,
        record::file::{answer, read, write},
    };
    use serde_json::json;
    use skald_core::{assets::Assets, files::Workspace};
    use skald_profile::Group;
    use skald_work::Clock;

    const SCRIPT: &str = "local n = 0
function tick()
    n += 1
    if n % 60 ~= 50 then return end
    local sum = 0
    for i = 1, 6000000 do sum += math.sin(i) end
end";

    fn play(name: &str, steps: usize) -> Recording {
        let dir = std::env::temp_dir().join(format!("skald_steps_{name}_{}", std::process::id()));
        let files = [
            ("games/t/game.toml", "title = \"t\"\nstart = \"s\""),
            ("games/t/materials.toml", ""),
            ("games/t/scenes/s.toml", ""),
            ("games/t/scripts/s.luau", SCRIPT),
            ("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
        ];
        for (f, t) in files {
            let p = dir.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, t).unwrap();
        }
        let a = Assets::open(&Workspace::flat(dir.clone()), "t").unwrap();
        let mut g = Game::new(&a, "s", Default::default()).unwrap();
        let (mut all, mut parts) = (Steps::default(), vec![]);
        for k in 0..steps {
            skald_work::begin(Clock::Cpu);
            g.tick(&a, idle(), [1920, 1080]).unwrap();
            skald_work::end_into(&mut parts);
            all.note(&g, k as f32 / 60.0, &parts);
        }
        std::fs::remove_dir_all(dir).ok();
        all.recording("t")
    }

    #[test]
    fn a_slow_step_of_a_game_is_found_with_its_line_and_without_a_card() {
        let r = play("slow", 55);
        assert_eq!((r.frames.len(), r.frames[0].scene), (55, "s"));
        let k = r.stutters.iter().find(|k| k.frame.nr == 50).expect("the slow step");
        assert_eq!((k.causes[0].id, k.causes[0].at), ("script", Some("scripts/s.luau:6")), "{:?}", k.causes);
        let scripts = skald_profile::shares(&k.frame.sections)[Group::Scripts as usize].1;
        assert!(scripts > k.frame.ms * 0.8 && k.frame.memory.scripts > 0, "{scripts} of {}", k.frame.ms);
    }
    #[test]
    fn a_recording_in_a_file_answers_without_a_game() {
        let r = play("file", 55);
        let p = std::env::temp_dir().join(format!("skald_record_{}/new/a.json", std::process::id()));
        write(&p, &r).unwrap();
        assert_eq!(read(&p).unwrap().frames.len(), 55);
        let ask = |what: &str, nr: Option<u32>| {
            let m = json!({"file": p, "before": p, "nr": nr});
            answer(what, &crate::commands::Args(m.as_object().unwrap()), || panic!("there is a file"))
        };
        assert_eq!(ask("stutters", None).unwrap()["frames"], 55);
        assert_eq!(ask("frame", None).unwrap()["frame"], 50);
        assert_eq!(ask("frame", Some(7)).unwrap()["scene"], "s");
        assert!(ask("frame", Some(99)).unwrap_err().to_string().contains("Recorded: 1 to 55"));
        assert!(ask("compare", None).unwrap()["parts"].as_array().unwrap().is_empty());
        std::fs::remove_dir_all(p.parent().unwrap().parent().unwrap()).ok();
    }
}
