//! Schalter eines Materials für die Shader, und was gilt, wenn in `materials.toml` nichts steht.
use super::{GpuMesh, LayerDesc, MaterialDesc, Resources, own::OWN};
use anyhow::{Result, bail, ensure};

/// Schalter im Material: Blätter, deren Form die Textur ausschneidet
pub(super) const CUTOUT: u32 = 4096;
/// Lässt Licht durch: wird nicht gezeichnet, sondern von Strahlen gefunden
pub(super) const GLASS: u32 = 1 << 14;
/// Haare und kurzes Fell
pub(super) const FUR: u32 = 1 << 19;
/// Haare aus `groom` wachsen darauf, siehe `frame/hair`
pub(super) const GROOM: u32 = 1 << 15;
pub(super) const SECOND: u32 = 4;
/// Die Lagen `a` und `b` nehmen die UV des Modells
pub(super) const UV_A: u32 = 1;
/// Das rechnet nur der größere Durchgang, siehe `rich.rs`
pub(super) const RICH: u32 = 1 << 16;
pub(super) const UV_B: u32 = 2;
pub(super) const TERRAIN: u32 = 16;

/// Wehen Haare mit diesen Materialien im Wind? Der Alphawert der Ecken sagt, wie weit. Trägt er schon die Maske einer
/// zweiten Lage, geht das nicht
pub(super) fn blows(flags: &[u32]) -> bool {
    flags.iter().any(|f| f & FUR != 0) && flags.iter().all(|f| f & SECOND == 0)
}
/// Haut, Zähne, Augen und Haare, siehe shaders/face.slang
pub(super) const SKIN: u32 = 1 << 20;
pub(super) const TEETH: u32 = 1 << 21;
pub(super) const EYE: u32 = 1 << 22;
pub(super) const HAIR: u32 = 1 << 23;
pub(super) const FOLD_MAPS: u32 = 1 << 24;
/// Straße: Reifenspuren mischen die zweite Lage dazu
pub(super) const ROAD: u32 = 1 << 28;
/// Autolack, und Materialien, deren Lage `a` nur eine Farbe ist
pub(super) const PAINT: u32 = 1 << 25;
pub(super) const PLAIN: u32 = 1 << 26;
/// Stoff mit `fabric`
pub(super) const FABRIC: u32 = 1 << 27;
/// Darin wandert Licht
pub(super) const FLESH: u32 = SKIN | TEETH;

/// Schalter für den Shader. Gegenstück: shaders/material_types.slang
pub(super) fn flags(name: &str, d: &MaterialDesc) -> Result<u32> {
    let glazed = d.glass.is_some() || d.veil.is_some() || d.paint.is_some();
    ensure!(
        !d.grain || relief(d) == 0.0,
        "Material '{name}': relief does not work together with grain. Remove one of the two"
    );
    ensure!(
        d.paint.is_none() || ["", "paint"].contains(&d.special.as_str()),
        "Material '{name}': paint does not go together with special = \"{}\"",
        d.special
    );
    ensure!(
        d.fabric.is_none() || d.special.is_empty() && d.paint.is_none(),
        "Material '{name}': fabric goes together neither with paint nor with special = \"{}\"",
        d.special
    );
    ensure!(
        d.groom.is_none() || (d.special.is_empty() || d.special == "skin") && !glazed && !d.fur && !d.woven(),
        "Material '{name}': groom grows hair on a plain surface or on skin. It goes together neither with paint, \
         fabric, cloth, fur, glass, veil nor with another special"
    );
    ensure!(
        d.skin.is_none() || d.special == "skin",
        "Material '{name}': the table skin describes pores and sweat and needs special = \"skin\""
    );
    let mut flags = 0;
    for (on, f) in [
        (d.a.uv, UV_A),
        (d.b.as_ref().is_some_and(|b| b.uv), UV_B),
        (d.b.is_some() && !["runes", "skin"].contains(&d.special.as_str()), SECOND),
        (d.two_sided || d.cutout || d.fur, 8),
        (d.cutout, CUTOUT),
        (d.snow <= 0.0, 128),
        (d.woven(), 256),
        (d.glass.is_some() || d.veil.is_some(), GLASS),
        (d.fur, FUR),
        (d.groom.is_some(), GROOM),
        (d.painted().is_some(), PAINT),
        (d.bare(), PLAIN),
        (d.fabric.is_some(), FABRIC),
        (d.shader.is_some(), OWN),
        (d.grain, 1024),
        (d.evergreen, 8192),
    ] {
        flags |= if on { f } else { 0 };
    }
    flags |= match d.special.as_str() {
        "" | "paint" => 0,
        "terrain" => TERRAIN,
        "runes" => 32,
        "gem" => 64,
        "ember" => 512,
        "mountain" => 2048,
        "skin" if d.b.is_some() && d.c.is_some() => SKIN | FOLD_MAPS,
        "skin" => SKIN,
        "teeth" => TEETH,
        "eye" => EYE,
        "hair" => HAIR,
        "road" if d.b.is_some() => ROAD,
        "road" => bail!("Material '{name}': special = \"road\" needs a layer b, the rubber on the road"),
        x => bail!(
            "Material '{name}': unknown special '{x}'. Allowed: terrain, runes, gem, ember, mountain, skin, teeth, \
             eye, hair, road, paint"
        ),
    };
    Ok(flags)
}

