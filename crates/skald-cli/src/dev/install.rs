//! Änderungen ins laufende Spiel bringen: Shader, Materialien, Klänge, Modelle, Texturen.
use super::{Dev, cook::Cooked, files::Kind};
use crate::session::Session;
use anyhow::Result;
use std::{collections::BTreeSet, sync::Arc};

/// Was beim Einspielen herauskam
#[derive(Default)]
struct Outcome {
    errors: Vec<String>,
    /// Die Welt muss neu aufgebaut werden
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
    /// Rückgabe: Fehler, bei denen der alte Stand weiterläuft
    pub(super) fn install(&mut self, s: &mut Session, kinds: &BTreeSet<Kind>, cooked: Vec<Cooked>) -> Vec<String> {
        let mut o = Outcome::default();
        for k in kinds {
            self.install_kind(s, k, &mut o);
        }
        if !cooked.is_empty() {
            self.install_art(s, cooked, &mut o);
        }
        // Skript stand mit Fehler: neue Animationen können ihn behoben haben
        o.world |= kinds.contains(&Kind::Anims) && s.error.is_some();
        if o.world {
            let r = self.world(s);
            if r.is_ok() {
                s.error = None;
            }
            o.check(r);
        }
        o.errors
    }
    fn install_kind(&mut self, s: &mut Session, k: &Kind, o: &mut Outcome) {
        match k {
            Kind::Shader => o.check(s.e.r.pipelines.refresh().map(drop)),
            Kind::Materials => o.check(self.materials(s)),
            Kind::Anims => o.check(s.e.game.world.borrow_mut().reload_anims(&s.e.a)),
            Kind::Sound => {
                let d = s.e.a.sounds();
                if let Some(x) = &mut s.e.audio {
                    x.load(&d);
                }
            }
            Kind::World | Kind::Art(_) => o.world = true,
        }
    }
    fn install_art(&mut self, s: &mut Session, cooked: Vec<Cooked>, o: &mut Outcome) {
        let mut skinned = false;
        for c in cooked {
            match c {
                // Gehört zu einer anderen Szene, die gerade nicht geladen ist
                Cooked::Set(n, Ok(_)) if s.e.r.res.partial && !s.e.r.res.sets.contains_key(&n) => {}
                Cooked::Model(n, Ok(m)) if s.e.r.res.partial && !s.e.r.res.mesh_ids.contains_key(&n) => {
                    s.e.a.models.insert(n, Arc::new(m.info));
                    o.world = true;
                }
                Cooked::Set(n, r) => {
                    o.check(r.and_then(|t| s.e.r.res.set(&n, &t)).and_then(|_| s.e.r.res.set_materials(&self.mats)))
                }
                Cooked::Model(n, r) => {
                    let new = r.and_then(|m| {
                        skinned |= !m.info.bones.is_empty();
                        s.e.r.res.mesh(&n, &m)?;
                        s.e.a.models.insert(n, Arc::new(m.info.clone()));
                        Ok(())
                    });
                    o.world |= new.is_ok();
                    o.check(new);
                }
            }
        }
        if skinned {
            // Verformbare Kopien gehören zum alten Netz
            s.e.gpu.wait_idle();
            s.e.slots = Default::default();
            s.e.r.res.drop_skinned();
        }
        o.check(s.e.r.res.commit());
    }
    fn materials(&mut self, s: &mut Session) -> Result<()> {
        let m = s.e.a.materials()?;
        let scene = s.e.game.world.borrow().scene_name.clone();
        for n in s.e.a.needs(Some(&scene))?.sets {
            if !s.e.r.res.sets.contains_key(&n) {
                let t = s.e.a.set(&n)?;
                s.e.r.res.set(&n, &t)?;
            }
        }
        if let Err(e) = s.e.r.res.set_materials(&m).and_then(|_| s.e.r.res.commit()) {
            s.e.r.res.set_materials(&self.mats)?;
            s.e.r.res.commit()?;
            return Err(e);
        }
        self.mats = m;
        Ok(())
    }
}
