//! Netze für Raytracing: ein Schnitt durch die Hierarchie mit begrenzter Dreieckszahl.
use super::{Cluster, Mesh};

/// Mehr als so viele Meter darf das Netz für Strahlen von starren Dingen nur abweichen, wenn es sonst zu groß würde
const LOST: f32 = 0.012;
const MOST_CLOSED: usize = 120_000;

/// Hängt das nahe und bei Figuren auch das ferne Raytracing-Netz an. `floor`: Dreiecke, die kleine Dinge behalten.
/// `cards`: ist dieses Material ausgeschnitten? Liefert den Fehler des nahen Netzes und ab welchem Dreieck das ferne
/// beginnt (0 = keins). `fur`: Materialien, die Strahlen durchlassen
pub(super) fn add_ray_meshes(
    out: &mut Mesh,
    radius: f32,
    total: usize,
    floor: usize,
    fur: &[u32],
    cards: &[bool],
) -> (f32, u32) {
    let figure = !out.skin.is_empty();
    let mut errs: Vec<f32> = out.clusters.iter().map(|c| c.lod_error).collect();
    errs.sort_by(f32::total_cmp);
    errs.dedup();
    let real = |m: u32| !fur.contains(&m);
    let is_card = |m: u32| cards[m as usize];
    let error = if !out.morph_of.is_empty() && radius < 9.0 {
        // Ein Gesicht braucht sein Relief auch für Schatten. Haare bekommen ein eigenes Kontingent, sonst nähmen sie
        // alles
        if cards.contains(&true) {
            cut(out, &errs, 36_000, |m| is_card(m) && real(m));
        }
        cut(out, &errs, 110_000, |m| !is_card(m) && real(m))
    } else {
        let small = budget(radius, total, floor, figure);
        cut(out, &errs, if figure { small } else { small.max(closed(out, real)) }, real)
    };
    // Figuren in der Ferne: eigenes grobes Netz, das sich fast umsonst mitbewegen lässt
    let far = if figure { out.rt_materials.len() as u32 } else { 0 };
    if far > 0 {
        cut(out, &errs, if radius > 9.0 { 24_000 } else { 3_500 }, real);
    }
    (error, far)
}

/// So viele Dreiecke darf das nahe Netz haben
fn budget(radius: f32, total: usize, floor: usize, figure: bool) -> usize {
    // Gelände trägt weiche Streifschatten, dort fällt ein grobes Netz sofort auf.
    if radius > 9.0 && figure {
        180_000
    } else if radius > 150.0 {
        (total / 2).clamp(2_000, 1_600_000)
    } else if radius > 9.0 {
        // Kleines Gelände bleibt ganz, sonst liegt Schatten auf der eigenen Oberfläche
        (total / 2).clamp(total.clamp(2_000, 340_000), 900_000)
    } else {
        (total / 4).clamp(floor, if figure { 60_000 } else { 160_000 })
    }
}

/// So viele Dreiecke braucht ein Haus aus Brettern, damit keines fehlt: Durch eine Lücke in der Wand fiele Licht
fn closed(out: &Mesh, only: impl Fn(u32) -> bool) -> usize {
    let n: usize = out.clusters.iter().filter(|c| only(c.material()) && c.in_cut(LOST)).map(|c| c.tris()).sum();
    n.min(MOST_CLOSED)
}

/// Schnitt mit höchstens `target` Dreiecken anhängen. `errs`: alle Fehler im Netz, aufsteigend. Liefert den Fehler.
fn cut(out: &mut Mesh, errs: &[f32], target: usize, only: impl Fn(u32) -> bool) -> f32 {
    let of = |c: &Cluster| only(c.material());
    let tris_at = |e: f32| out.clusters.iter().filter(|c| of(c) && c.in_cut(e)).map(|c| c.tris()).sum::<usize>();
    let (mut a, mut b) = (0, errs.len() - 1);
    while a < b {
        let mid = (a + b) / 2;
        if tris_at(errs[mid]) <= target { b = mid } else { a = mid + 1 }
    }
    let error = errs[a];
    let (mut indices, mut materials) = (vec![], vec![]);
    for c in out.clusters.iter().filter(|c| of(c) && c.in_cut(error)) {
        for t in 0..c.tris() {
            indices.extend(out.corners(c, t));
            materials.push(c.material());
        }
    }
    out.rt_indices.extend(indices);
    out.rt_materials.extend(materials);
    error
}
