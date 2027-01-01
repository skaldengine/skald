use super::{GpuMesh, LayerDesc, MaterialDesc, Resources, own::OWN, whole};
use crate::gpu_types::{LayerGpu, MaterialGpu, PaintGpu};
use anyhow::{Result, bail, ensure};
use bytemuck::Zeroable;

pub(super) const CUTOUT: u32 = 4096;
pub(super) const GLASS: u32 = 1 << 14;
pub(super) const STICKER: u32 = 1 << 18;
pub(super) const FUR: u32 = 1 << 19;
pub(super) const GROOM: u32 = 1 << 15;
pub(super) const SECOND: u32 = 4;
pub(super) const UV_A: u32 = 1;
pub(super) const RICH: u32 = 1 << 16;
pub(super) const METRES: u32 = 1 << 17;
pub(super) const UV_B: u32 = 2;
pub(super) const TERRAIN: u32 = 16;

pub(super) fn blows(flags: &[u32]) -> bool {
    flags.iter().any(|f| f & FUR != 0) && flags.iter().all(|f| f & SECOND == 0)
}
pub(super) const SKIN: u32 = 1 << 20;
pub(super) const TEETH: u32 = 1 << 21;
pub(super) const EYE: u32 = 1 << 22;
pub(super) const HAIR: u32 = 1 << 23;
pub(super) const FOLD_MAPS: u32 = 1 << 24;
pub(super) const ROAD: u32 = 1 << 28;
pub(super) const PAINT: u32 = 1 << 25;
pub(super) const PLAIN: u32 = 1 << 26;
pub(super) const FABRIC: u32 = 1 << 27;
pub(super) const BARE: u32 = 1 << 31;
pub(super) const FLESH: u32 = SKIN | TEETH;

pub fn fits(name: &str, d: &MaterialDesc) -> Result<()> {
    flags(name, d).map(drop)
}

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
    ensure!(
        (0.0..=1.0).contains(&d.rain),
        "Material '{name}': rain = {} does not work, it goes from 0 (stays dry) to 1 (gets wet)",
        d.rain
    );
    ensure!(
        (0.0..=1.0).contains(&d.cracks),
        "Material '{name}': cracks = {} does not work, it goes from 0 (no tar over the cracks of a road) to 1 (black \
         lines)",
        d.cracks
    );
    ensure!(
        !d.sticker || relief(d) == 0.0 && d.glass.is_none() && d.veil.is_none(),
        "Material '{name}': sticker keeps a thin part in front of the surface behind it. It goes together neither \
         with relief nor with glass or veil"
    );
    let odd = d.glass.is_some() || d.veil.is_some() || d.groom.is_some() || relief(d) > 0.0;
    ensure!(
        d.mirror_reach == 0.0 || (1.0..=20000.0).contains(&d.mirror_reach) && !odd,
        "Material '{name}': mirror_reach is how far a smooth surface mirrors, in metres from 1 to 20000. It goes \
         together neither with glass, veil, groom nor with relief"
    );
    let whole = odd || glazed || d.fur || d.woven() || d.pane > 0.0 || !d.special.is_empty();
    ensure!(
        !d.keep_normals || (d.two_sided || d.cutout) && !whole,
        "Material '{name}': keep_normals is for cards whose normals were made by hand, such as grass. It needs cutout \
         or two_sided and goes together neither with glass, veil, fur, groom, relief, cloth, fabric, paint, pane nor \
         with a special"
    );
    whole::check(name, d)?;
    let mut flags = 0;
    for (on, f) in [
        (d.a.uv, UV_A),
        (d.b.as_ref().is_some_and(|b| b.uv), UV_B),
        (d.b.is_some() && !["runes", "skin"].contains(&d.special.as_str()), SECOND),
        (d.two_sided || d.cutout || d.fur, 8),
        (d.cutout, CUTOUT),
        (d.sticker, STICKER),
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
        (d.metres, METRES),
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
        "road" if d.b.is_some() || d.shader.is_some() => ROAD,
        "road" => bail!("Material '{name}': special = \"road\" needs a layer b, the rubber on the road, or a shader"),
        x => bail!(
            "Material '{name}': unknown special '{x}'. Allowed: terrain, runes, gem, ember, mountain, skin, teeth, \
             eye, hair, road, paint"
        ),
    };
    Ok(flags)
}

