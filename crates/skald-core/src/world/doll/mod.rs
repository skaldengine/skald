//! Figuren, die fallen: Beginn, Treffer an einzelnen Gliedern, Ende. Was in jedem Bild geschieht, steht in `live`.
mod hit;
mod live;
mod reel;
mod rise;
mod slack;

pub use hit::{HitDesc, Reaction};

use super::{Char, Entity, Event, Stir, World};
use crate::{
    anim::DollPlan,
    phys::{LimbDesc, LimbId, TieId},
};
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use serde::Deserialize;
use std::sync::Arc;

/// Was gerade mit der Figur geschieht
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fate {
    /// Fällt oder liegt, nur Muskeln und Schwerkraft
    Down,
    /// Steht und läuft weiter, einzelne Glieder geben nach
    Struck,
    /// Steht auf
    Rising,
    /// Geht ohne Aufstehen in die laufende Bewegung über
    Back,
}
#[derive(Clone)]
pub struct Doll {
    pub fate: Fate,
    plan: Arc<DollPlan>,
    limbs: Vec<LimbId>,
    ties: Vec<Option<TieId>>,
    /// So lange gibt jedes Teil noch nach
    until: Vec<f32>,
    /// Anteil der Physik an der Haltung jedes Teils
    share: Vec<f32>,
    /// Haltung, von der aus sich Finger, Zehen und Helm nicht mehr bewegen, oder die, von der aus sie aufsteht
    base: Vec<(Quat, Vec3)>,
    /// Sekunden seit Beginn, seit dem Stillstand und seit sie wieder Boden berührt
    time: f32,
    still: f32,
    /// Kraft der Muskeln jetzt und am Ende
    tone: f32,
    limp: f32,
    rise: Option<f32>,
    /// So lange dauert der Übergang in die Bewegung, und wo die Figur stand, als er begann
    blend: f32,
    from: Vec3,
    told: bool,
    /// Fängt sich mit den Händen ab
    catch: bool,
    /// Höhe des Bodens unter der Hüfte, und so lange ist sie schon dort unten
    floor: f32,
    low: f32,
    /// Rechnet nichts, solange alle Körper schlafen
    asleep: bool,
}

/// Wie eine Figur fällt
#[derive(Clone, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct FallDesc {
    /// Zusätzliche Geschwindigkeit des ganzen Körpers, m/s
    pub vel: Option<Vec3>,
    /// Stoß in Ns an einem Punkt
    pub impulse: Option<Vec3>,
    pub at: Option<Vec3>,
    /// Anfangs so viel Kraft in den Muskeln, 0 = sofort schlaff
    pub tone: Option<f32>,
    /// Kraft, die am Ende bleibt
    pub limp: Option<f32>,
    /// Fängt sich mit den Händen ab. Ohne Angabe: wenn am Ende Kraft bleibt, also nicht im Tod
    pub catch: Option<bool>,
    /// Steht so viele Sekunden nach dem Liegenbleiben wieder auf
    pub rise: Option<f32>,
}

