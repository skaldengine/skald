//! Was der Testspieler in einem Bild wahrnimmt: seine Figur, seine Anzeige, die Kamera, die Gegner.
use super::plan::Plan;
use glam::{Vec2, Vec3};
use skald_core::{
    script::Script,
    world::{Entity, World},
};

/// Alle so vielen Bilder liest er die Anzeige ab, das Lesen kostet Zeit
const GLANCE: usize = 6;

#[derive(Clone, Debug, Default)]
pub struct Sight {
    pub hero: Option<u32>,
    pub pos: Vec3,
    pub vel: Vec3,
    /// Senkrechte Geschwindigkeit
    pub rise: f32,
    /// Wohin das Skript die Figur laufen lassen will
    pub want: Vec3,
    pub grounded: bool,
    /// Die Zeit des Spiels steht: Pause, Tagebuch, Menü. Die Figur sieht dann noch aus, als liefe sie
    pub halted: bool,
    clock: f64,
    /// Hängt, klettert, schwimmt, reitet
    pub held: bool,
    pub clip: String,
    pub radius: f32,
    pub height: f32,
    pub eye: Vec3,
    pub view: Vec3,
    pub fov: f32,
    pub hp: Option<f32>,
    pub max: f32,
    pub foe: Option<f32>,
    /// Am meisten und am wenigsten, was der Gegner je hatte
    pub worn: Option<[f32; 2]>,
    pub fight: Option<bool>,
    pub stamina: Option<f32>,
    /// Hier trifft ihn gleich etwas: die Richtung hinaus, null heißt ausweichen, egal wohin
    pub danger: Option<Vec3>,
    pub won: bool,
    /// Uhr des Laufs, über Szenen hinweg
    pub t: f32,
    pub frame: usize,
    pub scene: String,
}
impl Sight {
    pub fn new() -> Self {
        Self { max: 100.0, radius: 0.35, height: 1.8, ..Default::default() }
    }
    pub fn look(&mut self, w: &World, plan: &Plan, dt: f32) {
        self.t += dt;
        self.frame += 1;
        self.halted = w.time == self.clock;
        self.clock = w.time;
        if self.scene != w.scene_name {
            (self.scene, self.hero) = (w.scene_name.clone(), None);
        }
        (self.eye, self.view, self.fov) = (w.cam.pos, (w.cam.target - w.cam.pos).normalize_or(Vec3::NEG_Z), w.cam.fov);
        if self.hero.is_none_or(|h| w.get(h).is_none()) {
            self.hero = hero(w, plan);
        }
        let Some((e, c)) = self.hero.and_then(|h| w.get(h)).and_then(|e| Some((e, e.char.as_ref()?))) else { return };
        (self.pos, self.vel, self.want, self.grounded) = (e.pos, c.vel, c.want, c.grounded);
        self.rise = c.vy;
        self.held = c.travel.as_ref().is_some_and(|t| t.attached()) || c.mount.is_some();
        self.clip = c.anim.current().map(|c| c.0.to_string()).unwrap_or_default();
        (self.radius, self.height) = (c.desc.radius * e.scale.x, c.desc.height * e.scale.y);
    }
    /// Anzeige ablesen. Fehler in den Ausdrücken zählen als „nicht zu sehen“: vieles gibt es erst später im Spiel
    pub fn read(&mut self, s: &Script, plan: &Plan) {
        if !self.frame.is_multiple_of(GLANCE) {
            return;
        }
        let ask = |c: &Option<String>| c.as_ref().and_then(|c| s.ask(c).ok());
        let num = |c: &Option<String>| ask(c).and_then(|v| v.as_f64()).map(|v| v as f32);
        self.hp = num(&plan.probe.hp);
        self.max = num(&plan.probe.max).unwrap_or(self.max.max(self.hp.unwrap_or(0.0)));
        self.foe = num(&plan.probe.foe);
        if let Some(f) = self.foe {
            let [most, least] = self.worn.unwrap_or([f, f]);
            self.worn = Some([most.max(f), least.min(f)]);
        }
        self.fight = ask(&plan.probe.fight).and_then(|v| v.as_bool());
        self.stamina = num(&plan.probe.stamina);
        self.danger = ask(&plan.probe.danger).and_then(|v| match v {
            serde_json::Value::Bool(b) => b.then_some(Vec3::ZERO),
            v => serde_json::from_value::<[f32; 3]>(v).ok().map(Vec3::from),
        });
        self.won |= ask(&plan.won).is_some_and(|v| v != serde_json::Value::Null && v != false);
    }
    /// Ist diese Stelle im Bild und nichts davor? `wide`: Seitenverhältnis des Bilds
    pub fn sees(&self, w: &World, p: Vec3) -> bool {
        let to = p - self.eye;
        let right = self.view.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(self.view);
        let (z, tan) = (to.dot(self.view), (self.fov.to_radians() * 0.5).tan());
        if z < 0.05 || to.dot(right).abs() > z * tan * 16.0 / 9.0 || to.dot(up).abs() > z * tan {
            return false;
        }
        let d = to.length();
        w.phys.ray(self.eye, to, d, w.height.as_deref()).is_none_or(|h| h.dist > d - 0.6)
    }
    /// Diese Stelle auf dem Bild, bei 1920 × 1080
    pub fn on_screen(&self, p: Vec3) -> Option<Vec2> {
        let right = self.view.cross(Vec3::Y).normalize_or(Vec3::X);
        let (to, up) = (p - self.eye, right.cross(self.view));
        let k = 540.0 / (self.fov.to_radians() * 0.5).tan() / to.dot(self.view).max(0.05);
        let at = Vec2::new(960.0 + to.dot(right) * k, 540.0 - to.dot(up) * k);
        (to.dot(self.view) > 0.05).then(|| at.clamp(Vec2::ZERO, Vec2::new(1919.0, 1079.0)))
    }
    pub fn chest(&self) -> Vec3 {
        self.pos + Vec3::Y * self.height * 0.7
    }
}
/// Figur des Spielers: die genannte, eine mit üblichem Namen oder die, auf die die Kamera blickt
pub fn hero(w: &World, plan: &Plan) -> Option<u32> {
    let is = |id: &u32| w.get(*id).is_some_and(|e| e.char.is_some());
    if let Some(n) = &plan.hero {
        return w.find(n).filter(is);
    }
    let known = ["hero", "held", "player", "wanderer"].iter().find_map(|n| w.find(n).filter(is));
    let dir = (w.cam.target - w.cam.pos).normalize_or(Vec3::NEG_Z);
    let off = |e: &&Entity| (e.pos + Vec3::Y - w.cam.pos).cross(dir).length();
    let chars = w.entities.iter().filter(|e| e.char.is_some() && e.visible);
    known.or_else(|| chars.min_by(|a, b| off(a).total_cmp(&off(b))).map(|e| e.id))
}
