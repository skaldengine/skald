//! Vorrat an Oberflächen aus Rechenregeln: Ziegel, Asphalt, Rost, Leder und vieles mehr, ohne Vorlagen, ohne Lizenzen.
//! `skald material new wall --like brick` schreibt eine davon als gewöhnlichen Textursatz ins Spiel. Jede Regel steht in
//! einer Datei nach Themen und nimmt nur ein [`Look`]: gleicher Wunsch, gleiches Bild, auf jedem Rechner.
mod cloth;
mod field;
mod floor;
mod grid;
mod ground;
mod metal;
mod sheet;
mod tech;
mod wall;
mod wood;

pub use sheet::sheet;
pub use skald_asset::make::Surface;

use glam::Vec3;
use skald_asset::make::Tile;

/// Was der Besteller wünscht
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// Kante des Bildes in Punkten
    pub px: usize,
    pub seed: u32,
    /// Abnutzung: 0 = neu, 1 = am Ende
    pub wear: f32,
    /// Hauptfarbe, linear. Ohne Angabe die übliche
    pub color: Option<Vec3>,
}
impl Default for Look {
    fn default() -> Self {
        Self { px: 1024, seed: 1, wear: 0.4, color: None }
    }
}
impl Look {
    fn tile(&self, k: u32) -> Tile {
        Tile(self.seed.wrapping_mul(97).wrapping_add(k))
    }
    fn tone(&self, r: f32, g: f32, b: f32) -> Vec3 {
        self.color.unwrap_or(Vec3::new(r, g, b))
    }
}

pub struct Preset {
    pub name: &'static str,
    pub about: &'static str,
    /// Weitere Schlüssel für die Lage `a`, jeder mit einem Komma davor
    pub layer: &'static str,
    /// Weitere Zeilen für die Tabelle in materials.toml
    pub extra: &'static str,
    pub make: fn(&Look) -> Surface,
}
const fn p(name: &'static str, about: &'static str, make: fn(&Look) -> Surface) -> Preset {
    Preset { name, about, layer: "", extra: "", make }
}
const fn with(p: Preset, extra: &'static str) -> Preset {
    Preset { extra, ..p }
}

/// Stoff: Die Textur bringt ihre Fäden mit, noch feinere darüber sähen nach Rauschen aus
const fn woven(name: &'static str, about: &'static str, make: fn(&Look) -> Surface, extra: &'static str) -> Preset {
    Preset { name, about, layer: ", detail = 0", extra, make }
}
/// Boden mit Tiefe: nah steht das `relief` wirklich heraus, dahinter und auf Gelände übernimmt `depth`
const fn deep(name: &'static str, about: &'static str, make: fn(&Look) -> Surface, layer: &'static str) -> Preset {
    Preset { name, about, layer, extra: "wear = 0", make }
}

/// Ohne Fugen und Reihen: Auf großen Flächen soll niemand die Kachel wiederfinden
const fn free(p: Preset, layer: &'static str) -> Preset {
    Preset { layer, ..p }
}
/// Läufer und Rippel haben eine Richtung, sie dürfen sich nur verschieben
const SHIFTED: &str = ", hex = 0";
const TURNED: &str = ", hex = 1";
const SILK: &str = "fabric = { fuzz = 0.15, soft = 0.1, drape = 0.7, weave = \"satin\", thread = 0.0004 }";
const VELVET: &str = "fabric = { fuzz = 1, soft = 0.9, drape = 0.6, sheen = [0.55, 0.16, 0.18] }";
/// Reihen dürfen sich nicht drehen, wenn sich das Muster nicht wiederholen soll
const ROWS: &str = ", hex = 0, depth = 0.14, relief = 0.14";
const ROWS_LOW: &str = ", hex = 0, depth = 0.08, relief = 0.08";

