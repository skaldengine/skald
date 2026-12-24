//! Effekte, die gerade laufen: Quellen von Teilchen, Klingenspuren, Blitze, Ringe. Jede Art hat ihre Datei, hier
//! laufen sie zusammen. Wie ein Effekt beschrieben wird, steht in `effects`, geflogen wird auf der Karte.
mod again;
mod bolt;
mod burst;
mod flow;
#[cfg(test)]
mod flow_tests;
mod homes;
mod hue;
mod lamps;
mod looks;
mod pieces;
mod ribbon;
mod ring;
mod source;
mod stock;
#[cfg(test)]
mod tests;
mod tracer;
mod trail;

pub use bolt::BoltDesc;
pub use burst::FxDesc;
pub use lamps::flown;
pub use ribbon::{beam, lane};
pub use ring::RingDesc;
pub use source::{Patch, Source};
pub use stock::Scenery;
pub use tracer::TracerDesc;
pub use trail::TrailDesc;

use crate::{effects::Library, scene::Rng};
use again::Again;
use bolt::Bolt;
use flow::Flows;
use glam::Vec3;
use lamps::Lamps;
use pieces::Pieces;
use ribbon::{Glow, Ribbon, is_real};
use ring::Ring;
use skald_render::{EffectBatch, EffectGust, EffectKind, EffectsView, OwnLook, RibbonVert};
use stock::Stock;
use tracer::Tracer;
use trail::Trail;

/// So viele Druckwellen spüren die Teilchen zugleich
const GUSTS: usize = 16;

pub struct Fx {
    trails: Vec<Trail>,
    bolts: Vec<Bolt>,
    rings: Vec<Ring>,
    tracers: Vec<Tracer>,
    pub sources: Vec<Source>,
    lamps: Lamps,
    /// Modelle, die Effekte werfen. Die Welt bewegt sie, sie weiß, woran sie abprallen
    pub pieces: Pieces,
    stock: Stock,
    /// Was in der Nähe wirklich strömt
    pub flows: Flows,
    again: Again,
    rng: Rng,
    /// Es geschieht gerade nur noch einmal, was schon zu sehen war
    pub muted: bool,
}
impl Default for Fx {
    fn default() -> Self {
        Self {
            trails: vec![],
            bolts: vec![],
            rings: vec![],
            tracers: vec![],
            sources: vec![],
            lamps: Lamps::default(),
            pieces: Pieces::default(),
            stock: Stock::default(),
            flows: Flows::default(),
            again: Again::default(),
            rng: Rng(99),
            muted: false,
        }
    }
}

impl Fx {
    /// `flat`: für eine 2D-Szene. Dort fliegen die Teilchen nicht auf der Karte, siehe [`Self::flying`]
    pub fn new(flat: bool) -> Self {
        let mut fx = Self::default();
        fx.stock.stays = flat;
        fx
    }
    pub fn trail(&mut self, id: u32, who: u32, d: TrailDesc) {
        if !self.muted && is_real(&[], &d.color) {
            self.trails.push(Trail::new(id, who, d));
        }
    }
    pub fn bolt(&mut self, d: BoltDesc) {
        let seed = (self.rng.range(0.0, 1.0) * 1e9) as u64;
        if !self.muted && is_real(&[d.from, d.to], &d.color) {
            self.bolts.push(Bolt::new(d, seed));
        }
    }
    pub fn tracer(&mut self, d: TracerDesc) {
        if !self.muted && is_real(&[d.from, d.to], &d.color) && d.len.is_finite() {
            self.tracers.push(Tracer::new(d));
        }
    }
    /// Zufall für Wirkungen, 0 bis 1. Er entscheidet nichts im Spiel
    pub fn chance(&mut self) -> f32 {
        self.rng.f()
    }
    pub fn ring(&mut self, d: RingDesc, floor: Option<Vec3>) {
        if !self.muted && is_real(&[d.pos], &d.color) {
            self.rings.push(Ring::new(d, floor));
        }
    }
    /// Quelle oder Spur beenden. Was schon fliegt, vergeht von selbst.
    pub fn stop(&mut self, id: u32) {
        self.sources.retain(|e| e.id != id);
        self.trails.iter_mut().filter(|t| t.id == id).for_each(|t| t.on = false);
    }
    /// Laufende Spuren und wem sie folgen
    pub fn trails(&self) -> Vec<(u32, u32)> {
        self.trails.iter().filter(|t| t.on).map(|t| (t.id, t.who)).collect()
    }
    /// Neue Lage der Klinge eintragen. Ohne Klinge endet die Spur
    pub fn sweep(&mut self, id: u32, blade: Option<(Vec3, Vec3)>) {
        if let Some(t) = self.trails.iter_mut().find(|t| t.id == id) {
            t.sweep(blade);
        }
    }