impl Resources {
    pub(crate) fn leaves(&self, m: &GpuMesh) -> u32 {
        let ids = m.material_names.iter().filter_map(|n| self.material_ids.get(n).copied());
        let light = |i: &u32| {
            let g = &self.materials[*i as usize];
            g.sss + if g.flags & CUTOUT != 0 { 10.0 } else { 0.0 }
        };
        ids.max_by(|a, b| light(a).total_cmp(&light(b))).unwrap_or(0)
    }
}

pub(super) fn relief(d: &MaterialDesc) -> f32 {
    let all = [Some(&d.a), d.b.as_ref(), d.c.as_ref().filter(|_| d.special == "terrain")];
    let top = all.into_iter().flatten().map(|l| l.relief).fold(0.0, f32::max);
    if d.cutout { 0.0 } else { top.min(0.5) }
}

pub(super) fn sunk(m: MaterialGpu) -> MaterialGpu {
    if m.relief == 0.0 {
        return m;
    }
    let deep = |l: LayerGpu, uv: u32| {
        let cheap = l.pom > 0.0 || m.flags & (uv | TERRAIN) != 0;
        LayerGpu { pom: if cheap { l.pom.max(l.relief) } else { 0.0 }, ..l }
    };
    MaterialGpu { a: deep(m.a, UV_A), b: deep(m.b, UV_B), relief: 0.0, ..m }
}

pub(super) fn hex(d: &MaterialDesc, l: &LayerDesc) -> f32 {
    l.hex.unwrap_or(if d.special == "terrain" { 1.0 } else { -1.0 }).clamp(-1.0, 1.0)
}

pub(super) fn contact(d: &MaterialDesc) -> f32 {
    let plain = ["", "mountain"].contains(&d.special.as_str())
        && d.paint.is_none()
        && d.emissive == [0.0; 3]
        && d.sss == 0.0
        && d.snow > 0.0;
    d.contact.unwrap_or((plain && !d.woven() && !d.cutout && !d.fur && d.groom.is_none()) as u8 as f32).clamp(0.0, 1.0)
}

pub(super) fn pane(d: &MaterialDesc) -> f32 {
    if d.keep_normals && d.pane <= 0.0 { -1.0 } else { d.pane.clamp(0.0, 1.0) }
}
pub(super) fn wear(d: &MaterialDesc) -> f32 {
    if d.special == "terrain" {
        d.wear.unwrap_or(1.0).clamp(0.0, 1.0)
    } else if d.shader.is_some() {
        d.wear.unwrap_or(0.0)
    } else if d.special.is_empty() && d.paint.is_none() && !d.woven() && !d.cutout && !d.fur && d.groom.is_none() {
        d.wear.unwrap_or(if d.emissive == [0.0; 3] && !d.a.uv && d.sss == 0.0 && d.pane == 0.0 { 0.6 } else { 0.0 })
    } else {
        0.0
    }
}

