//! Die Materialtabelle der Karte, gebaut aus den Beschreibungen in `materials.toml`.
use super::{LayerDesc, MaterialDesc, Resources, TexSet, stack};
use crate::gpu_types::{LayerGpu, MaterialGpu};
use anyhow::{Result, bail};
use std::collections::HashMap;

/// Schalter im Material: Blätter, deren Form die Textur ausschneidet
pub(super) const CUTOUT: u32 = 4096;
/// Haare und kurzes Fell
const FUR: u32 = 1 << 19;
const SECOND: u32 = 4;

/// Wehen Haare mit diesen Materialien im Wind? Der Alphawert der Ecken sagt, wie weit. Trägt er schon die Maske einer
/// zweiten Lage, geht das nicht
pub(super) fn blows(flags: &[u32]) -> bool {
    flags.iter().any(|f| f & FUR != 0) && flags.iter().all(|f| f & SECOND == 0)
}
/// Haut, Zähne, Augen und Haare, siehe shaders/face.slang
const SKIN: u32 = 1 << 20;
const TEETH: u32 = 1 << 21;
const EYE: u32 = 1 << 22;
const HAIR: u32 = 1 << 23;
const FOLD_MAPS: u32 = 1 << 24;
/// Darin wandert Licht
pub(super) const FLESH: u32 = SKIN | TEETH;

impl Resources {
    /// Materialtabelle aus den Textbeschreibungen bauen.
    pub fn set_materials(&mut self, descs: &[(String, MaterialDesc)]) -> Result<()> {
        let mut out = vec![];
        let mut ids = HashMap::new();
        for (name, d) in descs {
            ids.insert(name.clone(), out.len() as u32);
            out.push(self.material(name, d)?);
        }
        self.stacks(descs, &mut out)?;
        // Andere Nummern oder Schalter: Netze müssen sie neu lernen
        let cut = |m: &[MaterialGpu]| m.iter().map(|m| m.flags & (CUTOUT | FUR | SECOND | FLESH)).collect::<Vec<_>>();
        if self.material_ids != ids || cut(&self.materials[..self.material_ids.len()]) != cut(&out[..descs.len()]) {
            self.meshes.iter_mut().for_each(|m| m.linked = false);
            self.dirty = true;
            self.edition += 1;
        }
        self.materials = out;
        self.material_ids = ids;
        self.descs = descs.to_vec();
        self.new_materials = true;
        Ok(())
    }
    /// Materialien, die diesen Textursatz nennen, mit seinen jetzigen Bildern verbinden.
    pub(super) fn relink(&mut self, set: &str) -> Result<()> {
        for i in 0..self.descs.len() {
            let (name, d) = &self.descs[i];
            if d.every_layer().any(|l| l.set == set) {
                let (at, n) = (self.materials[i].stack, self.materials[i].stack_n);
                self.materials[i] = MaterialGpu { stack: at, stack_n: n, ..self.material(name, d)? };
                for (k, l) in d.layers.iter().enumerate() {
                    self.materials[at as usize + k] = stack::row(l, self.layer(name, d, &l.a)?.0);
                }
                self.new_materials = true;
            }
        }
        Ok(())
    }

    /// Weitere Lagen hinter alle Materialien schreiben
    fn stacks(&self, descs: &[(String, MaterialDesc)], out: &mut Vec<MaterialGpu>) -> Result<()> {
        for (i, (name, d)) in descs.iter().enumerate() {
            stack::check(name, &d.layers)?;
            (out[i].stack, out[i].stack_n) = (out.len() as u32, d.layers.len() as u32);
            for l in &d.layers {
                out.push(stack::row(l, self.layer(name, d, &l.a)?.0));
            }
        }
        Ok(())
    }

    fn material(&self, name: &str, d: &MaterialDesc) -> Result<MaterialGpu> {
        let (a, s) = self.layer(name, d, &d.a)?;
        let b = match &d.b {
            Some(b) => self.layer(name, d, b)?.0,
            None => a,
        };
        let c = match &d.c {
            Some(c) => self.layer(name, d, c)?.0,
            None => LayerGpu { tile: 0.0, ..a },
        };
        Ok(MaterialGpu {
            a,
            b,
            c,
            emissive: d.emissive,
            flags: flags(name, d)?,
            mean: [0, 1, 2].map(|i| s.mean[i] * d.a.tint[i]),
            mean_rough: s.mean_rough * d.a.rough,
            mean_metal: s.mean_metal * d.a.metal,
            sss: d.sss,
            folds: d.folds.unwrap_or(d.cloth as u8 as f32),
            sparkle: d.sparkle,
            blend_sharp: d.blend,
            snow_scale: d.snow,
            glow_mask: d.glow_mask,
            wear: wear(d),
            moss: d.moss,
            contact: contact(d),
            vary: d.vary.clamp(0.0, 1.0),
            stack: 0,
            stack_n: 0,
            relief: relief(d),
        })
    }

