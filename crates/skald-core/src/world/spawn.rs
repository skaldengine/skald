//! Dinge entstehen und vergehen: aus einer Beschreibung in der Szene oder im Skript.
use super::{Body, Char, Entity, Look, Stance, World, kind::Kind};
use crate::{
    anim::Animator,
    phys::Flight,
    scene::{EntityDesc, bits, channels},
    traverse::{Cord, RopeDesc},
};
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Quat, Vec3};
use std::{collections::BTreeMap, sync::Arc};

impl World {
    pub fn spawn(&mut self, d: &EntityDesc) -> Result<u32> {
        ensure!(
            d.model.is_empty() || self.models.contains_key(&d.model),
            "Model '{}' is not loaded. Add it to preload in game.toml.",
            d.model
        );
        let id = self.add(&d.name, &d.model);
        // Nichts Halbes stehen lassen
        self.furnish(id, d).inspect_err(|_| self.remove(id))?;
        self.remember_spawned(id, d);
        if let Some(b) = &mut self.others.births {
            b.push((id, Box::new(d.clone())));
        }
        Ok(id)
    }
    /// Dem neuen, letzten Ding alles geben, was die Beschreibung verlangt
    fn furnish(&mut self, id: u32, d: &EntityDesc) -> Result<()> {
        let i = self.entities.len() - 1;
        if !d.paint.is_empty() || !d.shade.is_empty() {
            self.check_paint(d)?;
            self.entities[i].paint = (!d.paint.is_empty()).then(|| Arc::new(d.paint.clone()));
        }
        self.check_light(d)?;
        check_plane(d)?;
        self.entities[i].describe(d);
        self.dress2(id, d)?;
        if !d.parts.is_empty() {
            self.entities[i].parts = Some(Arc::new(d.parts.clone()));
            self.unwired.push(id);
        }
        if d.ground {
            self.entities[i].pos.y += self.ground(d.pos.x, d.pos.z);
        }
        if let Some(n) = &d.character {
            self.embody(i, n, d)?;
        }
        if let Some(r) = &d.rope {
            self.entities[i].hang_rope(r)?;
        }
        if d.car.is_some() {
            self.motorize(id, d)?;
            return self.start_effect(id);
        }
        let e = &mut self.entities[i];
        e.prev = e.xform();
        if let Some(b) = &d.boat {
            e.boat = Some(Arc::new(b.clone()));
            self.phys.launch(id, b, e.pos, e.rot, e.scale.x)?;
        }
        if let Some(c) = &d.collider {
            e.body = Some(Body {
                desc: Arc::new(c.clone()),
                mass: d.mass,
                on: false,
                at: Default::default(),
                rode: Default::default(),
            });
            self.collider(id, true)?;
        }
        self.start_effect(id)
    }
    /// Ein Ding entfernen, samt dem, was an ihm hängt
    pub fn remove(&mut self, id: u32) {
        self.remove_all(&[id]);
    }
    /// Leeres Ding anhängen
    pub(crate) fn add(&mut self, name: &str, model: &str) -> u32 {
        let id = self.new_id();
        self.entities.push(Entity {
            id,
            name: name.into(),
            model: model.into(),
            pos: Vec3::ZERO,
            rot: Quat::IDENTITY,
            scale: Vec3::ONE,
            prev: Mat4::IDENTITY,
            shown: false,
            snow: -1.0,
            wet: 0.0,
            glow: 0.0,
            tint: [1.0, 1.0, 1.0, 0.0],
            dirt: 0.0,
            dirt_color: crate::scene::MUD,
            paint: None,
            shade: None,
            variation: 0.5,
            dissolve: 0.0,
            visible: true,
            wind: false,
            rt: true,
            rt_detail: 1.0,
            unseen: false,
            held: None,
            far: 0.0,
            tags: vec![],
            light: None,
            channels: 1,
            mark: 0,
            scars: 0,
            fire: None,
            effect: None,
            sprite: None,
            body2: None,
            char: None,
            bond: Default::default(),
            body: None,
            decals: Default::default(),
            breaks: true,
            falls: 0.0,
            boat: None,
            plane: None,
            origin: None,
            row: None,
            climb: None,
            ladder: None,
            sound: None,
            rope: None,
            soak: [0.0; 2],
            parts: None,
            saved: None,
        });
        id
    }
    /// Andere Materialien für ein Ding, das schon steht
    pub fn repaint(&mut self, id: u32, paint: BTreeMap<String, String>) -> Result<()> {
        let Some(e) = self.get(id) else { return Ok(()) };
        self.check_paint(&EntityDesc { model: e.model.clone(), paint: paint.clone(), ..Default::default() })?;
        self.get_mut(id).unwrap().paint = (!paint.is_empty()).then(|| Arc::new(paint));
        Ok(())
    }
    /// Kann dieses Ding so leuchten und beleuchtet werden?
    pub(super) fn check_light(&self, d: &EntityDesc) -> Result<()> {
        let at = if d.name.is_empty() { &d.model } else { &d.name };
        channels(&d.channels, at)?;
        let Some(l) = &d.light else { return Ok(()) };
        l.check(&format!("light of '{at}'"), !d.model.is_empty() && d.character.is_none(), &self.pictures)
    }
    /// Gibt es die Materialien, die `paint` tauscht, und die Werte aus `shade`?
    pub(crate) fn check_paint(&self, d: &EntityDesc) -> Result<()> {
        let of_char = d.character.as_ref().and_then(|c| self.chars.get(c)).map(|k| &k.desc.model);
        let model = of_char.filter(|_| d.model.is_empty()).unwrap_or(&d.model);
        let Some(m) = self.models.get(model) else { return Ok(()) };
        for (from, to) in &d.paint {
            ensure!(
                m.materials.contains(from),
                "paint: model '{model}' has no material '{from}'. Available: {:?}",
                m.materials
            );
            ensure!(self.materials.contains(to), "paint: material '{to}' is missing in materials.toml");
        }
        self.check_shade(model, Some(&d.paint), &d.shade)
    }
    /// Aus dem Ding eine Figur machen, mit ihrer Waffe in der Hand
    fn embody(&mut self, i: usize, n: &str, d: &EntityDesc) -> Result<()> {
        let kind = self
            .chars
            .get(n)
            .with_context(|| {
                let names: std::collections::BTreeSet<_> = self.chars.keys().collect();
                format!("characters/{n}.toml is missing. Available: {names:?}")
            })?
            .clone();
        let desc = kind.desc.clone();
        let mut char = Char::new(n, kind, d.rot[0])?;
        let e = &mut self.entities[i];
        if let Some(f) = &mut char.face {
            f.seed(e.id as u64);
        }
        if e.model.is_empty() {
            e.model = desc.model.clone();
        }
        e.scale *= desc.scale;
        e.char = Some(Box::new(char));
        let id = e.id;
        if let Some(w) = &desc.weapon
            && !w.model.is_empty()
        {
            let name = if d.name.is_empty() { String::new() } else { format!("{}_waffe", d.name) };
            let model = w.model.clone();
            let item = self.spawn(&EntityDesc { name, model, glow: 1.0, snow: 0.0, ..Default::default() })?;
            self.wield(id, item);
        }
        Ok(())
    }
}
/// Flügel brauchen etwas, das fliegen kann, und eine Leiter Sprossen
pub(super) fn check_plane(d: &EntityDesc) -> Result<()> {
    if let Some(l) = &d.ladder {
        l.check()?;
    }
    let Some(p) = &d.plane else { return Ok(()) };
    let loose = d.collider.is_some() && d.mass > 0.0;
    ensure!(loose || d.boat.is_some(), "plane: the entity needs `mass` and a `collider`, or a `boat` to float on");
    p.check()
}
impl Entity {
    /// Ein Seil: seine Figur ist ein freier Körper, der an der Kette liegt
    fn hang_rope(&mut self, r: &RopeDesc) -> Result<()> {
        let (at, scale) = (self.pos, self.scale.x);
        let long = self
            .char
            .as_ref()
            .and_then(|c| c.anim.rig.long())
            .context("rope: the entity needs a character with `body`, a chain of bones that the rope can move")?;
        self.rope = Some(Box::new(Cord::new(r.clone(), at, long * scale)));
        Ok(())
    }
    /// Einfache Werte aus der Beschreibung übernehmen
    pub(super) fn describe(&mut self, d: &EntityDesc) {
        (self.pos, self.rot, self.scale) = (d.pos, d.quat(), d.scale.vec());
        (self.snow, self.glow, self.tint) = (d.snow, d.glow, d.tint);
        (self.dirt, self.dirt_color) = (d.dirt, d.dirt_color);
        (self.visible, self.wind, self.far) = (d.visible, d.wind, d.far);
        (self.rt, self.rt_detail) = (d.rt, d.rt_detail);
        self.shade = (!d.shade.is_empty()).then(|| Arc::new(d.shade.clone()));
        (self.breaks, self.falls) = (d.breaks, d.falls);
        (self.light, self.fire) = (d.light.clone(), d.fire.clone());
        self.effect = d.effect.as_ref().map(|e| e.at());
        self.plane = d.plane.as_ref().map(|p| Box::new(Flight::new(Arc::new(p.clone()))));
        (self.channels, self.mark) = (bits(&d.channels), d.mark);
        (self.tags, self.origin) = (d.tags.clone(), d.origin.clone());
        (self.climb, self.ladder, self.sound) = (d.climb, d.ladder.clone(), d.sound.clone());
    }
}
impl Char {
    /// Figur in Grundhaltung. `n` ist der Name ihrer Datei.
    fn new(n: &str, Kind { desc, clips, acts, rig, moves, own, face, .. }: Kind, yaw: f32) -> Result<Self> {
        let bone = |b: &str| rig.bone(b).with_context(|| format!("characters/{n}.toml: there is no bone '{b}'"));
        let hurt = desc.hurt.iter().map(|s| Ok((bone(&s.0)?, bone(&s.1)?, s.2))).collect::<Result<_>>()?;
        let mut anim = Animator::new(rig.clone(), clips.0[&desc.idle].clone());
        anim.dress(&desc.cloth);
        anim.hang(&desc.spring);
        anim.breath.deep = desc.breath;
        anim.life.desc = desc.life;
        anim.wear_own(own);
        let hung = desc.weapon.as_ref().map_or([None; 2], |w| [w.sheath.as_deref(), w.sling.as_deref()]);
        anim.side.things.sheath = hung[0].map(bone).transpose()?;
        anim.side.things.sling = hung[1].map(bone).transpose()?;
        if let Some(m) = &moves {
            anim.set_source(Some(m.start()), 0.0);
            anim.motion().shape(m.body);
        } else if clips.has_bones() && rig.human() {
            anim.motion();
            let idle = anim.base.clone();
            anim.rest_on(&idle, 0.0);
        }
        Ok(Self {
            name: n.into(),
            clips,
            acts,
            last_act: None,
            anim,
            want: Vec3::ZERO,
            vel: Vec3::ZERO,
            vy: 0.0,
            gravity: Char::GRAVITY,
            low: 1.0,
            accel: desc.accel,
            yaw,
            heading: None,
            grounded: true,
            look: Look::None,
            root_scale: 1.0,
            mount: None,
            attack: None,
            solid: true,
            sinks: false,
            hurtable: true,
            stance: Stance::default(),
            frozen: false,
            travel: None,
            marks: Default::default(),
            ties: vec![],
            reel: 0.0,
            pair: 0,
            stow: 0.0,
            led: None,
            slip: Vec3::ZERO,
            key_light: 1.0,
            hurt,
            doll: None,
            slack: vec![],
            face: face.map(|k| Box::new(crate::face::Face::new(k, |n| rig.bone(n)))),
            desc,
        })
    }
}
