//! Effekte beginnen, ihren Dingen folgen lassen, anhalten.
use super::{AudioCmd, Entity, Ring, World};
use crate::{
    effects::Shape,
    fx::{FxDesc, Source},
    scene::EffectAt,
};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_render::Shade;

/// So viele Sekunden an einer Flamme zählt der Augenblick, in dem ein Effekt mit `ignites` beginnt
const SPLASH: f32 = 4.0;

impl World {
    /// Teilchen ausstoßen, deren Werte der Aufrufer nennt
    pub fn burst(&mut self, d: &FxDesc, n: u32) -> Result<()> {
        self.fx.burst(&self.effects, d, n)
    }
    /// Dasselbe für die Engine selbst: Ein kaputter Effekt im Spiel hält sie nicht auf
    pub(crate) fn puff(&mut self, d: &FxDesc, n: u32) {
        if let Err(e) = self.burst(d, n) {
            log::warn!("{e:#}");
        }
    }
    /// Effekt aus der Bibliothek beginnen. Mit `follow` gilt sein Ort relativ zu diesem Ding
    pub fn play_effect(&mut self, d: &EffectAt, follow: Option<u32>) -> Result<u32> {
        self.play_on(d, follow, None, Vec3::ZERO)
    }
    /// Dasselbe mit Tempo der Quelle und auf einer Oberfläche, die eine eigene Fassung haben kann
    pub fn play_on(&mut self, d: &EffectAt, follow: Option<u32>, on: Option<&str>, vel: Vec3) -> Result<u32> {
        let name = on.map_or_else(|| d.name.clone(), |s| self.effects.on(&d.name, s));
        let effect = self.effects.get(&name)?.clone();
        self.shades.known(effect.emitter.iter().map(|e| &e.shader), &d.values).with_context(|| name.clone())?;
        let id = self.new_id();
        let mut s = Source::new(id, effect, d.pos);
        (s.name, s.follow, s.vel) = (name, follow, vel);
        (s.offset, s.turn, s.rot) = (d.pos, d.quat(), d.quat());
        (s.scale, s.rate, s.tint, s.light) = (d.scale, d.rate, d.color, d.light);
        s.values.clone_from(&d.values);
        self.pursue(&mut s);
        if let Some(n) = s.effect.sound.clone() {
            let how = Ring {
                pos: Some(s.pos),
                vol: Some(n.vol),
                pitch: Some(0.94 + 0.12 * (id % 7) as f32 / 6.0),
                range: Some(n.range),
                ..Default::default()
            };
            self.audio.push(AudioCmd::Play { name: n.name, how });
        }
        let (hot, at) = (s.effect.ignites * s.scale, s.pos);
        self.fx.sources.push(s);
        self.scorch(at, hot, SPLASH);
        Ok(id)
    }
    /// Name der Oberfläche eines Dings, 0 = Gelände an der Stelle `at`
    pub fn matter(&self, id: u32, at: Vec3) -> String {
        let s = &self.book.surfaces;
        match self.get(id).and_then(|e| self.surface_of(s, e)) {
            Some(i) => s.get(i).name.clone(),
            None if id == 0 => self.soil_at(at),
            None => self.scene.sound.walls.clone(),
        }
    }
    /// Was das Ding aus seiner Beschreibung mitbringt, beginnt jetzt
    pub(super) fn start_effect(&mut self, id: u32) -> Result<()> {
        let Some(d) = self.get(id).and_then(|e| e.effect.clone()) else { return Ok(()) };
        self.play_effect(&d, Some(id)).map(drop)
    }
    /// Modelle, die ein Effekt wirft, fliegen weiter und prallen an der Welt ab
    pub(crate) fn fly_pieces(&mut self) {
        if self.fx.pieces.is_empty() {
            return;
        }
        let (wind, dt) = (self.wind(), self.dt);
        let Self { fx, phys, height, models, .. } = self;
        let feel = |p: Vec3, dir: Vec3, max: f32| phys.ray(p, dir, max, height.as_deref()).map(|h| (h.pos, h.normal));
        fx.pieces.step(dt, wind, &feel, &|n: &str| models.get(n).map(|m| (m.min, m.max)));
    }
    /// Quellen ziehen mit ihrem Ding um
    pub(crate) fn follow_effects(&mut self) {
        let mut all = std::mem::take(&mut self.fx.sources);
        all.iter_mut().for_each(|s| self.pursue(s));
        self.fx.sources = all;
    }
    fn pursue(&self, s: &mut Source) {
        let Some(e) = s.follow.and_then(|f| self.get(f)) else { return };
        // Quellen aus `fx:emitter` bleiben aufrecht, wie sie es immer taten
        s.pos = match &s.patch {
            Some(p) => e.pos + e.rot * p.at,
            None => e.pos + e.rot * (s.offset * if s.name.is_empty() { Vec3::ZERO } else { e.scale }),
        };
        if !s.name.is_empty() {
            s.rot = e.rot * s.turn;
        }
        s.hidden = !e.visible;
        if s.effect.flow.as_ref().is_some_and(|f| f.shape == Shape::Surface) {
            s.body = self.bulk(e);
        }
    }
    /// Mitte und halbe Kanten eines Dings in seinen eigenen Richtungen
    pub(crate) fn bulk(&self, e: &Entity) -> Option<(Vec3, Vec3)> {
        if let Some(c) = &e.char {
            // Das ruhende Modell breitet die Arme aus
            let (r, h) = (c.desc.radius, c.desc.height * 0.5);
            return Some((Vec3::Y * h * e.scale.y, Vec3::new(r, h, r) * e.scale));
        }
        let m = self.models.get(&e.model)?;
        Some(((m.min + m.max) * 0.5 * e.scale, (m.max - m.min) * 0.5 * e.scale.abs()))
    }
    /// Welche Feuer gleich strömen, entscheiden die Kameras. Unter einem Dach weht dort kaum Wind
    pub(crate) fn tend_flows(&mut self) {
        let most = self.desk.flows;
        self.fx.flows.most = most;
        if most == 0 {
            return;
        }
        let mut flows = std::mem::take(&mut self.fx.flows);
        flows.eyes.clear();
        flows.eyes.extend(self.cameras().map(|c| c.pos));
        flows.air(self.dt, &|p| {
            let covered = self.phys.ray(p, Vec3::Y, 25.0, None).is_some();
            let drafts = self.wind_at(p) - Vec3::new(1.6, 0.0, 0.7) * self.scene.env.wind;
            self.wind() * if covered { 0.08 } else { 1.0 } + drafts
        });
        self.fx.flows = flows;
    }
    /// Faktor für die Menge. `id` ist ein Effekt oder ein Ding, dem Effekte folgen
    pub fn effect_rate(&mut self, id: u32, rate: f32) {
        let of = |s: &&mut Source| s.id == id || s.follow == Some(id);
        self.fx.sources.iter_mut().filter(of).for_each(|s| s.rate = rate);
    }
    pub fn effect_color(&mut self, id: u32, color: [f32; 4]) {
        let of = |s: &&mut Source| s.id == id || s.follow == Some(id);
        self.fx.sources.iter_mut().filter(of).for_each(|s| s.tint = color);
    }
    /// Werte für die Shader des Spiels an diesem Effekt, an allen eines Dings oder an einer Spur
    pub fn effect_shade(&mut self, id: u32, new: &Shade) -> Result<()> {
        let hit = |own: u32, follow: Option<u32>| own == id || follow == Some(id);
        let mine = self.fx.shaders(hit);
        // Schon zu Ende: Dann ist nichts mehr zu ändern
        if !mine.is_empty() || self.fx.sources.iter().any(|s| hit(s.id, s.follow)) {
            self.shades.known(mine.iter(), new)?;
            self.fx.shade(hit, new);
        }
        Ok(())
    }
    pub fn stop_effect(&mut self, id: u32) {
        self.fx.stop(id);
        self.fx.sources.retain(|s| s.follow != Some(id));
    }
}