    /// Ein Bild weiter
    pub fn step(&mut self, l: &Library, dt: f32) {
        if self.muted {
            // Diese Funken flogen schon. Nur die Quellen altern mit und holen nach, was fehlte
            self.emit(l, dt);
            return self.again.step(true, self.stock.now, dt);
        }
        self.trails.retain_mut(|t| t.step(dt));
        self.bolts.retain_mut(|b| b.step(dt));
        self.rings.retain_mut(|r| r.step(dt));
        self.tracers.retain_mut(|t| t.step(dt));
        self.stock.step(dt);
        self.lamps.step(self.stock.now);
        if !self.stock.stays {
            self.flows.step(&self.sources, dt);
        }
        self.emit(l, dt);
        self.again.step(false, self.stock.now, dt);
    }
    /// Läuft etwas, oder fliegt noch, was früher entstand? Klingen, Blitze und Ringe zählen nicht
    pub fn busy(&self) -> bool {
        !self.sources.is_empty() || !self.pieces.is_empty() || !self.flows.is_empty() || self.stock.busy()
    }
    /// Teilchen, die leben. Geschätzt aus dem, was entstand
    pub fn count(&self) -> usize {
        self.stock.count()
    }
    /// Dinge, auf deren Oberfläche gerade etwas entsteht, aufsteigend
    pub fn things(&self) -> Vec<u32> {
        self.stock.things()
    }
    /// Was die Karte über Teilchen wissen muss
    pub fn view(&self, s: &Scenery) -> EffectsView {
        let flows = if self.flows.is_empty() { vec![] } else { self.flows.view(&self.own_gusts()) };
        let mut gusts: Vec<EffectGust> = self.gusts().collect();
        if gusts.len() > GUSTS {
            // Jedes Teilchen fragt jede Druckwelle. Von einem ganzen Bombenteppich zählen die nächsten
            let far = |g: &EffectGust| {
                let at = Vec3::from(g.pos);
                s.cams.iter().map(|c| c.distance_squared(at)).fold(f32::INFINITY, f32::min)
            };
            gusts.sort_by(|a, b| far(a).total_cmp(&far(b)));
            gusts.truncate(GUSTS);
        }
        EffectsView { gusts, flows, ..self.stock.view(s) }
    }
    /// Alles, was in einer 2D-Szene fliegt: Stoß, Art und Sekunden seit der Entstehung
    pub fn flying(&self) -> impl Iterator<Item = (&EffectBatch, &EffectKind, f32)> {
        self.stock.flying()
    }
    /// Was in der alten Szene noch flog, fliegt in der neuen um `by` verschoben weiter.
    pub fn inherit(&mut self, old: &mut Fx, by: Vec3) {
        self.stock.inherit(&mut old.stock, by);
        self.lamps.inherit(&mut old.lamps, by);
        self.pieces.inherit(&mut old.pieces, by);
        self.flows.inherit(&mut old.flows, by);
    }
    /// Schwünge von Klingen, die Teilchen und Pflanzen aufwirbeln: Ort, Reichweite, Tempo
    pub fn stirs(&self) -> impl Iterator<Item = (Vec3, f32, Vec3)> {
        self.trails.iter().filter_map(Trail::stir)
    }
    /// Lichter der Effekte: Ort, Farbe, Stärke, Reichweite. Dazu, wie sehr sie den Nebel erhellen, und eine Zahl, an der
    /// man sie im nächsten Bild wiedererkennt. `floor`: Höhe des Bodens
    pub fn lights(&self, floor: &dyn Fn(f32, f32) -> f32) -> Vec<(Glow, f32, u64)> {
        let mut v = vec![];
        v.extend(self.bolts.iter().filter_map(Bolt::lights).flatten());
        v.extend(self.rings.iter().filter_map(Ring::light));
        v.extend(self.trails.iter().filter_map(Trail::light));
        let mut v: Vec<_> = v.into_iter().zip(0..).map(|(g, i)| (g, 1.0, i)).collect();
        v.extend(self.glows().map(|(g, fog, id)| (g, fog, 1 << 32 | id as u64)));
        v.extend(self.lamps.glows(self.stock.now, floor).map(|(g, fog, nr)| (g, fog, 2 << 32 | nr)));
        // Eine einzige falsche Zahl löschte alles, was sie beleuchtet
        v.retain(|((p, c, power, range), fog, _)| is_real(&[*p], c) && is_real(&[], &[*power, *range, *fog]));
        v
    }
    /// Bänder als Dreiecke: Spuren, Blitze, Ringe. Dazu die Shader des Spiels, auf die ihre Ecken zeigen
    pub fn ribbons(&self, cam: Vec3, ground: &dyn Fn(f32, f32) -> f32) -> (Vec<RibbonVert>, Vec<OwnLook>) {
        let mut o = Ribbon::default();
        self.trails.iter().for_each(|t| t.draw(&mut o));
        self.bolts.iter().for_each(|b| b.draw(&mut o, cam));
        self.rings.iter().for_each(|r| r.draw(&mut o, ground));
        self.tracers.iter().for_each(|t| t.draw(&mut o, cam));
        (o.verts, o.looks)
    }
}
