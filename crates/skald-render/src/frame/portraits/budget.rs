#[cfg(test)]
mod tests;

const PX: [f32; 2] = [72.0, 200.0];
const COARSEST: f32 = 0.55;
const LEAST: f32 = 0.4;
const PASSES: [&str; 3] = ["select", "geometry", "recheck"];
const STEADY: [&str; 2] = ["denoise", "upscale"];

const HOPES: [f32; 3] = [0.4, 0.3, 0.15];
const DOUBT: f32 = 0.09;
const FORGET: f32 = 1200.0;
const WORTH: f32 = 0.08;
const BLUR: f32 = 1e-4;

const FULL: f32 = 0.9;
const FAR_OVER: f32 = 1.25;
const STEPS: [f32; 2] = [0.25, 0.5];
const PACE: f32 = 1.25;
const SETTLE: f32 = 1.0;
const LOOK: f32 = 0.3;
const FRAMES: f32 = 6.0;
const CALM: f32 = 5.0;
const PATIENCE: f32 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lever {
    goal: f32,
    now: f32,
    gain: f32,
    doubt: f32,
}
impl Lever {
    fn hope(&self) -> f32 {
        self.gain + self.doubt.sqrt()
    }
    fn learn(&mut self, seen: f32, blur: f32) {
        let trust = self.doubt / (self.doubt + blur);
        self.gain += (seen - self.gain) * trust;
        self.doubt *= 1.0 - trust;
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Look {
    time: f32,
    frames: f32,
    ms: f32,
    clock: f32,
}
impl Look {
    fn is_done(&self) -> bool {
        self.time >= LOOK && self.frames >= FRAMES
    }
    fn even(&self) -> f32 {
        if self.clock > 0.0 { self.ms / self.clock } else { self.ms / self.frames }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trial {
    lever: usize,
    size: f32,
    before: f32,
    scene: [u32; 2],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Budget {
    levers: [Lever; 3],
    looks: [Look; 2],
    age: f32,
    noise: f32,
    stuck: f32,
    trial: Option<Trial>,
}
impl Default for Budget {
    fn default() -> Self {
        let levers = HOPES.map(|gain| Lever { goal: 0.0, now: 0.0, gain, doubt: DOUBT });
        Self { levers, looks: Default::default(), age: 0.0, noise: BLUR, stuck: 0.0, trial: None }
    }
}
impl Budget {
    pub fn step(&mut self, times: &[(String, f32)], most: f32, dt: f32, scene: [u32; 2]) {
        if most <= 0.0 {
            *self = Self::default();
            return;
        }
        let sum = |of: &[&str]| times.iter().filter(|t| of.contains(&t.0.as_str())).map(|t| t.1).sum::<f32>();
        let (ms, clock, dt) = (sum(&PASSES), sum(&STEADY), dt.min(0.1));
        if ms <= 0.0 {
            return;
        }
        for l in &mut self.levers {
            l.now += (l.goal - l.now).clamp(-PACE * dt, PACE * dt);
            l.doubt = (l.doubt + DOUBT / FORGET * dt).min(DOUBT);
        }
        self.age += dt;
        if self.age < SETTLE {
            return;
        }
        let half = self.looks[0].is_done() as usize;
        let look = &mut self.looks[half];
        *look = Look { time: look.time + dt, frames: look.frames + 1.0, ms: look.ms + ms, clock: look.clock + clock };
        if self.looks[1].is_done() {
            let [a, b] = std::mem::take(&mut self.looks);
            self.noise += ((a.even() / b.even()).ln().powi(2) - self.noise) * 0.3;
            let even = (a.even() * b.even()).sqrt();
            self.learn(even, scene);
            self.stuck += a.time + b.time;
            if let Some((lever, size)) = self.choose((a.ms + b.ms) / (a.frames + b.frames) / most) {
                self.levers[lever].goal += size;
                self.trial = Some(Trial { lever, size, before: even, scene });
                (self.age, self.stuck) = (0.0, 0.0);
            }
        }
    }
    fn learn(&mut self, even: f32, scene: [u32; 2]) {
        if let Some(t) = self.trial.take().filter(|t| t.scene == scene) {
            let blur = (self.noise * 4.0 + BLUR) / (t.size * t.size);
            self.levers[t.lever].learn((t.before / even).ln() / t.size, blur);
        }
    }
    fn choose(&self, part: f32) -> Option<(usize, f32)> {
        let all = || self.levers.iter().enumerate();
        let last = || all().filter(|l| l.1.goal > 0.0).min_by(|a, b| a.1.gain.total_cmp(&b.1.gain));
        if let Some((k, l)) = all().rfind(|l| l.1.goal > 0.0 && l.1.hope() < WORTH) {
            return Some((k, -l.goal.min(STEPS[1])));
        }
        if part <= 1.0 {
            let (k, l) = last().filter(|_| self.stuck >= CALM)?;
            let size = l.goal.min(STEPS[0]);
            return (part * (l.hope() * size).exp() <= FULL).then_some((k, -size));
        }
        let useful = all().filter(|l| l.1.goal < 1.0 && l.1.hope() >= WORTH);
        if let Some((k, l)) = useful.max_by(|a, b| a.1.gain.total_cmp(&b.1.gain)) {
            return Some((k, STEPS[(part > FAR_OVER) as usize].min(1.0 - l.goal)));
        }
        last().filter(|_| self.stuck > PATIENCE).map(|(k, l)| (k, -l.goal.min(STEPS[0])))
    }
    pub fn rest(&mut self) {
        self.levers.iter_mut().for_each(|l| (l.goal, l.now) = (0.0, 0.0));
        (self.looks, self.age, self.stuck, self.trial) = Default::default();
    }
    pub fn px(&self) -> f32 {
        PX[0] + (PX[1] - PX[0]) * self.levers[0].now
    }
    pub fn detail(&self) -> f32 {
        1.0 - (1.0 - COARSEST) * self.levers[1].now
    }
    pub fn plants(&self) -> f32 {
        1.0 - (1.0 - LEAST) * self.levers[2].now
    }
    pub fn state(&self) -> [[f32; 2]; 3] {
        self.levers.map(|l| [l.now, 1.0 - (-l.gain).exp()])
    }
}
