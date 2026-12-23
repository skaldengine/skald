//! Netze für Raytracing: ein Schnitt durch die Hierarchie mit begrenzter Dreieckszahl.
use super::{Cluster, Mesh};

/// Hängt das nahe und bei Figuren auch das ferne Raytracing-Netz an. `floor`: Dreiecke, die kleine Dinge behalten.
/// Liefert den Fehler des nahen Netzes und ab welchem Dreieck das ferne beginnt (0 = keins).
/// `fur`: Materialien, die Strahlen durchlassen
pub(super) fn add_ray_meshes(out: &mut Mesh, radius: f32, total: usize, floor: usize, fur: &[u32]) -> (f32, u32) {
    let figure = !out.skin.is_empty();
    let mut errs: Vec<f32> = out.clusters.iter().map(|c| c.lod_error).collect();
    errs.sort_by(f32::total_cmp);
    errs.dedup();
    let error = cut(out, &errs, budget(radius, total, floor, figure), fur);
    // Figuren in der Ferne: eigenes grobes Netz, das sich fast umsonst mitbewegen lässt
    let far = if figure { out.rt_materials.len() as u32 } else { 0 };
    if far > 0 {
        cut(out, &errs, if radius > 9.0 { 24_000 } else { 3_500 }, fur);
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
        (total / 2).clamp(2_000, 900_000)
    } else {
        (total / 4).clamp(floor, if figure { 60_000 } else { 160_000 })
    }
}

/// Schnitt mit höchstens `target` Dreiecken anhängen. `errs`: alle Fehler im Netz, aufsteigend. Liefert den Fehler.
fn cut(out: &mut Mesh, errs: &[f32], target: usize, fur: &[u32]) -> f32 {
    let taken = |c: &Cluster, e: f32| c.in_cut(e) && !fur.contains(&c.material());
    let tris_at = |e: f32| out.clusters.iter().filter(|c| taken(c, e)).map(|c| c.tris()).sum::<usize>();
    let (mut a, mut b) = (0, errs.len() - 1);
    while a < b {
        let mid = (a + b) / 2;
        if tris_at(errs[mid]) <= target { b = mid } else { a = mid + 1 }
    }
    let error = errs[a];
    let (mut indices, mut materials) = (vec![], vec![]);
    for c in out.clusters.iter().filter(|c| taken(c, error)) {
        for t in 0..c.tris() {
            indices.extend(out.corners(c, t));
            materials.push(c.material());
        }
    }
    out.rt_indices.extend(indices);
    out.rt_materials.extend(materials);
    error
}
