//! Eine Bewegung abspielen und melden, was dabei geschieht.
use crate::Clip;

/// Wo ein Bild gerade in seiner Bewegung steht
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub clip: usize,
    /// Das wievielte Bild der Bewegung, und wie lange es schon zu sehen ist
    pub frame: usize,
    pub t: f32,
    pub speed: f32,
    /// Am Ende angekommen und stehen geblieben
    pub done: bool,
    fresh: bool,
}
impl Player {
    pub fn new(clip: usize) -> Self {
        Self { clip, frame: 0, t: 0.0, speed: 1.0, done: false, fresh: true }
    }
    /// Wechseln. Läuft sie schon, läuft sie weiter, außer mit `again`
    pub fn play(&mut self, clip: usize, again: bool) {
        if clip != self.clip || again || self.done {
            *self = Self { speed: self.speed, ..Self::new(clip) };
        }
    }
    /// Ans Ende springen, ohne etwas zu melden
    pub fn finish(&mut self, clips: &[Clip]) {
        self.frame = clips.get(self.clip).map_or(0, |c| c.frames.len().saturating_sub(1));
        (self.t, self.done, self.fresh) = (0.0, true, false);
    }
    /// An diese Sekunde der Bewegung springen. Was dabei übergangen wird, meldet sich nicht
    pub fn seek(&mut self, clips: &[Clip], at: f32) {
        let Some(c) = clips.get(self.clip).filter(|c| !c.is_empty()) else { return };
        let (len, last) = (c.len(), c.frames.len() - 1);
        let mut at = if c.once { at.clamp(0.0, len) } else { at.rem_euclid(len) };
        self.frame = 0;
        while self.frame < last && at >= c.frames[self.frame].1 {
            at -= c.frames[self.frame].1;
            self.frame += 1;
        }
        (self.t, self.done) = (at, false);
        self.fresh &= self.frame == 0;
    }
    /// Bliebe bei jedem weiteren Schritt dasselbe Bild zu sehen, ohne dass sich etwas meldet?
    pub fn is_still(&self, clips: &[Clip]) -> bool {
        let one = |c: &Clip| c.frames.len() < 2 && !c.once && c.events.is_empty();
        !self.fresh && (self.done || self.speed <= 0.0 || clips.get(self.clip).is_none_or(one))
    }
    /// Zelle des Bogens, die gerade zu sehen ist
    pub fn cell(&self, clips: &[Clip]) -> u32 {
        clips.get(self.clip).and_then(|c| c.frames.get(self.frame)).map_or(0, |f| f.0)
    }
    /// Zeit seit dem Anfang der Bewegung
    pub fn time(&self, clips: &[Clip]) -> f32 {
        clips
            .get(self.clip)
            .map_or(0.0, |c| c.frames[..self.frame.min(c.frames.len())].iter().map(|f| f.1).sum::<f32>())
            + self.t
    }
    /// `dt` weiter. `on` bekommt den Namen der Bewegung und jedes Ereignis, am Ende einer einmaligen `"end"`
    pub fn step(&mut self, clips: &[Clip], dt: f32, mut on: impl FnMut(&str, &str)) {
        let Some(mut c) = clips.get(self.clip) else { return };
        self.frame = self.frame.min(c.frames.len() - 1);
        let tell = |c: &Clip, f: usize, on: &mut dyn FnMut(&str, &str)| {
            c.events.iter().filter(|e| e.0 as usize == f).for_each(|e| on(&c.name, &e.1));
        };
        if std::mem::take(&mut self.fresh) {
            tell(c, self.frame, &mut on);
        }
        if self.done {
            return;
        }
        self.t += dt * self.speed.max(0.0);
        // Eine lange Pause des Rechners darf nicht hundert Runden nachholen
        for _ in 0..64 {
            let len = c.frames[self.frame].1;
            if self.t < len {
                return;
            }
            self.t -= len;
            if self.frame + 1 < c.frames.len() {
                self.frame += 1;
            } else if !c.once {
                self.frame = 0;
            } else {
                on(&c.name, "end");
                match c.next.as_ref().and_then(|n| clips.iter().position(|o| o.name == *n)) {
                    Some(n) => (self.clip, self.frame, c) = (n, 0, &clips[n]),
                    None => {
                        (self.done, self.t) = (true, 0.0);
                        return;
                    }
                }
            }
            tell(c, self.frame, &mut on);
        }
        self.t = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clips() -> Vec<Clip> {
        let c = |n: &str, once, next: Option<&str>| Clip {
            name: n.into(),
            frames: vec![(0, 0.1), (1, 0.1), (2, 0.1)],
            once,
            next: next.map(String::from),
            events: vec![(1, "step".into())],
        };
        vec![c("run", false, None), c("land", true, Some("run")), c("die", true, None)]
    }
    fn run(p: &mut Player, n: usize) -> Vec<String> {
        let (c, mut v) = (clips(), vec![]);
        (0..n).for_each(|_| p.step(&c, 0.05, |a, b| v.push(format!("{a}:{b}"))));
        v
    }
    #[test]
    fn loops_and_tells_each_step_once() {
        assert_eq!(run(&mut Player::new(0), 13), ["run:step", "run:step"]);
    }
    #[test]
    fn is_still_only_when_nothing_would_change() {
        let mut c = clips();
        c.push(Clip { frames: vec![(5, 0.1)], once: false, next: None, events: vec![], ..c[0].clone() });
        let mut p = Player::new(3);
        assert!(!p.is_still(&c), "the first step may still tell something");
        p.step(&c, 0.05, |_, _| {});
        assert!(p.is_still(&c));
        p.play(0, false);
        p.step(&c, 0.05, |_, _| {});
        assert!(!p.is_still(&c));
        p.speed = 0.0;
        assert!(p.is_still(&c));
        p.play(2, false);
        p.speed = 1.0;
        (0..9).for_each(|_| p.step(&c, 0.05, |_, _| {}));
        assert!(p.done && p.is_still(&c));
    }
    #[test]
    fn goes_on_with_the_next_or_stops() {
        let mut p = Player::new(1);
        assert_eq!(run(&mut p, 9), ["land:step", "land:end", "run:step"]);
        assert_eq!(p.clip, 0);
        let mut p = Player::new(2);
        assert_eq!(run(&mut p, 20), ["die:step", "die:end"]);
        assert!(p.done && p.cell(&clips()) == 2);
        let mut p = Player::new(2);
        p.finish(&clips());
        assert!(run(&mut p, 5).is_empty() && p.cell(&clips()) == 2);
    }
    #[test]
    fn a_leap_lands_on_the_right_picture_and_tells_nothing() {
        let c = clips();
        let mut p = Player::new(0);
        p.seek(&c, 0.75);
        assert!(p.frame == 1 && (p.time(&c) - 0.15).abs() < 1e-4, "{p:?}");
        assert_eq!(run(&mut p, 1), Vec::<String>::new());
        let mut p = Player::new(2);
        p.seek(&c, 9.0);
        assert!(p.frame == 2 && !p.done);
        assert_eq!(run(&mut p, 1), ["die:end"]);
    }
}
