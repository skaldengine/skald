use super::{
    Dev,
    cook::Cooked,
    files::{Art, Kind},
};
use crate::{session::Session, tools::types::renew};
use anyhow::Result;
use skald_core::script::gather;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Default)]
struct Outcome {
    errors: Vec<String>,
    world: bool,
}
impl Outcome {
    fn check(&mut self, r: Result<()>) {
        if let Err(e) = r {
            self.errors.push(format!("{e:#}"));
        }
    }
}

impl Dev {
    pub(super) fn install(&mut self, s: &mut Session, kinds: &BTreeSet<Kind>, cooked: Vec<Cooked>) -> Vec<String> {
        let _lists = s.e.a.hold_lists();
        let mut o = Outcome::default();
        for k in kinds {
            self.install_kind(s, k, &mut o);
        }
        let had = !cooked.is_empty();
        if had {
            self.install_art(s, cooked, &mut o);
        }
        o.world |= kinds.contains(&Kind::Anims) && s.error.is_some();
        if kinds.contains(&Kind::Materials) {
            o.world |= self.behind;
            for n in std::mem::take(&mut self.owed) {
                self.kitchen.start(Art::Model(n), s.e.a.cook.clone());
            }
        }
        let saved = std::mem::take(&mut self.saved);
        let plain = kinds.len() == 1 && kinds.contains(&Kind::World) && !had && !self.behind;
        if plain && self.quick(s, &saved).unwrap_or(false) {
            o.world = false;
        }
        if o.world {
            s.e.a.shelf.refresh();
            if !saved.is_empty() {
                s.e.game.replay.drop_tried();
            }
            let r = self.world(s);
            self.behind = r.is_err();
            if r.is_ok() {
                s.error = None;
            }
            o.check(r);
        }
        if o.world || kinds.contains(&Kind::Components) {
            let known = o.errors.join("\n");
            o.errors.extend(gather(&s.e.a.packs).failed.into_iter().filter(|f| !known.contains(&f[..])));
            if let Err(e) = renew(&s.e.a) {
                log::warn!("{e:#}");
            }
        }
        let broken = s.e.r.res.own.shelf.sound().is_err();
        if broken || kinds.contains(&Kind::Shader) || kinds.contains(&Kind::Materials) {
            o.check(s.e.r.res.misfit());
        }
        o.errors
    }
    fn install_kind(&mut self, s: &mut Session, k: &Kind, o: &mut Outcome) {
        match k {
            Kind::Shader => {
                let new = s.e.renew_shaders();
                self.stale = new.as_ref().err().map(|e| format!("{e:#}"));
                o.check(new);
            }
            Kind::Materials => {
                let new = self.materials(s);
                o.check(new.and_then(|_| s.e.game.world.borrow_mut().know_shaders(&s.e.a)));
            }
            Kind::Anims => o.check(s.e.game.world.borrow_mut().reload_anims(&s.e.a)),
            Kind::Sound => {
                let d = s.e.a.sounds();
                if let Some(x) = &mut s.e.audio {
                    x.load(&d);
                }
                o.check(s.e.a.speech().and_then(|l| s.e.game.world.borrow_mut().revoice(l)));
            }
            Kind::Components if o.world => {}
            Kind::Components if self.still || s.error.is_some() || !s.e.game.script.faults().is_empty() => {
                o.world = true
            }
            Kind::Components => o.check(s.e.game.script.renew()),
            Kind::Sim if o.world => {}
            Kind::Sim => o.check(self.sim(s)),
            Kind::Fabrics => (o.world, self.remade) = (true, true),
            Kind::World | Kind::Art(_) => o.world = true,
        }
    }
    fn install_art(&mut self, s: &mut Session, cooked: Vec<Cooked>, o: &mut Outcome) {
        let mut skinned = false;
        let road = s.e.game.world.borrow().scene.road.clone();
        for c in self.dressed(s, cooked, o) {
            match c {
                Cooked::Set(n, Ok(_)) if s.e.r.res.partial && !s.e.r.res.sets.contains_key(&n) => {}
                Cooked::Model(n, Ok(m)) if s.e.r.res.partial && !s.e.r.res.mesh_ids.contains_key(&n) => {
                    self.remade |= n != road;
                    s.e.a.models.insert(n, Arc::new(m.info));
                    o.world = true;
                }
                Cooked::Model(n, Err(e)) if s.e.r.res.partial && !s.e.r.res.mesh_ids.contains_key(&n) && n != road => {
                    log::warn!("{e:#}");
                }
                Cooked::Set(n, r) => {
                    o.check(r.and_then(|t| s.e.r.res.set(&n, &t)).and_then(|_| s.e.r.res.set_materials(&self.mats)))
                }
                Cooked::Model(n, r) => {
                    let new = r.and_then(|m| {
                        skinned |= !m.info.bones.is_empty();
                        s.e.a.models.insert(n.clone(), Arc::new(m.info.clone()));
                        s.e.r.res.mesh(&n, *m)?;
                        Ok(())
                    });
                    self.remade |= new.is_ok() && n != road;
                    o.world |= new.is_ok();
                    o.check(new);
                }
            }
        }
        if skinned {
            s.e.gpu.wait_idle();
            s.e.slots = Default::default();
            s.e.r.res.drop_skinned();
        }
        o.check(s.e.r.res.commit());
    }
    fn dressed(&mut self, s: &Session, mut cooked: Vec<Cooked>, o: &mut Outcome) -> Vec<Cooked> {
        let names = s.e.r.res.names();
        cooked.retain(|c| {
            let Cooked::Model(n, Ok(m)) = c else { return true };
            let Some(why) = names.lacks(n, &m.info.materials) else { return true };
            o.errors.push(why);
            self.owed.insert(n.clone());
            false
        });
        cooked
    }
    pub(super) fn grounds(&mut self, s: &mut Session) -> Result<()> {
        let mut all: BTreeMap<_, _> = self.mats.iter().filter(|m| !m.1.ground).cloned().collect();
        all.extend(s.e.a.materials()?.into_iter().filter(|m| m.1.ground));
        let all: Vec<_> = all.into_iter().collect();
        s.e.use_materials(&all)?;
        self.mats = all;
        Ok(())
    }
    fn materials(&mut self, s: &mut Session) -> Result<()> {
        let m = s.e.a.materials()?;
        if let Err(e) = s.e.use_materials(&m) {
            let _ = s.e.use_materials(&self.mats);
            return Err(e);
        }
        self.mats = m;
        Ok(())
    }
}
