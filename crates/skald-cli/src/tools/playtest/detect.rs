//! Der Aufpasser: sieht jedem Bild zu und meldet, was einem Menschen den Spaß verdirbt. Er drückt nichts.
use super::{
    finding::{Finding, Kind},
    plan::Limits,
    player::Player,
    sight::Sight,
};
use glam::{Vec2, Vec3};
use skald_core::{
    input::Input,
    world::{Event, World},
};
use std::collections::BTreeMap;

/// So viele Bilder nach dem letzten Schritt sieht man einen Sturz am besten
const FALLING: usize = 12;
/// So viele Sekunden hat das Spiel, einen Gestürzten zurückzubringen
const CAUGHT: f32 = 10.0;

#[derive(Default)]
pub struct Watch {
    pub found: Vec<Finding>,
    /// Der Rest des Laufs wäre vergebens
    pub over: bool,
    pub deaths: Vec<(String, Vec3, f32)>,
    /// Schaden und Heilung
    pub hurt: f32,
    pub healed: f32,
    hp: Option<f32>,
    /// Wo er zuletzt sicher stand und der höchste Punkt, seit er den Boden verließ
    stood: (Vec3, usize),
    top: Option<f32>,
    /// Ein Sturz, bei dem sich noch zeigen muss, ob das Spiel ihn auffängt
    fell: Option<Finding>,
    last: Vec3,
    stuck: (f32, Vec3),
    cam: f32,
    eventful: (f32, usize),
    /// Wann der Held jeden anderen zuletzt im Bild hatte
    saw: BTreeMap<u32, f32>,
    scene: String,
    entered: f32,
}
impl Watch {
    fn tell(&mut self, s: &Sight, kind: Kind, about: &str, text: String) {
        self.tell_at(s, s.pos, kind, about, text);
    }
    /// `at`: wo der Fehler sitzt, wenn das nicht dort ist, wo der Held gerade steht
    fn tell_at(&mut self, s: &Sight, at: Vec3, kind: Kind, about: &str, text: String) {
        self.keep(self.finding(s, at, kind, about, text));
    }
    fn finding(&self, s: &Sight, at: Vec3, kind: Kind, about: &str, text: String) -> Finding {
        let show = if kind == Kind::FellOut { self.stood.1 + FALLING } else { s.frame };
        let (scene, hero, about) = (s.scene.clone(), s.pos, about.into());
        Finding { kind, scene, at, hero, text, frame: s.frame, show, t: s.t, about }
    }
    /// Jeder Fehler einmal je Lauf
    fn keep(&mut self, f: Finding) {
        if !self.found.iter().any(|o| o.same(&f)) {
            self.found.push(f);
        }
    }
    pub fn frame(&mut self, w: &World, s: &Sight, i: &Input, p: &Player, l: &Limits) {
        if self.scene != s.scene {
            self.scene = s.scene.clone();
            (self.fell, self.last) = (None, s.pos);
            (self.top, self.stuck, self.cam, self.entered) = (None, (s.t, s.pos), 0.0, s.t);
            self.eventful.0 = s.t;
            self.saw.clear();
        }
        self.numb(s, p, l);
        self.quiet(w, s, l);
        if s.hero.is_none() {
            return;
        }
        self.life(s, l);
        self.fall(s, l);
        // Wer herausgefallen ist, steht dort, wo niemand stehen soll: was er da erlebt, ist kein eigener Fehler
        if self.fell.is_some() {
            return;
        }
        // Ohne Weg läuft er gegen die nächste Wand. Das meldet schon `ways`
        if p.aims.blocked() {
            self.stuck = (s.t, s.pos);
        } else {
            self.stuck(s, i, l);
        }
        self.camera(w, s, p, l);
        self.hits(w, s, l);
    }
    fn numb(&mut self, s: &Sight, p: &Player, l: &Limits) {
        if p.numb > l.numb && s.t - self.entered > l.numb {
            let text = format!("For {:.0} s neither the stick nor any button had an effect.", l.numb);
            self.tell(s, Kind::NoControl, "", text);
            self.over = true;
        }
    }
    /// Leben: Schaden, Heilung, Tod
    fn life(&mut self, s: &Sight, l: &Limits) {
        let Some(hp) = s.hp else { return };
        let old = self.hp.replace(hp).unwrap_or(hp);
        if hp < old {
            self.hurt += old - hp;
        } else if old > 0.0 {
            self.healed += hp - old;
        }
        if hp <= 0.0 && old > 0.0 {
            self.deaths.push((s.scene.clone(), s.pos, s.t));
            let here = self.deaths.iter().filter(|d| d.0 == s.scene && d.1.distance(s.pos) < 15.0).count();
            if here >= l.deaths as usize {
                self.tell(s, Kind::TooHard, "", format!("{here} deaths within 15 m in one run."));
            }
        }
    }
    fn fall(&mut self, s: &Sight, l: &Limits) {
        if s.held {
            self.top = None;
            return;
        }
        if !s.grounded {
            self.top = Some(self.top.map_or(s.pos.y, |t| t.max(s.pos.y)));
        }
        let deep = self.top.map_or(0.0, |t| t - s.pos.y);
        // Auch wer noch fällt: unter manchem Loch kommt kein Boden mehr
        if deep > l.fall && (s.grounded || deep > l.fall * 4.0) {
            let text = format!("Fell {deep:.1} m and nothing caught it: no death, no way back.");
            let f = self.finding(s, self.stood.0, Kind::FellOut, "", text);
            (self.top, self.fell) = (None, self.fell.take().or(Some(f)));
        }
        // Stirbt er daran oder setzt ihn das Spiel zurück, gehört der Sturz dazu
        let jumped = self.last.distance(s.pos) > 3.0;
        self.last = s.pos;
        if jumped || s.hp.is_some_and(|h| h <= 0.0) {
            self.fell = None;
        }
        if let Some(f) = self.fell.take_if(|f| s.t - f.t > CAUGHT) {
            self.keep(f);
            self.over = true;
        }
        if s.grounded {
            (self.top, self.stood) = (None, (s.pos, s.frame));
        }
    }
    fn stuck(&mut self, s: &Sight, i: &Input, l: &Limits) {
        let trying = i.mv.length() > 0.4 && s.want.length() > 0.5;
        if !trying || s.held || s.pos.distance(self.stuck.1) > 0.8 {
            // Kurz loslassen zählt nicht als Pause
            if s.pos.distance(self.stuck.1) > 0.8 || s.want.length() < 0.1 && s.t - self.stuck.0 < 1.0 {
                self.stuck = (s.t, s.pos);
            }
            return;
        }
        if s.t - self.stuck.0 > l.stuck {
            let text = format!("Tried to walk for {:.0} s and did not get further than 0.8 m.", l.stuck);
            self.tell(s, Kind::Stuck, "", text);
            self.stuck = (s.t, s.pos);
        }
    }
    /// Zwischen Figur und Kamera steht etwas Festes, oder die Kamera ist unter der Erde
    fn camera(&mut self, w: &World, s: &Sight, p: &Player, l: &Limits) {
        // Zwischenszenen und Kletterwände stellen ihre eigene Kamera
        if p.numb > 0.0 || s.held {
            self.cam = 0.0;
            return;
        }
        let to = s.eye - s.chest();
        let blocked = w.phys.ray(s.chest(), to, to.length() - 0.05, None).is_some_and(|h| {
            // Durch Loses und durch Durchsichtiges sieht man hindurch, auch durch Grenzen, die nur Festkörper sind
            h.dist < to.length() - 0.05 && w.get(h.entity).is_some_and(|e| e.visible && !e.model.is_empty())
        });
        let under = w.height.is_some() && s.eye.y < w.ground(s.eye.x, s.eye.z) - 0.05;
        self.cam = if blocked || under { self.cam + w.dt.max(1.0 / 60.0) } else { 0.0 };
        if self.cam > l.camera {
            let what = if under { "is below the ground" } else { "has something solid between itself and the hero" };
            self.tell(s, Kind::CameraInWall, "", format!("The camera {what} for more than {:.1} s.", l.camera));
            self.cam = f32::MIN;
        }
    }
    fn hits(&mut self, w: &World, s: &Sight, l: &Limits) {
        let near = w.entities.iter().filter(|e| e.char.is_some() && e.visible && Some(e.id) != s.hero);
        for e in near.filter(|e| e.pos.distance(s.pos) < 40.0) {
            let tall = e.char.as_ref().map_or(1.8, |c| c.desc.height) * e.scale.y;
            if [0.3, 0.8].iter().any(|k| s.sees(w, e.pos + Vec3::Y * tall * k)) {
                self.saw.insert(e.id, s.t);
            }
        }
        for ev in w.witness.iter().flatten() {
            let Event::Hit { entity, target, .. } = ev else { continue };
            if Some(*target) != s.hero || self.hp.is_some_and(|h| h <= 0.0) {
                continue;
            }
            let unseen = s.t - self.saw.get(entity).copied().unwrap_or(self.entered);
            let Some(e) = w.get(*entity).filter(|_| unseen > l.unseen) else { continue };
            let (name, d) = (e.name.clone(), e.pos.distance(s.pos));
            let text =
                format!("Hit by '{name}' from {d:.1} m away, which had not been in the picture for {unseen:.1} s.");
            self.tell(s, Kind::UnfairHit, &name, text);
        }
    }
    /// Länger nichts Neues: kein Treffer, kein Satz, kein neuer Stand, keine Zone
    fn quiet(&mut self, w: &World, s: &Sight, l: &Limits) {
        let n = w.store.len() + w.zones.len();
        let loud = |e: &Event| {
            !matches!(e, Event::Anim { .. } | Event::Done { .. } | Event::Step { .. } | Event::Setting { .. })
        };
        if n != self.eventful.1 || w.witness.iter().flatten().any(loud) {
            self.eventful = (s.t, n);
        }
        if s.t - self.eventful.0 > l.quiet {
            self.tell(s, Kind::Quiet, "", format!("No fight, no word, nothing new for {:.0} s.", l.quiet));
            self.eventful.0 = s.t;
        }
    }
    /// Alle halbe Sekunde: Gibt es noch einen Weg?
    pub fn ways(&mut self, s: &Sight, p: &mut Player, plan: &super::plan::Plan) {
        const SURE: f32 = 30.0;
        let mut told = vec![];
        for (n, k) in &p.aims.known {
            if k.scene != s.scene || k.done.is_some() {
                continue;
            }
            if let (Some((t, _)), Some((from, _))) = (k.open, k.closed) {
                if s.t - from > SURE {
                    let away = Vec2::new(k.at.x - s.pos.x, k.at.z - s.pos.z).length();
                    told.push((Kind::Softlock, s.pos, n.clone(), format!(
                        "There was a way to '{n}' until second {t:.0}, from here there is none. It is {away:.0} m away."
                    )));
                }
            } else if k.given_up && k.open.is_none() {
                let at = k.at;
                told.push((
                    Kind::Unreachable,
                    at,
                    n.clone(),
                    format!(
                        "No way on foot leads to '{n}' at {:.1}, {:.1}, {:.1}. Everything reachable was searched.",
                        at.x, at.y, at.z
                    ),
                ));
            } else if k.given_up {
                let text = format!("Stood at '{n}' for {:.0} s, it never counted.", k.there);
                told.push((Kind::NoAnswer, k.at, n.clone(), text));
            }
        }
        for g in &plan.goal {
            if let (Some(most), Some(k)) = (g.within, p.aims.known.get(&g.name))
                && k.done.is_none()
                && k.begun > 0.0
                && s.t - k.begun > most
            {
                let text = format!("Did not reach '{}' within {most:.0} s.", g.name);
                told.push((Kind::TooLong, s.pos, g.name.clone(), text));
            }
        }
        for (kind, at, about, text) in told {
            self.over |= kind == Kind::Softlock;
            // Wer herausgefallen ist, findet auch keinen Weg mehr: das ist derselbe Fehler
            let fell = self.found.iter().any(|f| f.kind == Kind::FellOut && s.t - f.t < 90.0);
            if !(kind == Kind::Softlock && fell) {
                self.tell_at(s, at, kind, &about, text);
            }
        }
    }
}