/// Alles auf Lager, nach Themen
pub const ALL: &[Preset] = &[
    p("brick", "Fired clay bricks in running bond, lime mortar", wall::brick),
    p("brick_painted", "Bricks under white paint that flakes off", wall::brick_painted),
    p("ashlar", "Cut stone blocks with tight joints", wall::ashlar),
    p("rubble", "Field stones of all sizes in mortar", wall::rubble),
    p("cinder_block", "Grey concrete blocks", wall::cinder_block),
    free(p("concrete", "Cast concrete with air holes and stains", wall::concrete), SHIFTED),
    p("concrete_boards", "Concrete that shows the grain of its formwork", wall::concrete_boards),
    p("concrete_panels", "Smooth concrete panels with anchor holes", wall::concrete_panels),
    free(p("plaster", "Rough plaster", wall::plaster), SHIFTED),
    p("plaster_old", "Plaster fallen off in pieces, bricks below", wall::plaster_old),
    p("roof_tiles", "Clay roof tiles in rows", wall::roof_tiles),
    p("slate", "Slate shingles", wall::slate),
    p("asphalt", "Road surface: stones in bitumen", floor::asphalt),
    p("asphalt_cracked", "Old road with a net of cracks and patches", floor::asphalt_cracked),
    p("paving", "Square concrete slabs", floor::paving),
    p("cobbles", "Rounded cobblestones with sand between them", floor::cobbles),
    p("tiles", "Glazed square tiles", floor::tiles),
    p("tiles_hex", "Small hexagonal tiles", floor::tiles_hex),
    p("marble", "Polished marble with veins", floor::marble),
    p("terrazzo", "Polished stone chips in cement", floor::terrazzo),
    p("parquet", "Oak herringbone, varnished", wood::parquet),
    p("planks", "Weathered boards with nails", wood::planks),
    p("plywood", "Plywood sheet", wood::plywood),
    p("bark", "Rough bark of an old tree", wood::bark),
    p("steel_brushed", "Brushed stainless steel", metal::brushed),
    p("steel_rusty", "Iron plate with rust", metal::rusty),
    p("metal_painted", "Painted metal, chipped down to primer and rust", metal::painted),
    p("corrugated", "Corrugated sheet, zinc and rust", metal::corrugated),
    p("tread_plate", "Steel plate with raised bars against slipping", metal::tread_plate),
    p("galvanized", "Zinc with its frost pattern", metal::galvanized),
    p("copper", "Copper that turns green", metal::copper),
    p("gold_hammered", "Gold with the marks of the hammer", metal::hammered),
    p("cast_iron", "Dark cast iron, sandy", metal::cast_iron),
    woven("linen", "Coarse linen", cloth::linen, "fabric = { fuzz = 0.3, soft = 0.5, drape = 0.5 }"),
    woven("denim", "Blue twill", cloth::denim, "fabric = { fuzz = 0.25, soft = 0.5, drape = 0.2 }"),
    woven("knit", "Knitted wool", cloth::knit, "fabric = { fuzz = 0.7, soft = 0.8, drape = 0.4 }"),
    woven("wool", "Fulled wool of coats, the weave shows through", cloth::wool, "fabric = { fuzz = 0.6, soft = 0.8 }"),
    woven("tweed", "Herringbone of light and dark yarn", cloth::tweed, "fabric = { fuzz = 0.5, soft = 0.7 }"),
    woven("burlap", "Sacking, thick uneven threads", cloth::burlap, "fabric = { fuzz = 0.3, soft = 0.6, drape = 0.2 }"),
    woven("felt", "Pressed felt of hats", cloth::felt, "fabric = { fuzz = 0.7, soft = 1, drape = 0 }"),
    woven("velvet", "Velvet, brushed this way and that", cloth::velvet, VELVET),
    woven("silk", "Silk with long smooth threads", cloth::silk, SILK),
    woven("carpet", "Short tufts", cloth::carpet, "fabric = { fuzz = 0.5, soft = 0.9, drape = 0 }"),
    p("leather", "Grained leather", cloth::leather),
    free(p("sand", "Fine sand with small ripples", ground::sand), SHIFTED),
    free(p("gravel", "Loose gravel", ground::gravel), TURNED),
    free(p("mud", "Wet mud with puddles", ground::mud), TURNED),
    free(p("mud_cracked", "Dry mud, torn into plates", ground::mud_cracked), TURNED),
    deep("earth", "Crumbly soil with small stones", field::earth, ", depth = 0.05, relief = 0.05"),
    deep("furrows", "Ploughed field, furrows 37 cm apart", field::furrows, ROWS),
    deep("grain", "Ripe grain from above, ears in rows", field::grain, ", hex = 0, depth = 0.16, relief = 0.16"),
    deep("sprouts", "Young green crop in rows on soil", field::sprouts, ", hex = 0, depth = 0.09, relief = 0.09"),
    deep("stubble", "Cut stalks and loose straw after the harvest", field::stubble, ROWS_LOW),
    deep("straw", "Loose straw", field::straw, ", depth = 0.05, relief = 0.05"),
    deep("leaves", "Fallen leaves on the ground of a wood", field::leaves, ", depth = 0.04, relief = 0.04"),
    p("ice", "Clear ice with cracks and bubbles", ground::ice),
    with(p("lava", "Black crust with glowing cracks", ground::lava), "emissive = [14, 3.2, 0.35]\nglow_mask = 1"),
    p("carbon", "Carbon fibre weave", tech::carbon),
    p("rubber", "Tyre tread", tech::rubber),
    p("plastic", "Grained plastic", tech::plastic),
    p("scifi_panels", "Machined hull panels with seams and bolts", tech::panels),
    with(p("circuit", "Circuit board with glowing traces", tech::circuit), "emissive = [0.3, 2.6, 1.6]\nglow_mask = 1"),
    p("hazard", "Yellow and black warning stripes, scuffed", tech::hazard),
    p("foam", "Acoustic foam pyramids", tech::foam),
];