impl Resources {
    /// Material der Blätter eines Baums: das ausgeschnittene, sonst das, durch das am meisten Licht scheint
    pub(crate) fn leaves(&self, m: &GpuMesh) -> u32 {
        let ids = m.material_names.iter().filter_map(|n| self.material_ids.get(n).copied());
        let light = |i: &u32| {
            let g = &self.materials[*i as usize];
            g.sss + if g.flags & CUTOUT != 0 { 10.0 } else { 0.0 }
        };
        ids.max_by(|a, b| light(a).total_cmp(&light(b))).unwrap_or(0)
    }
}

/// Höchste Stelle aller Lagen. Blätter bleiben flach
pub(super) fn relief(d: &MaterialDesc) -> f32 {
    let all = [Some(&d.a), d.b.as_ref(), d.c.as_ref().filter(|_| d.special == "terrain")];
    let top = all.into_iter().flatten().map(|l| l.relief).fold(0.0, f32::max);
    if d.cutout { 0.0 } else { top.min(0.5) }
}

/// Boden wiederholt sich nirgends, alles andere nur, wenn niemand etwas dagegen sagt
pub(super) fn hex(d: &MaterialDesc, l: &LayerDesc) -> f32 {
    l.hex.unwrap_or(if d.special == "terrain" { 1.0 } else { -1.0 }).clamp(-1.0, 1.0)
}

/// Stoff, Blätter, Leuchtendes und Sonderformen bleiben sauber, wenn niemand es anders will
pub(super) fn contact(d: &MaterialDesc) -> f32 {
    // Woran nie Schnee liegen soll, das trägt jemand am Leib
    let plain = ["", "mountain"].contains(&d.special.as_str())
        && d.paint.is_none()
        && d.emissive == [0.0; 3]
        && d.sss == 0.0
        && d.snow > 0.0;
    d.contact.unwrap_or((plain && !d.woven() && !d.cutout && !d.fur && d.groom.is_none()) as u8 as f32).clamp(0.0, 1.0)
}

pub(super) fn wear(d: &MaterialDesc) -> f32 {
    if d.special == "terrain" {
        // Harsch, Eis und alte Stellen im Boden, siehe ground_weather
        d.wear.unwrap_or(1.0).clamp(0.0, 1.0)
    } else if d.shader.is_some() {
        // Wer die Fläche selbst ausrechnet, will keinen Schmutz, den er nicht bestellt hat
        d.wear.unwrap_or(0.0)
    } else if d.special.is_empty() && d.paint.is_none() && !d.woven() && !d.cutout && !d.fur && d.groom.is_none() {
        d.wear.unwrap_or(if d.emissive == [0.0; 3] && !d.a.uv && d.sss == 0.0 && d.pane == 0.0 { 0.6 } else { 0.0 })
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_terrain_ages_unless_told_otherwise() {
        let of = |special: &str, w| wear(&MaterialDesc { special: special.into(), wear: w, ..Default::default() });
        assert_eq!([of("terrain", None), of("terrain", Some(0.0)), of("skin", Some(1.0))], [1.0, 0.0, 0.0]);
        assert_eq!([of("", None), of("", Some(0.2))], [0.6, 0.2]);
    }
}
