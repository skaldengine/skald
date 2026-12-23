//! Die Materialtabelle der Karte, gebaut aus den Beschreibungen in `materials.toml`.
use super::{DecalDesc, LayerDesc, MaterialDesc, Resources, TexSet, glass, stack};
use crate::gpu_types::{GlassGpu, LayerGpu, MaterialGpu};
use anyhow::{Result, bail, ensure};
use bytemuck::Zeroable;
use std::collections::HashMap;

/// Schalter im Material: Blätter, deren Form die Textur ausschneidet
pub(super) const CUTOUT: u32 = 4096;
/// Lässt Licht durch: wird nicht gezeichnet, sondern von Strahlen gefunden
pub(super) const GLASS: u32 = 1 << 14;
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
        let kinds = CUTOUT | GLASS | FUR | SECOND | FLESH;
        let cut = |m: &[MaterialGpu]| m.iter().map(|m| m.flags & kinds).collect::<Vec<_>>();
        if self.material_ids != ids || cut(&self.materials[..self.material_ids.len()]) != cut(&out[..descs.len()]) {
            self.meshes.iter_mut().for_each(|m| m.linked = false);
            self.dirty = true;
            self.edition += 1;
        }
        self.materials = out;
        self.material_ids = ids;
        self.descs = descs.to_vec();
        self.new_materials = true;
        self.looks += 1;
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
                self.looks += 1;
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
        // Glattes Glas nennt keinen Textursatz, irgendeiner steht dann ungelesen in der Tabelle
        let (a, s) = if d.bare() { self.no_layer() } else { self.layer(name, d, &d.a)? };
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
            glass: clear(name, d)?,
        })
    }

    fn no_layer(&self) -> (LayerGpu, TexSet) {
        let s = TexSet { mean: [1.0; 3], ..self.sets.values().next().copied().unwrap_or_default() };
        let [base, norm, orm] = s.ids;
        (
            LayerGpu {
                base,
                norm,
                orm,
                tile: 1.0,
                tint: [1.0; 4],
                rough: 1.0,
                metal: 0.0,
                bump: 0.0,
                pom: 0.0,
                hex: -1.0,
            },
            s,
        )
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
            },
            s,
        ))
    }

    /// Ändert sich, sobald ein Material anders aussieht oder heißt
    pub(crate) fn looks(&self) -> u32 {
        self.looks
    }
    /// Nummer und Werte eines Materials, das als Aufkleber taugt
    pub(crate) fn decal(&self, name: &str) -> Option<(u32, DecalDesc)> {
        let id = *self.material_ids.get(name)?;
        Some((id, self.descs[id as usize].1.decal.clone()?))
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
    /// Lässt etwas an diesem Ding Licht durch?
    pub(crate) fn is_clear(&self, i: &crate::Instance) -> bool {
        let m = &self.meshes[i.mesh as usize];
        i.paint
            .as_ref()
            .map_or(m.clear.kinds, |p| self.clear(m.material_names.iter().map(|n| p.get(n).unwrap_or(n))).kinds)
            != 0
    }
    /// Was an diesen Materialien Licht durchlässt
    pub(crate) fn clear<'a>(&self, names: impl Iterator<Item = &'a String>) -> Clear {
        let kind = |n| self.material_ids.get(n).map_or(0, |i| self.materials[*i as usize].glass.kind);
        Clear::of(names.map(kind))
    }
}

/// Was an einem Netz Licht durchlässt
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Clear {
    /// Arten, siehe `glass.rs`. 0 = alles undurchsichtig
    pub kinds: u32,
    /// Hat auch Undurchsichtiges, etwa eine Flasche mit Korken
    pub mixed: bool,
}
impl Clear {
    pub(super) fn of(kinds: impl Iterator<Item = u32>) -> Self {
        let (mut all, mut mixed) = (0, false);
        for k in kinds {
            all |= k;
            mixed |= k == 0;
        }
        Self { kinds: all, mixed: mixed && all != 0 }
    }
    /// Alles daran lässt Licht durch
    pub fn pure(self) -> bool {
        self.kinds != 0 && !self.mixed
    }
}
fn clear(name: &str, d: &MaterialDesc) -> Result<GlassGpu> {
    ensure!(
        d.glass.is_none() || d.veil.is_none(),
        "Material '{name}': it has both glass and veil, only one of them is possible"
    );
    if let Some(g) = &d.glass {
        return glass::glass(name, g, !d.bare());
    }
    d.veil.as_ref().map_or(Ok(GlassGpu::zeroed()), |v| glass::veil(name, v, !d.bare()))
}

/// Schalter für den Shader. Gegenstück: shaders/common.slang
fn flags(name: &str, d: &MaterialDesc) -> Result<u32> {
    let mut flags = 0;
    for (on, f) in [
        (d.a.uv, 1),
        (d.b.as_ref().is_some_and(|b| b.uv), 2),
        (d.b.is_some() && !["runes", "skin"].contains(&d.special.as_str()), SECOND),
        (d.two_sided || d.cutout || d.fur, 8),
        (d.cutout, CUTOUT),
        (d.snow <= 0.0, 128),
        (d.cloth, 256),
        (d.glass.is_some() || d.veil.is_some(), GLASS),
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