pub(super) fn tarred(d: &MaterialDesc) -> PaintGpu {
    PaintGpu { coat: if d.special == "road" { d.cracks } else { 0.0 }, ..PaintGpu::zeroed() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_would_stand_out_sinks_in_where_nothing_can_stand_out() {
        let of = |pom, relief| LayerGpu { pom, relief, ..LayerGpu::zeroed() };
        let m = MaterialGpu { a: of(0.0, 0.08), b: of(0.1, 0.05), relief: 0.08, ..MaterialGpu::zeroed() };
        let flags = |flags| sunk(MaterialGpu { flags, ..m });
        let s = flags(TERRAIN);
        assert_eq!((s.a.pom, s.b.pom, s.relief), (0.08, 0.1, 0.0));
        assert_eq!((flags(UV_A).a.pom, flags(0).a.pom), (0.08, 0.0), "no second pass for it alone");
        let flat = sunk(MaterialGpu { a: of(0.02, 0.05), ..MaterialGpu::zeroed() });
        assert_eq!(flat.a.pom, 0.02);
    }
    #[test]
    fn only_a_surface_that_asks_for_it_keeps_its_size_in_metres() {
        let of = |metres| flags("wall", &MaterialDesc { metres, ..Default::default() }).unwrap() & METRES;
        assert_eq!([of(false), of(true)], [0, METRES]);
    }
    #[test]
    fn a_mirror_that_sees_far_is_solid_and_flat() {
        let plain = MaterialDesc { mirror_reach: 800.0, ..Default::default() };
        assert!(flags("mirror", &plain).is_ok());
        let raised = MaterialDesc { a: LayerDesc { relief: 0.02, ..Default::default() }, ..plain.clone() };
        let clear = MaterialDesc { glass: Some(Default::default()), ..plain.clone() };
        for d in [raised, clear, MaterialDesc { mirror_reach: -1.0, ..plain }] {
            assert!(flags("mirror", &d).unwrap_err().to_string().starts_with("Material 'mirror': mirror_reach is"));
        }
    }
    #[test]
    fn only_an_open_card_can_keep_its_normals() {
        let card = MaterialDesc { keep_normals: true, cutout: true, ..Default::default() };
        assert!(!MaterialDesc::default().keep_normals && flags("grass", &card).is_ok());
        assert!(flags("grass", &MaterialDesc { cutout: false, two_sided: true, ..card.clone() }).is_ok());
        let closed = MaterialDesc { cutout: false, ..card.clone() };
        let special = MaterialDesc { special: "hair".into(), ..card.clone() };
        let window = MaterialDesc { pane: 0.6, ..card.clone() };
        assert!((pane(&card), pane(&window), pane(&MaterialDesc::default())) == (-1.0, 0.6, 0.0));
        for d in
            [closed, special, window, MaterialDesc { fur: true, ..card.clone() }, MaterialDesc { cloth: true, ..card }]
        {
            assert!(flags("grass", &d).unwrap_err().to_string().starts_with("Material 'grass': keep_normals is"));
        }
    }
    #[test]
    fn a_sticker_is_neither_glass_nor_made_of_relief() {
        let plain = MaterialDesc { sticker: true, ..Default::default() };
        assert_eq!(flags("badge", &plain).unwrap() & STICKER, STICKER);
        assert_eq!(flags("badge", &Default::default()).unwrap() & STICKER, 0);
        let raised = MaterialDesc { a: LayerDesc { relief: 0.02, ..Default::default() }, ..plain.clone() };
        let clear = MaterialDesc { glass: Some(Default::default()), ..plain };
        for d in [raised, clear] {
            assert!(flags("badge", &d).unwrap_err().to_string().starts_with("Material 'badge': sticker keeps"));
        }
    }
    #[test]
    fn rain_wets_a_surface_wholly_in_part_or_not_at_all() {
        let of = |rain| flags("road", &MaterialDesc { rain, ..Default::default() });
        assert_eq!(MaterialDesc::default().rain, 1.0);
        assert!([0.0, 0.4, 1.0].into_iter().all(|k| of(k).is_ok()));
        for wrong in [-0.1, 1.5, f32::NAN] {
            let says = of(wrong).unwrap_err().to_string();
            assert!(says.starts_with("Material 'road': rain = ") && says.contains("from 0 (stays dry) to 1"), "{says}");
        }
    }
    #[test]
    fn only_a_road_shows_tar_over_its_cracks_and_as_much_as_it_says() {
        let of = |special: &str, cracks| MaterialDesc { special: special.into(), cracks, ..Default::default() };
        assert_eq!(MaterialDesc::default().cracks, 1.0);
        assert_eq!([1.0, 0.3, 0.0].map(|k| tarred(&of("road", k)).coat), [1.0, 0.3, 0.0]);
        assert_eq!(tarred(&of("terrain", 1.0)).coat, 0.0);
        for wrong in [-0.1, 1.5, f32::NAN] {
            let says = flags("wall", &of("", wrong)).unwrap_err().to_string();
            assert!(says.starts_with("Material 'wall': cracks = ") && says.contains("from 0 (no tar"), "{says}");
        }
    }
    #[test]
    fn a_road_needs_its_rubber_or_a_shader() {
        let of = |d: MaterialDesc| flags("road", &MaterialDesc { special: "road".into(), ..d });
        assert!(of(MaterialDesc::default()).unwrap_err().to_string().contains("or a shader"));
        let shader = of(MaterialDesc { shader: Some("asphalt".into()), ..Default::default() }).unwrap();
        assert_eq!(shader & (ROAD | OWN | SECOND), ROAD | OWN);
        let layer = of(MaterialDesc { b: Some(LayerDesc::default()), ..Default::default() }).unwrap();
        assert_eq!(layer & (ROAD | OWN | SECOND), ROAD | SECOND);
    }
    #[test]
    fn only_terrain_ages_unless_told_otherwise() {
        let of = |special: &str, w| wear(&MaterialDesc { special: special.into(), wear: w, ..Default::default() });
        assert_eq!([of("terrain", None), of("terrain", Some(0.0)), of("skin", Some(1.0))], [1.0, 0.0, 0.0]);
        assert_eq!([of("", None), of("", Some(0.2))], [0.6, 0.2]);
    }
}
