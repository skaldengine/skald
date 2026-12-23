//! Der Testspieler: entscheidet, wohin er geht, geht dorthin wie ein Mensch und drückt, was ein Mensch drücken würde.
use super::{
    aim::{Aim, Aims},
    cover::Cover,
    fight::Fight,
    hands::Hands,
    leap::Leap,
    plan::{Aiming, Plan},
    pointer::Pointer,
    sight::Sight,
    style::Style,
    way::{End, Walker, Way},
};
use glam::{Vec2, Vec3};
use skald_core::{
    input::{Actions, Input},
    scene::Rng,
    world::World,
};
use std::{f32::consts::TAU, sync::Arc};

/// So tief springt er freiwillig
const DROP: f32 = 2.5;

pub struct Player {
    pub style: Style,
    pub rng: Rng,
    pub fight: Fight,
    pub aims: Aims,
    way: Way,
    hands: Hands,
    pointer: Pointer,
    leap: Leap,
    path: Vec<Vec3>,
    leg: usize,
    think: f32,
    /// Fehlwinkel des Sticks, wandert langsam
    off: f32,
    /// Hierhin sieht er gerade statt auf den Weg, und bis wann er steht
    gaze: Option<(f32, f32, f32)>,
    /// Kurz in eine andere Richtung, wenn er festhängt
    aside: Option<(Vec3, f32)>,
    sprint: bool,
    tap: f32,
    /// Seit wann der Stick nichts bewirkt, seit wann er nicht vorankommt und von wo
    pub numb: f32,
    since: (f32, Vec3),
    scene: String,
    /// Wo er in dieser Szene angefangen hat
    began: Option<(f32, Vec3)>,
}
impl Player {
    pub fn new(style: Style, seed: u64, acts: Arc<Actions>) -> Self {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9).wrapping_add(17));
        let keys = rng.f() < 0.5;
        Self {
            style,
            fight: Fight::default(),
            aims: Aims::default(),
            way: Way::default(),
            hands: Hands::new(acts, keys),
            pointer: Pointer::default(),
            leap: Leap::default(),
            path: vec![],
            leg: 0,
            think: 0.0,
            off: 0.0,
            gaze: None,
            aside: None,
            sprint: rng.f() < style.sprint,
            tap: 1.0,
            numb: 0.0,
            since: (0.0, Vec3::ZERO),
            scene: String::new(),
            began: None,
            rng,
        }
    }
    pub fn device(&self) -> &'static str {
        if self.hands.keys { "keys" } else { "pad" }
    }
    /// So oft in der Minute
    fn chance(&mut self, per_minute: f32, dt: f32) -> bool {
        self.rng.f() < per_minute * dt / 60.0
    }
    pub fn play(&mut self, w: &World, s: &Sight, plan: &Plan, cover: &Cover, dt: f32) -> Input {
        if self.scene != s.scene {
            self.scene = s.scene.clone();
            self.aims.left(s.t, self.since.1);
            self.way.clear();
            (self.path, self.leg, self.think, self.aside) = (vec![], 0, s.t + 0.5, None);
            self.began = None;
        }
        self.feel(s, dt);
        let Some(hero) = s.hero else {
            self.wait(s);
            self.hands.steer(Vec2::ZERO, s.t);
            return self.hands.input(dt, Vec2::ZERO, s.t);
        };
        if self.numb > 0.8 {
            self.wait(s);
        }
        if self.chance(self.style.slips, dt) {
            let wrong = ["attack", "heavy", "dodge", "jump", "use", "block", "heal", "lock"];
            let k = (self.rng.f() * wrong.len() as f32) as usize % wrong.len();
            self.hands.tap(wrong[k], s.t, &mut self.rng);
        }
        self.off += (-self.off * 1.6 * dt) + self.rng.range(-1.0, 1.0) * self.style.aim * (dt * 9.0).sqrt();
        let mut foe = None;
        self.leap.straight = false;
        let (dir, look) = match self.fight.foe(w, s, plan) {
            Some(f) if self.numb < 0.8 => {
                let home = self.began.map_or(s.pos, |b| b.1);
                let a = match plan.aim {
                    Aiming::Pointer => self.pointer.fight(s, f, home, plan, &self.style, &mut self.rng),
                    Aiming::Camera => self.fight.play(w, s, f, plan, &self.style, &mut self.rng),
                };
                if a.sprint {
                    self.hands.hold("sprint", s.t);
                }
                a.press.into_iter().for_each(|p| self.hands.tap(p, s.t, &mut self.rng));
                a.hold.into_iter().for_each(|p| self.hands.hold(p, s.t));
                foe = Some(f.pos + Vec3::Y * 0.9);
                (a.way, Some(f.pos + Vec3::Y * 1.2 - s.chest()))
            }
            _ => self.walk(w, s, plan, cover, hero, dt),
        };
        self.leap.go(w, s, dir, &mut self.hands);
        let look = self.turn(s, look, dt);
        self.hands.steer(self.stick(s, dir), s.t);
        let mut i = self.hands.input(dt, look, s.t);
        if plan.aim == Aiming::Pointer {
            let mut p = std::mem::take(&mut self.pointer);
            p.point(&mut i, s, foe, self.off, |d| self.stick(s, d));
            self.pointer = p;
        }
        i
    }
    /// Merkt, ob die Figur auf ihn hört und ob sie vorankommt
    fn feel(&mut self, s: &Sight, dt: f32) {
        let moves = !s.halted && (s.want.length() > 0.1 || s.vel.length() > 0.3 || s.held);
        self.numb = if moves && s.hero.is_some() { 0.0 } else { self.numb + dt };
        if s.pos.distance(self.since.1) > 0.35 || s.want.length() < 0.5 {
            self.since = (s.t, s.pos);
        }
    }
    /// Nichts reagiert: Titelbild, Gespräch, Zwischenszene. Geduldige warten, alle drücken irgendwann
    fn wait(&mut self, s: &Sight) {
        if s.t < self.tap {
            return;
        }
        self.tap = s.t + self.rng.range(0.35, 1.1) + self.style.patient * self.rng.range(0.5, 3.0);
        let k = self.rng.f();
        // Reagiert lange nichts, hat er wohl aus Versehen ein Menü geöffnet und will wieder hinaus
        // Steht dabei die Zeit, ist es sicher eines
        let out = if s.halted { 0.8 } else { 0.35 };
        let what = if self.numb > 4.0 && self.rng.f() < out {
            "menu_back"
        } else if k < 0.62 {
            "use"
        } else if k < 0.80 {
            "menu_down"
        } else if k < 0.94 - self.style.patient * 0.1 {
            "skip"
        } else {
            "attack"
        };
        self.hands.tap(what, s.t, &mut self.rng);
    }
    /// Richtung in der Welt und wohin er dabei sieht
    #[allow(clippy::too_many_arguments)]
    fn walk(&mut self, w: &World, s: &Sight, plan: &Plan, cover: &Cover, hero: u32, dt: f32) -> (Vec3, Option<Vec3>) {
        let who = Walker { id: hero, t: s.t, drop: DROP };
        if let Some((yaw, pitch, until)) = self.gaze {
            if s.t < until {
                let (a, p) = (yaw, pitch.to_radians());
                return (Vec3::ZERO, Some(Vec3::new(a.sin() * p.cos(), p.sin(), a.cos() * p.cos())));
            }
            self.gaze = None;
        } else if self.numb < 0.3 && self.chance(self.style.pauses, dt) {
            self.gaze = Some((self.rng.range(0.0, TAU), self.rng.range(-8.0, 25.0), s.t + self.rng.range(0.6, 2.2)));
        }
        self.unstick(s);
        if let Some((d, until)) = self.aside {
            if s.t < until {
                return (d, None);
            }
            (self.aside, self.think) = (None, s.t);
        }
        if s.t >= self.think || self.aims.stale(s) {
            self.think = s.t + self.rng.range(0.7, 1.3);
            self.aims.choose(w, s, plan, cover, &self.style, &mut self.rng, (&mut self.way, who));
            self.plot(w, s, who);
        }
        let Some(a) = self.aims.now.clone() else { return (Vec3::ZERO, None) };
        if a.near(s.pos) && a.stop {
            if s.t > self.tap
                && let Some(act) = &a.act
            {
                self.tap = s.t + self.rng.range(0.45, 1.0);
                self.hands.tap(act, s.t, &mut self.rng);
            }
            // Davor stehen und es ansehen; ein kleiner Schritt darauf zu dreht auch die Figur
            let to = Vec3::new(a.at.x - s.pos.x, 0.0, a.at.z - s.pos.z);
            return (if to.length() > a.radius * 0.6 { to.normalize() } else { Vec3::ZERO }, Some(to));
        }
        if self.sprint {
            self.hands.hold("sprint", s.t);
        }
        self.follow(s)
    }
    /// Weg zum jetzigen Ziel berechnen und ans Ziel melden, ob es einen gibt
    fn plot(&mut self, w: &World, s: &Sight, who: Walker) {
        let Some(a) = self.aims.now.clone() else { return };
        if s.held || !s.grounded {
            return;
        }
        let (first, r) = (*self.began.get_or_insert((s.t, s.pos)), a.radius * 0.8);
        let p = self.way.to(w, who, s.pos, a.at, r);
        // Von hier führt keiner hin. Vom Anfang aus schon? Dann ist nicht das Ziel falsch, sondern diese Stelle
        let new = self.aims.known.get(&a.name).is_some_and(|k| k.open.is_none() && k.closed.is_none());
        if p.end == End::Closed && new && a.feet && self.way.to(w, who, first.1, a.at, r).end == End::There {
            self.aims.told(s, &a, End::There);
        }
        self.aims.told(s, &a, p.end);
        if p.end == End::Unknown {
            self.think = s.t + 8.0;
        }
        if self.rng.f() < 0.12 {
            self.sprint = self.rng.f() < self.style.sprint;
        }
        (self.path, self.leg) = (p.points, 0);
        if p.end == End::There {
            self.path.push(a.at);
        }
    }
    fn follow(&mut self, s: &Sight) -> (Vec3, Option<Vec3>) {
        let flat = |p: Vec3| Vec3::new(p.x - s.pos.x, 0.0, p.z - s.pos.z);
        while self.leg + 1 < self.path.len() && flat(self.path[self.leg]).length() < 0.55 {
            self.leg += 1;
        }
        // Am Ende eines Wegs, der nicht bis zum Ziel reicht, geht es weiter wie ohne Weg
        let more = |p: &Vec3| self.leg + 1 < self.path.len() || flat(*p).length() > 0.3;
        let Some(p) = self.path.get(self.leg).copied().filter(more) else {
            // Kein Weg: geradeaus auf das Ziel zu, vielleicht hilft ein Sprung
            self.leap.straight = true;
            let to = self.aims.now.as_ref().map_or(Vec3::ZERO, |a: &Aim| flat(a.at));
            return (to.normalize_or_zero(), Some(to));
        };
        let far = self.path.get((self.leg + 7).min(self.path.len() - 1)).copied().unwrap_or(p);
        (flat(p).normalize_or_zero(), Some(flat(far)))
    }
    /// Hängt fest: zur Seite, springen, benutzen, und den Weg dort künftig meiden
    fn unstick(&mut self, s: &Sight) {
        if s.t - self.since.0 < 1.1 || self.aside.is_some() || self.numb > 0.3 {
            return;
        }
        let to = self.path.get(self.leg).copied().unwrap_or(s.pos);
        self.way.shut(s.pos, to, s.t + 60.0);
        if self.leg > 0 {
            self.way.shut(self.path[self.leg - 1], to, s.t + 60.0);
        }
        let k = self.rng.f();
        if k < 0.4 {
            self.hands.tap("jump", s.t, &mut self.rng);
        } else if k < 0.7 {
            self.hands.tap("use", s.t, &mut self.rng);
        } else if k < 0.88 {
            // Geduckt weiter in dieselbe Richtung
            self.since.0 = s.t + 1.0;
            self.leap.duck(s.t);
            return;
        }
        let a = self.rng.range(0.0, TAU);
        self.aside = Some((Vec3::new(a.sin(), 0.0, a.cos()), s.t + self.rng.range(0.4, 0.9)));
    }
    /// Richtung der Welt als Stick, bezogen auf die Kamera
    fn stick(&self, s: &Sight, dir: Vec3) -> Vec2 {
        if dir.length_squared() < 1e-4 {
            return Vec2::ZERO;
        }
        let a = self.off.clamp(-70.0, 70.0).to_radians();
        let d = glam::Quat::from_rotation_y(a) * dir;
        let f = Vec3::new(s.view.x, 0.0, s.view.z).normalize_or(Vec3::NEG_Z);
        Vec2::new(d.x * -f.z + d.z * f.x, d.dot(f)).clamp_length_max(1.0)
    }
    /// Kamera nachführen, so schnell wie eine Hand
    fn turn(&mut self, s: &Sight, to: Option<Vec3>, dt: f32) -> Vec2 {
        let Some(to) = to.filter(|t| t.length() > 0.3) else { return Vec2::ZERO };
        let yaw = |v: Vec3| (-v.x).atan2(-v.z).to_degrees();
        let pitch = |v: Vec3| v.normalize().y.asin().to_degrees();
        let wrap = |a: f32| (a + 180.0).rem_euclid(360.0) - 180.0;
        let (dy, dp) = (wrap(yaw(to) - yaw(s.view)), pitch(to) - 7.0 - pitch(s.view));
        // Kleine Abweichungen stören niemanden
        let soft = |d: f32, free: f32| d.signum() * (d.abs() - free).max(0.0);
        let (y, p) = (soft(dy, 7.0) * 3.2, soft(dp, 9.0) * 1.6);
        Vec2::new(-y.clamp(-170.0, 170.0), -p.clamp(-60.0, 60.0)) * dt
    }
}
