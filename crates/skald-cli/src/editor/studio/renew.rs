//! Dieselbe Bühne mit neuen Werten: Materialien, Haltungen und Effekte wechseln, ohne dass sie neu entsteht.
use super::{Room, SETTLE, Studio, air, stage};
use anyhow::Result;
use skald_core::assets::Assets;
use skald_editor::{
    Editor,
    asset::{Asset, AssetKind},
    library::SIZE,
    preview::Want,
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
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return Ok(()) };
        let models = std::mem::take(&mut e.a.models);
        e.a = dress(a, &n.want, &n.size);
        e.a.models = models;
        stage::lend(&mut e.a, &self.lent)?;
        n.left = SETTLE;
        let m = e.a.materials()?;
        e.use_materials(&m)
    }
    /// Nur die Animationen sind andere
    pub(super) fn reanimate(&mut self, a: &Assets) -> Result<()> {
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return Ok(()) };
        let models = std::mem::take(&mut e.a.models);
        e.a = dress(a, &n.want, &n.size);
        e.a.models = models;
        stage::lend(&mut e.a, &self.lent)?;
        n.left = SETTLE;
        let r = e.game.world.borrow_mut().renew_anims(&e.a);
        self.strike();
        // Halb getippt ist kein Fehler, es gilt der letzte Stand
        r.inspect_err(|e| log::debug!("{e:#}")).or(Ok(()))
    }
    /// Nur die Effekte sind andere. Was fliegt, fliegt weiter
    pub(super) fn relight(&mut self, a: &Assets) -> Result<()> {
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return Ok(()) };
        let models = std::mem::take(&mut e.a.models);
        e.a = dress(a, &n.want, &n.size);
        e.a.models = models;
        stage::lend(&mut e.a, &self.lent)?;
        n.left = SETTLE;
        let mut w = e.game.world.borrow_mut();
        let r = w.know_effects(&e.a).and_then(|_| air::alone(&mut w, &n.want));
        r.inspect_err(|e| log::debug!("{e:#}")).or(Ok(()))
    }
    pub(super) fn again(&mut self) {
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return };
        n.pace.restart(&mut e.game.world.borrow_mut());
    }
    /// Die Figur in die gewünschte Haltung stellen
    pub(super) fn strike(&mut self) {
        let (Room::Open(e), Some(n)) = (&mut self.room, &self.now) else { return };
        let mut w = e.game.world.borrow_mut();
        let Some(id) = w.entities.iter().find(|e| e.char.is_some()).map(|e| e.id) else { return };
        let pose = n.want.pose.as_ref().map(|p| (p.clip.as_str(), p.t));
        if let Err(e) = w.mime(id, pose) {
            log::debug!("{e:#}");
        }
        w.breathe(0.0);
    }
}
/// So sieht ein Bild der Bibliothek darauf
pub(super) fn wish(asset: Asset, yaw: f32, pitch: f32) -> Want {
    Want { asset, pose: None, run: Default::default(), yaw, pitch, zoom: 1.0, size: SIZE * 2 }
}
pub(super) fn ball() -> Asset {
    Asset { kind: AssetKind::Material, name: "editor_studio_ball".into() }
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
