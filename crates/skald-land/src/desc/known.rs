//! Welche Schlüssel jede Art von Schicht kennt und welche sie braucht.
use super::{LayerDesc, LayerKind, StrokeMode};
use anyhow::{Context, Result, ensure};

impl LayerDesc {
    /// Schlüssel, die diese Art nicht kennt, und solche, die ihr fehlen
    pub fn check(&self) -> Result<()> {
        use LayerKind::*;
        let (uses, needs): (&[&str], &[&str]) = match self.kind {
            Tilt => (&["height", "angle"], &[]),
            Hills => (&["height", "size", "octaves", "rough"], &[]),
            Mountains => (&["height", "size", "octaves", "sharp", "warp"], &[]),
            Rough => (&["height", "size", "octaves", "rough"], &[]),
            Crags => (&["height", "size", "octaves", "sharp", "angle"], &[]),
            Peak => (&["at", "radius", "height", "sharp"], &["at"]),
            Plateau => (&["at", "radius", "area", "height", "soft"], &[]),
            Valley => (&["rows", "width", "depth", "soft"], &["rows"]),
            Terraces => (&["step", "sharp", "broken"], &[]),
            Cliff => (&["rows", "height", "soft", "broken"], &["rows"]),
            SeaFloor => (&["width", "depth"], &[]),
            Image => (&["file", "height", "at", "span"], &["file"]),
            Erosion => (&["amount", "rock", "size", "fine"], &[]),
            Slump => (&["angle", "amount"], &[]),
            Smooth => (&["radius"], &[]),
            River => (
                &["from", "to", "via", "width", "depth", "valley", "wind", "steps", "water", "sound"],
                &["from", "name"],
            ),
            Lake => (&["at", "level", "depth", "radius", "water"], &["at", "name"]),
            Strokes => (&["mode", "rows", "ground", "kinds"], &["rows"]),
        };
        let set = self.given();
        for k in &set {
            ensure!(
                uses.contains(k) || *k == "name",
                "{:?} does not use '{k}'. It knows: {}",
                self.kind,
                uses.join(", ")
            );
        }
        ensure!(self.place.cover.is_none(), "'cover' asks for plants, and they come after the shape of the land");
        for k in needs {
            ensure!(set.contains(k), "{:?} needs '{k}'", self.kind);
        }
        if self.kind == Plateau {
            ensure!(self.at.is_some() || self.area.len() > 2, "Plateau needs 'at' or 'area' with three points");
        }
        if matches!(self.kind, Valley | Cliff) {
            self.line().context("rows")?;
        }
        if self.kind == Strokes {
            self.strokes().context("rows")?;
            ensure!(self.mode != StrokeMode::Paint || !self.ground.is_empty(), "mode = \"paint\" needs 'ground'");
        }
        Ok(())
    }
    fn given(&self) -> Vec<&'static str> {
        [
            ("name", !self.name.is_empty()),
            ("height", self.height.is_some()),
            ("size", self.size.is_some()),
            ("octaves", self.octaves.is_some()),
            ("rough", self.rough.is_some()),
            ("sharp", self.sharp.is_some()),
            ("broken", self.broken.is_some()),
            ("warp", self.warp.is_some()),
            ("at", self.at.is_some()),
            ("radius", self.radius.is_some()),
            ("area", !self.area.is_empty()),
            ("soft", self.soft.is_some()),
            ("rows", !self.rows.trim().is_empty()),
            ("width", self.width.is_some()),
            ("depth", self.depth.is_some()),
            ("step", self.step.is_some()),
            ("file", !self.file.is_empty()),
            ("span", self.span.is_some()),
            ("amount", self.amount.is_some()),
            ("rock", self.rock.is_some()),
            ("fine", self.fine.is_some()),
            ("angle", self.angle.is_some()),
            ("from", self.from.is_some()),
            ("to", self.to.is_some()),
            ("via", !self.via.is_empty()),
            ("valley", self.valley.is_some()),
            ("wind", self.wind.is_some()),
            ("steps", self.steps.is_some()),
            ("level", self.level.is_some()),
            ("water", self.water.is_some()),
            ("sound", !self.sound.is_empty()),
            ("mode", self.mode != StrokeMode::Raise),
            ("ground", !self.ground.is_empty()),
            ("kinds", !self.kinds.is_empty()),
        ]
        .into_iter()
        .filter_map(|(k, on)| on.then_some(k))
        .collect()
    }
}