    fn layer(&self, name: &str, d: &MaterialDesc, l: &LayerDesc) -> Result<(LayerGpu, TexSet)> {
        // Fehlt ein Satz, gehört er zu einer anderen Szene, oder er ist unterwegs: dann ist er auch nirgends zu sehen
        let s = match self.sets.get(&l.set) {
            Some(s) => *s,
            None if self.partial => self.sets.values().next().copied().unwrap_or_default(),
            None => {
                let mut k: Vec<_> = self.sets.keys().collect();
                k.sort();
                bail!("Material '{name}': texture set '{}' is missing. Available: {k:?}", l.set)
            }
        };
        Ok((
            LayerGpu {
                base: s.ids[0],
                norm: s.ids[1],
                orm: s.ids[2],
                tile: 1.0 / l.size,
                tint: [l.tint[0], l.tint[1], l.tint[2], l.detail],
                rough: l.rough,
                metal: l.metal,
                bump: l.bump,
                pom: l.depth,
                hex: hex(d, l),
                relief: l.relief.clamp(0.0, 0.5),
            },
            s,
        ))
    }

    /// Schalter dieser Materialien
    pub(super) fn flags(&self, names: &[String]) -> Vec<u32> {
        names.iter().map(|n| self.material_ids.get(n).map_or(0, |i| self.materials[*i as usize].flags)).collect()
    }

    /// Gehört Haut zu diesem Netz?
    pub fn has_skin(&self, mesh: u32) -> bool {
        self.meshes.get(mesh as usize).is_some_and(|m| m.flesh)
    }
    pub fn any_skin(&self) -> bool {
        self.meshes.iter().any(|m| m.flesh && m.buf.is_some())
    }
    pub(super) fn flesh(&self, names: &[String]) -> bool {
        names.iter().any(|n| self.material_ids.get(n).is_some_and(|i| self.materials[*i as usize].flags & FLESH != 0))
    }
    /// Hat eines dieser Materialien ausgeschnittene Blätter?
    pub(super) fn cut(&self, names: &[String]) -> bool {
        names.iter().any(|n| self.material_ids.get(n).is_some_and(|i| self.materials[*i as usize].flags & CUTOUT != 0))
    }
}

/// Höchste Stelle aller Lagen. Blätter bleiben flach
fn relief(d: &MaterialDesc) -> f32 {
    let all = [Some(&d.a), d.b.as_ref(), d.c.as_ref().filter(|_| d.special == "terrain")];
    let top = all.into_iter().flatten().map(|l| l.relief).fold(0.0, f32::max);
    if d.cutout { 0.0 } else { top.min(0.5) }
}

/// Schalter für den Shader. Gegenstück: shaders/common.slang
fn flags(name: &str, d: &MaterialDesc) -> Result<u32> {
    if d.grain && relief(d) > 0.0 {
        bail!("Material '{name}': relief does not work together with grain. Remove one of the two");
    }
    let mut flags = 0;
    for (on, f) in [
        (d.a.uv, 1),
        (d.b.as_ref().is_some_and(|b| b.uv), 2),
        (d.b.is_some() && !["runes", "skin"].contains(&d.special.as_str()), SECOND),
        (d.two_sided || d.cutout || d.fur, 8),
        (d.cutout, CUTOUT),
        (d.snow <= 0.0, 128),
        (d.cloth, 256),
        (d.fur, FUR),
        (d.grain, 1024),
        (d.evergreen, 8192),
    ] {
        flags |= if on { f } else { 0 };
    }
    flags |= match d.special.as_str() {
        "" => 0,
        "terrain" => 16,
        "runes" => 32,
        "gem" => 64,
        "ember" => 512,
        "mountain" => 2048,
        "skin" if d.b.is_some() && d.c.is_some() => SKIN | FOLD_MAPS,
        "skin" => SKIN,
        "teeth" => TEETH,
        "eye" => EYE,
        "hair" => HAIR,
        x => bail!(
            "Material '{name}': unknown special '{x}'. Allowed: terrain, runes, gem, ember, mountain, skin, teeth, \
             eye, hair"
        ),
    };
    Ok(flags)
}

/// Boden wiederholt sich nirgends, alles andere nur, wenn niemand etwas dagegen sagt
fn hex(d: &MaterialDesc, l: &LayerDesc) -> f32 {
    l.hex.unwrap_or(if d.special == "terrain" { 1.0 } else { -1.0 }).clamp(-1.0, 1.0)
}

/// Stoff, Blätter, Leuchtendes und Sonderformen bleiben sauber, wenn niemand es anders will
fn contact(d: &MaterialDesc) -> f32 {
    // Woran nie Schnee liegen soll, das trägt jemand am Leib
    let plain =
        ["", "mountain"].contains(&d.special.as_str()) && d.emissive == [0.0; 3] && d.sss == 0.0 && d.snow > 0.0;
    d.contact.unwrap_or((plain && !d.cloth && !d.cutout && !d.fur) as u8 as f32).clamp(0.0, 1.0)
}

fn wear(d: &MaterialDesc) -> f32 {
    if d.special.is_empty() && !d.cloth && !d.cutout && !d.fur {
        d.wear.unwrap_or(if d.emissive == [0.0; 3] && !d.a.uv && d.sss == 0.0 { 0.6 } else { 0.0 })
    } else {
        0.0
    }
}
