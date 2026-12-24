//! Dieselbe Bühne mit neuen Werten: Materialien, Haltungen und Effekte wechseln, ohne dass sie neu entsteht.
use super::{Room, SETTLE, Studio, air, stage};
use anyhow::Result;
use skald_core::{
    assets::Assets,
    world::{AttachTo, CharDesc},
};
use skald_editor::{
    Editor,
    asset::{Asset, AssetKind},
    library::SIZE,
    preview::{BALL, Want},
};
use skald_gpu::Gpu;
use stage::Size;

impl Studio {
    /// Ein Modell, eine Textur oder ein Shader ist anders. Davon hat das Studio eigene, die sonst niemand auswechselt
    pub fn outdated(&mut self) {
        self.old = true;
    }
    /// Veraltet: schließen. Will noch jemand etwas sehen, geht es gleich mit dem Neuen wieder auf
    pub(super) fn leave(&mut self, gpu: &Gpu, ed: &mut Editor) {
        if !self.old || matches!(self.room, Room::Opening(_)) {
            return;
        }
        self.old = false;
        let left = [self.now.take().and_then(|n| n.entry), self.build.take().and_then(|b| b.1)];
        left.into_iter().flatten().for_each(|e| ed.library.thumbs.again(e));
        if matches!(self.room, Room::Open(_)) {
            gpu.wait_idle();
        }
        (self.room, self.broken) = (Room::Closed, None);
        (ed.preview.shown, ed.preview.still) = (None, None);
    }
    /// Nur die Materialien sind andere
    pub(super) fn repaint(&mut self, a: &Assets) -> Result<()> {
        self.wear(a)?;
        self.reshade();
        let Room::Open(e) = &mut self.room else { return Ok(()) };
        let m = e.a.materials()?;
        e.use_materials(&m)
    }
    /// Die neuen Texte, mit denselben Modellen
    fn wear(&mut self, a: &Assets) -> Result<()> {
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return Ok(()) };
        let models = std::mem::take(&mut e.a.models);
        e.a = dress(a, &n.want, &n.size);
        e.a.models = models;
        stage::lend(&mut e.a, &self.lent)?;
        n.left = SETTLE;
        Ok(())
    }
    /// Geänderte Shader des Spiels, sobald der Editor sie geprüft hat. Taugen sie nichts, bleiben die alten
    pub(super) fn reshade(&mut self) {
        let Room::Open(e) = &mut self.room else { return };
        if self.shades[0] == self.shades[1] {
            return;
        }
        self.shades[0] = self.shades[1];
        if let Err(e) = e.renew_shaders() {
            log::debug!("{e:#}");
        }
    }
    /// Dieselbe Bühne soll etwas Neues zeigen. `stamp`: Stand von Text und Shadern
    pub(super) fn renew(&mut self, a: &Assets, w: &Want, stamp: u64) -> Result<()> {
        let Some(n) = &mut self.now else { return Ok(()) };
        if self.seen == stamp && n.want.trial == w.trial {
            return Ok(());
        }
        self.seen = stamp;
        n.want.trial.clone_from(&w.trial);
        match w.asset.kind {
            AssetKind::Material => self.repaint(a),
            AssetKind::Effect => self.relight(a),
            _ => self.reanimate(a),
        }
    }
    /// Nur die Animationen sind andere
    pub(super) fn reanimate(&mut self, a: &Assets) -> Result<()> {
        self.wear(a)?;
        let Room::Open(e) = &mut self.room else { return Ok(()) };
        let r = e.game.world.borrow_mut().renew_anims(&e.a);
        // Eine Waffe kann jetzt anders in der Hand liegen
        let mut w = e.game.world.borrow_mut();
        let all = w.entities.iter().filter_map(|e| Some((e.attach.as_ref()?, e.id)));
        let held = all.filter(|(a, _)| matches!(a.to, AttachTo::Hand(1))).map(|(a, id)| (a.parent, id));
        for (who, item) in held.collect::<Vec<_>>() {
            w.wield(who, item);
        }
        drop(w);
        self.strike();
        // Halb getippt ist kein Fehler, es gilt der letzte Stand
        r.inspect_err(|e| log::debug!("{e:#}")).or(Ok(()))
    }
    /// Nur die Effekte sind andere. Was fliegt, fliegt weiter
    pub(super) fn relight(&mut self, a: &Assets) -> Result<()> {
        self.wear(a)?;
        self.reshade();
        let (Room::Open(e), Some(n)) = (&mut self.room, &self.now) else { return Ok(()) };
        let mut w = e.game.world.borrow_mut();
        let r = w.know_effects(&e.a).and_then(|_| air::alone(&mut w, &n.want));
        r.inspect_err(|e| log::debug!("{e:#}")).or(Ok(()))
    }
    /// Genügen dieser Figur neue Texte? Modelle und Größe stehen fest, seit die Bühne entstand
    pub(super) fn wears(&self, a: &Assets, w: &Want) -> bool {
        let Room::Open(e) = &self.room else { return false };
        // Halb getippt ist kein Grund, neu zu bauen
        let Ok(d) = a.toml::<CharDesc>(&format!("characters/{}.toml", w.asset.name)) else { return true };
        let w = e.game.world.borrow();
        let Some(c) = w.entities.iter().find_map(|e| e.char.as_ref()) else { return false };
        let held = |d: &CharDesc| d.weapon.as_ref().map(|w| w.model.clone()).unwrap_or_default();
        d.model == c.desc.model && d.scale == c.desc.scale && held(&d) == held(&c.desc)
    }
    pub(super) fn again(&mut self) {
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return };
        n.pace.restart(&mut e.game.world.borrow_mut());
    }
    /// Die Figur in die gewünschte Haltung stellen
    pub(super) fn strike(&mut self) {
        let (Room::Open(e), Some(n)) = (&mut self.room, &self.now) else { return };
        let mut w = e.game.world.borrow_mut();
        let two = n.want.beside.as_ref().map(|b| &b.0);
        for (name, pose) in [(stage::IT, n.want.pose.as_ref()), (stage::BESIDE, two)] {
            let Some(id) = w.entities.iter().find(|e| e.char.is_some() && e.name == name).map(|e| e.id) else {
                continue;
            };
            if let Err(e) = w.mime(id, pose.map(|p| (p.clip.as_str(), p.t))) {
                log::debug!("{e:#}");
            }
        }
        w.breathe(0.0);
    }
}
/// So sieht ein Bild der Bibliothek darauf
pub(super) fn wish(asset: Asset, yaw: f32, pitch: f32) -> Want {
    let run = Default::default();
    Want { asset, pose: None, beside: None, run, yaw, pitch, zoom: 1.0, size: SIZE * 2, trial: None }
}
pub(super) fn ball() -> Asset {
    Asset { kind: AssetKind::Material, name: BALL.into() }
}
/// Eigene Dateien darüber legen, ohne die des Editors zu berühren
pub(super) fn dress(a: &Assets, w: &Want, s: &Size) -> Assets {
    let mut own = a.clone();
    let mut all = a.unsaved.all();
    all.extend(stage::texts(w, s, air::needs_thing(a, w)));
    own.unsaved = Default::default();
    own.unsaved.replace(all);
    own.height = None;
    own
}
