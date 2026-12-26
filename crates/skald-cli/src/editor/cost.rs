use super::{desk::Desk, hands::Hands, headless::Stage};
use anyhow::{Context, Result, ensure};
use serde::Serialize;

const SETTLE: u32 = 30;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Cost {
    frames: u32,
    picture: [u32; 2],
    passes: Vec<Part>,
}
#[derive(Serialize, Clone, Debug, PartialEq)]
struct Part {
    name: String,
    mean: f32,
    longest: f32,
}
impl Cost {
    fn add(&mut self, name: &str, ms: f32) {
        match self.passes.iter_mut().find(|p| p.name == name) {
            Some(p) => (p.mean, p.longest) = (p.mean + ms, p.longest.max(ms)),
            None => self.passes.push(Part { name: name.into(), mean: ms, longest: ms }),
        }
    }
    fn look(&mut self, d: &Desk) -> Result<()> {
        let s = d.game.as_ref().context("the scene is not loaded, so there is nothing to measure")?;
        let st = &d.shell.ed.stats;
        for (name, ms) in [("interface", st.ui_ms), ("processor", st.cpu_ms), ("waiting", st.wait_ms)] {
            self.add(name, ms);
        }
        self.add("card", s.e.gpu_ms());
        s.e.timings().iter().for_each(|(name, ms)| self.add(name, *ms));
        (self.frames, self.picture) = (self.frames + 1, s.e.r.render_size());
        Ok(())
    }
    fn done(mut self) -> Self {
        let n = self.frames.max(1) as f32;
        self.passes.iter_mut().for_each(|p| p.mean /= n);
        self
    }
}
impl Stage {
    pub fn measure(&mut self, frames: u32) -> Result<Cost> {
        ensure!(frames > 0, "'cost' needs at least one frame");
        let mut c = Cost::default();
        for k in 0..frames + SETTLE {
            self.desk.as_mut().context("no project is open")?.views.stir(2);
            self.frames(1)?;
            if k >= SETTLE {
                c.look(self.desk.as_ref().context("the project was closed")?)?;
            }
        }
        Ok(c.done())
    }
}

#[test]
fn the_mean_and_the_longest_come_from_all_frames() {
    let mut c = Cost::default();
    for ms in [1.0, 3.0] {
        c.add("card", ms);
        c.frames += 1;
    }
    let part = Part { name: "card".into(), mean: 2.0, longest: 3.0 };
    assert_eq!(c.done().passes, [part]);
}
