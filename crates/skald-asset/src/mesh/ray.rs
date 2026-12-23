//! Strahlennetze der Figuren: ein Schnitt durch die Hierarchie mit begrenzter Dreieckszahl.
use super::Mesh;

/// Hängt das nahe und das ferne Raytracing-Netz an. `floor`: Dreiecke, die kleine Dinge behalten.
/// Liefert den Fehler des nahen Netzes und ab welchem Dreieck das ferne beginnt.
pub(super) fn add_ray_meshes(out: &mut Mesh, radius: f32, total: usize, floor: usize) -> (f32, u32) {
    let mut errs: Vec<f32> = out.clusters.iter().map(|c| c.lod_error).collect();
    errs.sort_by(f32::total_cmp);
    errs.dedup();
    let error = cut(out, &errs, budget(radius, total, floor));
    // Figuren in der Ferne: eigenes grobes Netz, das sich fast umsonst mitbewegen lässt
    let far = out.rt_materials.len() as u32;
    cut(out, &errs, if radius > 9.0 { 24_000 } else { 3_500 });
    (error, far)
}

/// So viele Dreiecke darf das nahe Netz haben
fn budget(radius: f32, total: usize, floor: usize) -> usize {
    if radius > 9.0 { 180_000 } else { (total / 4).clamp(floor, 60_000) }
}

/// Schnitt mit höchstens `target` Dreiecken anhängen. `errs`: alle Fehler im Netz, aufsteigend. Liefert den Fehler.
fn cut(out: &mut Mesh, errs: &[f32], target: usize) -> f32 {
    let tris_at = |e: f32| out.clusters.iter().filter(|c| c.in_cut(e)).map(|c| c.tris()).sum::<usize>();
    let (mut a, mut b) = (0, errs.len() - 1);
    while a < b {
        let mid = (a + b) / 2;
        if tris_at(errs[mid]) <= target { b = mid } else { a = mid + 1 }
    }
    let error = errs[a];
    let (mut indices, mut materials) = (vec![], vec![]);
    for c in out.clusters.iter().filter(|c| c.in_cut(error)) {
        for t in 0..c.tris() {
            indices.extend(out.corners(c, t));
            materials.push(c.material());
        }
    }
    out.rt_indices.extend(indices);
    out.rt_materials.extend(materials);
    error
}
