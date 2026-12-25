//! Welche großen Schritte des Zeichnens braucht dieses Spiel? Die Antwort muss da sein, bevor irgendetwas geladen ist.
use super::Assets;
use crate::scene::SceneDesc;
use skald_land::desc::LayerKind;
use skald_render::Rare;

impl Assets {
    /// Was die Materialien und diese Szenen zeigen können. Was sich nicht lesen lässt, meldet, wer es braucht
    pub fn rare(&self, scenes: &[String]) -> Rare {
        let mut r = Rare::of(&self.materials().unwrap_or_default());
        for s in scenes {
            // Wasser und Aufkleber stehen auch in Bausteinen, deshalb die ganze Szene
            let Ok(d) = SceneDesc::load(self, s) else { continue };
            r.contact |= d.env.contact.is_some();
            r.decals |= !d.decal.is_empty();
            r.water |= !d.water.is_empty() || self.is_wet(&d);
        }
        r
    }
    fn is_wet(&self, d: &SceneDesc) -> bool {
        // Das Land selbst zu rechnen dauert, seine Beschreibung reicht
        let land = d.land.as_ref().and_then(|n| self.land_desc(n).ok());
        land.is_some_and(|l| {
            l.sea.is_some() || l.layer.iter().any(|l| matches!(l.kind, LayerKind::Lake | LayerKind::River))
        })
    }
}