impl World {
    /// Figur mit ihrem Bauplan, oder eine Meldung, warum sie nicht fallen kann
    fn figure(&mut self, id: u32) -> Result<Option<(usize, Arc<DollPlan>)>> {
        let Some(i) = self.index(id) else { return Ok(None) };
        let c = self.entities[i].char.as_ref().context("only characters can fall")?;
        let plan = self.chars.get(&c.name).map(|k| k.doll.clone()).context("this character is not loaded")?;
        Ok(Some((i, plan)))
    }
    /// Umfallen, sterben, geworfen werden
    pub fn fall(&mut self, id: u32, d: &FallDesc) -> Result<()> {
        let Some((i, plan)) = self.figure(id)? else { return Ok(()) };
        // Vom Tier fällt sie mit dessen Schwung, den haben ihre Glieder schon
        if self.unseat(id, Vec3::ZERO)
            && let Some(c) = &mut self.entities[i].char
        {
            c.want = Vec3::ZERO;
        }
        let down = self.entities[i].char.as_ref().and_then(|c| c.doll.as_ref()).is_some_and(|x| x.fate == Fate::Down);
        if !down {
            self.stand_limbs(i, plan.clone(), Fate::Down, &vec![true; plan.parts.len()]);
        }
        let Self { entities, phys, events, .. } = self;
        let scale = entities[i].scale.x;
        let c = entities[i].char.as_mut().unwrap();
        c.attack = None;
        c.let_go();
        c.unhand(false);
        let r = &c.desc.ragdoll;
        let x = c.doll.as_mut().unwrap();
        x.tone = d.tone.unwrap_or(0.55).clamp(0.0, 2.0) * r.power;
        x.limp = d.limp.unwrap_or(r.limp) * r.power;
        x.rise = d.rise.or(r.rise);
        x.catch = d.catch.unwrap_or(x.limp > 0.0) && x.tone > 0.0;
        x.low = 0.0;
        (x.still, x.told, x.asleep) = (0.0, false, false);
        if let Some(v) = d.vel {
            // Oben etwas schneller als unten, dann dreht sie sich im Flug
            let root = phys.limb(x.limbs[0]).map_or(Vec3::ZERO, |m| m.at.0);
            for (h, p) in x.limbs.iter().zip(&plan.parts) {
                let up = phys.limb(*h).map_or(0.0, |m| m.at.0.y - root.y);
                phys.throw_limb(
                    *h,
                    v * (1.0 + 0.22 * up.clamp(-0.6, 0.8)),
                    Vec3::Y.cross(v) * 0.12 * p.trunk as u32 as f32,
                );
            }
        }
        if let Some(j) = d.impulse {
            let at = d.at.unwrap_or(c.anim.global[plan.parts[0].bone].1);
            let k = plan.nearest(at, scale, &c.anim.global);
            // Der Rest des Körpers nimmt einen Teil sofort auf, sonst reißt es nur das eine Glied mit
            phys.hit_limb(x.limbs[k], j * 0.6, at, 14.0);
            let all = j * 0.4 / (c.desc.weight * scale.powi(3));
            x.limbs.iter().for_each(|h| phys.throw_limb(*h, all.clamp_length_max(12.0), Vec3::ZERO));
        }
        if !down {
            events.push(Event::Stir(Stir::Fall { who: id }));
            // Mit einem Tier stürzt, wer darauf sitzt, und steht wieder auf
            if let Some(r) = self.rider(id) {
                let d = FallDesc { vel: Some(Vec3::Y * 1.2), rise: Some(0.8), ..Default::default() };
                return self.fall(r, &d);
            }
        }
        Ok(())
    }
    /// Treffer an einer Stelle: Nur dieses Glied gibt für `secs` Sekunden nach, die Figur bleibt auf den Beinen.
    pub fn knock_limb(&mut self, id: u32, mut at: Vec3, mut impulse: Vec3, secs: f32) -> Result<()> {
        if self.stagger(id, impulse, at) {
            return Ok(());
        }
        let Some((i, plan)) = self.figure(id)? else { return Ok(()) };
        let e = &self.entities[i];
        let (c, scale) = (e.char.as_ref().unwrap(), e.scale.x);
        let mut k = plan.nearest(at, scale, &c.anim.global);
        match c.doll.as_ref().map(|d| d.fate) {
            Some(Fate::Down) => {}
            Some(Fate::Rising | Fate::Back) => return Ok(()),
            state => {
                // Die Hüfte hält alles andere, sie kann nicht für sich nachgeben: Das nächste Teil spürt die Hälfte
                if k == 0 {
                    let Some(p) = plan.parts.get(1) else { return Ok(()) };
                    (k, at, impulse) = (1, c.anim.global[p.bone].1, impulse * 0.5);
                }
                let soft = plan.limb(k);
                if state.is_none() {
                    self.stand_limbs(i, plan.clone(), Fate::Struck, &soft);
                }
                let Self { entities, phys, .. } = self;
                let x = entities[i].char.as_mut().unwrap().doll.as_mut().unwrap();
                for (n, _) in soft.iter().enumerate().filter(|s| *s.1) {
                    if x.until[n] <= 0.0 {
                        phys.let_go(x.limbs[n], true);
                    }
                    x.until[n] = x.until[n].max(secs);
                }
            }
        }
        let Self { entities, phys, .. } = self;
        let x = entities[i].char.as_mut().unwrap().doll.as_mut().unwrap();
        x.asleep = false;
        phys.hit_limb(x.limbs[k], impulse, at, 11.0);
        Ok(())
    }
    /// Körper für alle Glieder aufstellen, wie sie gerade stehen und sich bewegen. `free`: die, die losgelassen sind
    fn stand_limbs(&mut self, i: usize, plan: Arc<DollPlan>, fate: Fate, free: &[bool]) {
        self.end_doll(i);
        let kind = {
            let c = self.entities[i].char.as_ref().unwrap();
            self.phys.rules.kind(&c.desc.ragdoll.material)
        };
        let Self { entities, phys, dt, .. } = self;
        let e = &mut entities[i];
        let (id, scale) = (e.id, e.scale.x);
        let c = e.char.as_mut().unwrap();
        let weight = c.desc.weight * scale.powi(3);
        let mut limbs = vec![];
        for (k, p) in plan.parts.iter().enumerate() {
            let (q, at) = c.anim.global[p.bone];
            let (vel, spin) = c.anim.moving(p.bone, dt.max(1e-3));
            limbs.push(phys.add_limb(&LimbDesc {
                id,
                bone: p.bone,
                part: k as u32,
                form: &p.form,
                at: (at, q),
                scale,
                mass: weight * p.mass,
                vel,
                spin,
                kind,
                led: !free[k],
            }));
        }
        let tie =
            |(k, p): (usize, &crate::anim::Part)| p.parent.map(|a| phys.tie_limb(limbs[a], limbs[k], &p.socket, scale));
        let ties = plan.parts.iter().enumerate().map(tie).collect();
        phys.rebind(id);
        let n = plan.parts.len();
        let down = (fate == Fate::Down) as u32 as f32;
        c.anim.worn = true;
        c.doll = Some(Box::new(Doll {
            fate,
            plan,
            limbs,
            ties,
            until: vec![0.0; n],
            share: vec![down; n],
            base: c.anim.global.clone(),
            time: 0.0,
            still: 0.0,
            tone: 1.0,
            limp: 0.05,
            rise: None,
            blend: rise::BLEND,
            from: e.pos,
            told: false,
            catch: false,
            floor: e.pos.y,
            low: 0.0,
            asleep: false,
        }));
    }
    /// Körper weg, die Animation führt wieder allein
    fn end_doll(&mut self, i: usize) {
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        if c.doll.take().is_some() {
            c.anim.worn = false;
            self.phys.drop_limbs(e.id);
        }
    }
    /// Sofort wieder auf den Beinen, ohne Bewegung
    pub fn stand(&mut self, id: u32) {
        if let Some(i) = self.index(id).filter(|i| self.entities[*i].char.is_some()) {
            self.end_doll(i);
            self.entities[i].char.as_mut().unwrap().anim.reset();
        }
    }
}
impl Char {
    /// Liegt oder fällt sie?
    pub fn is_down(&self) -> bool {
        self.doll.as_ref().is_some_and(|d| d.fate == Fate::Down)
    }
}
impl Entity {
    /// Nimmt diese Figur gerade am Gedränge der Stehenden teil?
    pub fn stands(&self) -> bool {
        self.visible && self.char.as_ref().is_some_and(|c| c.solid && !c.is_down())
    }
}