pub fn find(name: &str) -> Option<&'static Preset> {
    ALL.iter().find(|p| p.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_surface_is_sane() {
        for (i, p) in ALL.iter().enumerate() {
            assert!(ALL[..i].iter().all(|q| q.name != p.name), "{} exists twice", p.name);
            for wear in [0.0, 1.0] {
                let s = (p.make)(&Look { px: 48, wear, ..Default::default() });
                assert!(s.size > 0.0 && s.depth >= 0.0 && s.px.len() == 48 * 48, "{}", p.name);
                for t in &s.px {
                    let ok = t.col.is_finite() && t.h.is_finite() && t.rough.is_finite() && t.metal.is_finite();
                    assert!(ok, "{} has a value that is not a number", p.name);
                    assert!(t.col.max_element() < 1.3 && t.col.min_element() > -0.1, "{}: colour {}", p.name, t.col);
                }
            }
        }
    }
    /// Links und rechts, oben und unten müssen aneinander passen: Der Sprung über den Rand ist nicht größer als der an
    /// der stärksten Linie im Bild. Fugen und Stufen dürfen auf dem Rand liegen, neue Kanten nicht
    #[test]
    fn every_surface_tiles() {
        for p in ALL {
            let n = 256;
            let s = (p.make)(&Look { px: n, ..Default::default() });
            let step = |a: usize, b: usize| (s.px[a].col - s.px[b].col).length() + (s.px[a].h - s.px[b].h).abs() * 0.3;
            let next = |i: usize| (i + 1) % n;
            // Summe aller Sprünge von einer Spalte (Zeile) zur nächsten, die letzte ist die über den Rand
            let across: Vec<f32> = (0..n).map(|x| (0..n).map(|y| step(y * n + x, y * n + next(x))).sum()).collect();
            let down: Vec<f32> = (0..n).map(|y| (0..n).map(|x| step(y * n + x, next(y) * n + x)).sum()).collect();
            for (way, v) in [("left to right", across), ("top to bottom", down)] {
                let most = v[..n - 1].iter().cloned().fold(0.0, f32::max);
                assert!(v[n - 1] < most * 1.3 + 1.0, "{} {way}: {} at the seam, {most} inside", p.name, v[n - 1]);
            }
        }
    }
    #[test]
    fn same_wish_same_picture() {
        let make = |seed| (find("rubble").unwrap().make)(&Look { px: 32, seed, ..Default::default() });
        let sum = |s: Surface| s.px.iter().map(|t| t.h + t.col.x).sum::<f32>();
        assert_eq!(sum(make(4)), sum(make(4)));
        assert_ne!(sum(make(4)), sum(make(5)));
    }
}
