//! Alle Schritte eines Bildes und was sie sich merken.
use super::*;
use crate::lamps::Store;
use skald_gpu::{Gpu, Pipelines};
use std::sync::Arc;

/// Alle Schritte mit dem, was sie von Bild zu Bild behalten. Die Reihenfolge hier ist die der Pipelines.
pub struct Passes {
    pub(crate) geometry: geometry::Geometry,
    pub(super) figures: figures::Figures,
    pub(crate) lamps: Store,
    pub(super) sky: sky::Sky,
    pub(super) fog: fog::Fog,
    pub(super) cards: cards::Cards,
    pub(super) haze: effects::haze::Haze,
    pub(super) volumes: volumes::Volumes,
    pub(super) particles: particles::Particles,
    pub(super) motes: motes::Motes,
    pub(super) tracks: tracks::Tracks,
    pub(super) plan: plan::Plans,
    pub upscale: upscale::Upscale,
    pub(super) post: post::Post,
    pub water: water::Water,
    pub(super) glass: glass::Glass,
    pub(super) decals: decals::Decals,
    pub framegen: framegen::FrameGen,
    pub weather: weather::Weather,
    pub(super) rubber: rubber::RubberMap,
    pub(super) ui: ui::Ui,
    #[cfg(feature = "editor")]
    pub editor: editor::Editor,
    pub snap: snap::Snap,
    pub(super) compute: compute::Compute,
    pub(super) screens: screens::Screens,
    pub(super) hair: hair::Hair,
    pub(crate) indirect: indirect::Indirect,
    pub(crate) lighting: lighting::Lighting,
    pub(super) denoise: denoise::Denoise,
    pub(super) reference: reference::Reference,
    pub skin: skin::Skin,
    pub(super) composite: composite::Composite,
    pub contact: contact::Contact,
    pub(super) bend: bend::Bend,
    pub(super) world: world::World,
}
impl Passes {
    /// Meldet alle Pipelines an. Übersetzt werden sie danach gemeinsam mit [`Pipelines::refresh`].
    pub fn new(gpu: &Arc<Gpu>, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            geometry: geometry::Geometry::new(gpu, pl)?,
            figures: figures::Figures::new(pl),
            lamps: Store::new(gpu, pl)?,
            sky: sky::Sky::new(gpu, pl)?,
            fog: fog::Fog::new(gpu, pl)?,
            cards: cards::Cards::new(pl),
            haze: effects::haze::Haze::new(pl),
            volumes: volumes::Volumes::new(pl),
            particles: particles::Particles::new(pl),
            motes: motes::Motes::new(pl),
            tracks: tracks::Tracks::new(gpu, pl)?,
            plan: Default::default(),
            upscale: upscale::Upscale::new(pl, gpu),
            post: post::Post::new(gpu, pl)?,
            water: water::Water::new(pl),
            glass: glass::Glass::new(pl),
            decals: decals::Decals::new(gpu)?,
            framegen: framegen::FrameGen::new(pl),
            weather: weather::Weather::new(pl),
            rubber: Default::default(),
            ui: ui::Ui::new(pl),
            #[cfg(feature = "editor")]
            editor: editor::Editor::new(gpu, pl)?,
            snap: Default::default(),
            compute: compute::Compute::new(pl),
            screens: screens::Screens::new(pl),
            hair: hair::Hair::new(pl),
            indirect: indirect::Indirect::new(pl),
            lighting: lighting::Lighting::new(pl),
            denoise: denoise::Denoise::new(pl),
            reference: reference::Reference::new(pl),
            skin: skin::Skin::new(pl),
            composite: composite::Composite::new(pl),
            contact: contact::Contact::new(pl),
            bend: bend::Bend::new(pl),
            world: world::World::new(gpu)?,
        })
    }
    /// Was nur Shader des Spiels brauchen, sobald eine Szene sie zum ersten Mal zeigt
    pub(super) fn want_own(&mut self, pl: &mut Pipelines, v: &View, res: &crate::Resources) -> Result<()> {
        if res.own.any() {
            // Hier zählt, was kommen kann: Mitten im Spiel stockte es sonst
            let large = res.own_rich || res.has_decals() || v.env.contact.is_some();
            self.geometry.want_own(pl, large)?;
            self.bend.want(pl)?;
        }
        if res.own.stickers() {
            self.geometry.want_stuck(pl)?;
        }
        if !v.compute.is_empty() {
            self.compute.want(pl, v)?;
        }
        if !v.screens.is_empty() {
            self.screens.want(pl)?;
            self.composite.want_own(pl, v)?;
        }
        Ok(())
    }
}

/// `skald build` packt die Shader ein, die nach dem Start angemeldet sind. Wer eine Pipeline erst anmeldet, wenn eine
/// Szene sie braucht, fehlt im fertigen Spiel. Dafür gibt es [`Pipelines::later`]
#[test]
fn every_pipeline_is_known_from_the_start() {
    let mut seen = 0;
    for f in skald_files::walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/frame")) {
        let text = std::fs::read_to_string(&f).unwrap();
        for part in text.split("fn ").filter(|p| p.contains(".refresh()?") || p.contains(".refresh().")) {
            seen += 1;
            // Shader des Spiels dürfen beim Entwickeln dazukommen, sie sind bei jedem Start schon da
            let late = [".compute(\"", ".compute(file", ".add("].iter().any(|n| part.contains(n));
            assert!(!late || part.contains("own"), "{}: use Pipelines::later in fn {part}", f.display());
        }
    }
    assert!(seen > 2, "nothing was read");
}
