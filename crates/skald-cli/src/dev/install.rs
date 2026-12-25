//! Änderungen ins laufende Spiel bringen: Shader, Materialien, Klänge, Modelle, Texturen.
use super::{Dev, cook::Cooked, files::Kind};
use crate::{session::Session, tools::types::renew};
use anyhow::Result;
use skald_core::script::gather;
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
            s.e.a.shelf.refresh();
            let r = self.world(s);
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
        // Ein Shader, der seit dem Start kaputt ist, bleibt gemeldet, was immer sich sonst ändert
        let broken = s.e.r.res.own.shelf.sound().is_err();
        if broken || kinds.contains(&Kind::Shader) || kinds.contains(&Kind::Materials) {
            // Erst jetzt: Oft ändern sich beide zusammen
            o.check(s.e.r.res.misfit());
        }
        o.errors
    }
    fn install_kind(&mut self, s: &mut Session, k: &Kind, o: &mut Outcome) {
        match k {
            Kind::Shader => o.check(s.e.renew_shaders()),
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
            // Wird die Welt ohnehin neu gebaut, ist die Simulation schon dabei
            Kind::Sim if o.world => {}
            Kind::Sim => o.check(self.sim(s)),
            Kind::Fabrics => (o.world, self.remade) = (true, true),
            Kind::World | Kind::Art(_) => o.world = true,
        }
    }
    fn install_art(&mut self, s: &mut Session, cooked: Vec<Cooked>, o: &mut Outcome) {
        let mut skinned = false;
        // Die Straße führt der Editor selbst nach
        let road = s.e.game.world.borrow().scene.road.clone();
        for c in cooked {
            match c {
                // Gehört zu einer anderen Szene, die gerade nicht geladen ist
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
            // Verformbare Kopien gehören zum alten Netz
            s.e.gpu.wait_idle();
            s.e.slots = Default::default();
            s.e.r.res.drop_skinned();
        }
        o.check(s.e.r.res.commit());
    }
    fn materials(&mut self, s: &mut Session) -> Result<()> {
        let m = s.e.a.materials()?;
        if let Err(e) = s.e.use_materials(&m) {
            // Die alten können zu einem neuen Shader nicht mehr passen, zu beheben ist der erste Fehler
            let _ = s.e.use_materials(&self.mats);
            return Err(e);
        }
        self.mats = m;
        Ok(())
    }
}
