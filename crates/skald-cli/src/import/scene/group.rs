//! Was mehrmals in der Datei steht, wird ein Modell mit vielen Plätzen. Eine Lage aus der Datei besteht dafür aus zwei
//! Teilen: Was sich mit Ort, Drehung und Größe sagen lässt, steht in der Szene, der Rest steckt im Modell.
use super::{moves::Moves, text::even};
use crate::import::{
    convert::has_faces,
    roles::{Role, covered},
    source::Source,
};
use anyhow::{Result, ensure};
use glam::{Mat4, Quat, Vec3, Vec4};
use std::{
    cmp::Reverse,
    collections::{BTreeSet, HashMap, HashSet},
    f32::consts::{FRAC_PI_2, PI},
};

/// So viele Dinge und so viele Modelle nimmt der Import in eine Szene
const THINGS: usize = 200_000;
const MODELS: usize = 5000;
/// So viele Formen desselben Netzes werden verglichen, bevor es ein eigenes Modell gibt
const LOOK: usize = 64;
/// Weiter weg steht nichts
const FAR: f32 = 1e6;
/// Achsen eines Netzes, die oben sein können, die üblichen zuerst
const UP: [Vec3; 6] = [Vec3::Y, Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X, Vec3::NEG_Y];

/// Platz eines Dings
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub pos: Vec3,
    pub turn: Quat,
    pub scale: Vec3,
}
/// Wie ein Platz zu einem Knoten gehört, der sich bewegt
#[derive(Clone, Copy)]
pub struct Moved {
    pub node: usize,
    /// Vom Knoten zum Netz, in den Achsen von Skald
    pub by: Mat4,
    /// Lage, zu der der Platz gehört
    pub rest: Mat4,
}
/// Ein Modell und wo es überall steht
pub struct Group {
    /// Knoten, dessen Netz es ist
    pub node: usize,
    /// Vom Netz, schon in den Achsen von Skald, zum Modell
    pub form: Mat4,
    back: Mat4,
    pub rows: Vec<Row>,
    /// Je Platz sein Knoten
    pub nodes: Vec<usize>,
    /// Je Platz, ob sich da etwas bewegt
    pub moved: Vec<Option<Moved>>,
    /// Unsichtbar, nur zum Dagegenstoßen
    pub solid: bool,
    /// Die Datei hat dafür einen eigenen Körper
    pub covered: bool,
    /// Hat eine Haut: Es bleibt in seiner Haltung und steht nur einmal da
    pub posed: bool,
}

pub fn collect(
    file: &Source,
    moves: &Moves,
    done: &HashSet<usize>,
    notes: &mut BTreeSet<String>,
) -> Result<Vec<Group>> {
    let back = file.base.inverse();
    let own = covered(file.doc, &file.nodes, &file.roles);
    let (mut spots, mut thin): (Vec<(usize, Mat4, Option<Moved>)>, usize) = (vec![], 0);
    let mut out: Vec<Group> = vec![];
    for (k, n) in file.nodes.iter().enumerate() {
        if file.roles[k] == Role::Coarse || done.contains(&k) || !has_faces(file.doc, n) {
            continue;
        }
        if n.skin.is_some() {
            notes.insert(format!(
                "'{}' has a skeleton and stands still in its pose. In a scene only humans and animals move",
                n.name
            ));
            ensure!(out.len() < MODELS, "more than {MODELS} different things do not fit into a scene");
            let row = Row { pos: Vec3::ZERO, turn: Quat::IDENTITY, scale: Vec3::ONE };
            let form = Mat4::IDENTITY;
            let (rows, nodes, moved) = (vec![row], vec![k], vec![None]);
            out.push(Group {
                node: k,
                form,
                back: form,
                rows,
                nodes,
                moved,
                solid: false,
                covered: false,
                posed: true,
            });
            continue;
        }
        let copies = file.doc.instances(n.index)?.unwrap_or(vec![Mat4::IDENTITY]);
        ensure!(spots.len() + copies.len() <= THINGS, "more than {THINGS} things do not fit into a scene");
        let (moving, place) = (moves.any(k), moves.shown(file, k));
        for by in copies {
            let by = by * back;
            let m = file.base * place * by;
            ensure!(
                m.is_finite() && m.w_axis.truncate().abs().max_element() < FAR,
                "'{}' stands more than 1000 km away. If the unit is wrong, import with --scale",
                n.name
            );
            let moved = moving.then_some(Moved { node: k, by, rest: m });
            if flat(&m) { thin += 1 } else { spots.push((k, m, moved)) }
        }
    }
    if thin > 0 {
        notes.insert(format!("{thin} things without any thickness are left out: their scale is 0"));
    }
    let mesh = |k: usize| file.nodes[k].mesh.unwrap_or_default();
    let up = upright(spots.iter().map(|(k, m, _)| (mesh(*k), *m)));
    let mut known: HashMap<(usize, bool), Vec<usize>> = HashMap::new();
    for (k, m, moved) in spots {
        let solid = file.roles[k] == Role::Solid;
        let same = known.entry((mesh(k), solid)).or_default();
        let near = same.iter().rev().take(LOOK).find_map(|g| Some((*g, row(&m, &out[*g].back)?)));
        // Ein Skript kennt nur eine Größe für alle Richtungen
        let near = near.filter(|(_, r)| moved.is_none() || even(r.scale));
        let at = match near {
            Some((g, r)) => {
                out[g].rows.push(r);
                out[g].nodes.push(k);
                out[g].moved.push(moved);
                g
            }
            None => {
                ensure!(out.len() < MODELS, "more than {MODELS} different things do not fit into a scene");
                let form = form(&m, up.get(&mesh(k)).copied().unwrap_or(0));
                let back = form.inverse();
                let own = Row { pos: m.w_axis.truncate(), turn: Quat::IDENTITY, scale: Vec3::ONE };
                let rows = vec![row(&m, &back).unwrap_or(own)];
                let (nodes, moved) = (vec![k], vec![moved]);
                out.push(Group { node: k, form, back, rows, nodes, moved, solid, covered: false, posed: false });
                same.push(out.len() - 1);
                out.len() - 1
            }
        };
        out[at].covered |= own.contains(&k);
    }
    // Körper zuletzt: Sie borgen sich ein Material von dem, was man sieht
    out.sort_by_key(|g| g.solid);
    Ok(out)
}
/// Auf nichts zusammengedrückt: So verstecken manche Programme etwas
pub fn flat(m: &Mat4) -> bool {
    let size = m.x_axis.length() * m.y_axis.length() * m.z_axis.length();
    m.determinant().abs() <= 1e-9 * size
}
/// Welche Achse je Netz meistens nach oben zeigt, als Stelle in `UP`
fn upright(spots: impl Iterator<Item = (usize, Mat4)>) -> HashMap<usize, usize> {
    let mut votes: HashMap<usize, [usize; 6]> = HashMap::new();
    for (mesh, m) in spots {
        let Some((_, q)) = apart(&m) else { continue };
        let u = q.inverse() * Vec3::Y;
        let best = (0..6).max_by(|a, b| u.dot(UP[*a]).total_cmp(&u.dot(UP[*b]))).unwrap_or(0);
        votes.entry(mesh).or_default()[best] += 1;
    }
    let most = |v: [usize; 6]| (0..6).max_by_key(|k| (v[*k], Reverse(*k))).unwrap_or(0);
    votes.into_iter().map(|(m, v)| (m, most(v))).collect()
}
/// Drehung, die eine Achse aus `UP` nach oben bringt
fn raise(axis: usize) -> Quat {
    match axis {
        1 => Quat::from_rotation_x(-FRAC_PI_2),
        2 => Quat::from_rotation_x(FRAC_PI_2),
        3 => Quat::from_rotation_z(FRAC_PI_2),
        4 => Quat::from_rotation_z(-FRAC_PI_2),
        5 => Quat::from_rotation_x(PI),
        _ => Quat::IDENTITY,
    }
}
/// Was im Modell steckt: seine Größe und dass es aufrecht steht, bei Verzerrtem und Gespiegeltem alles
fn form(m: &Mat4, up: usize) -> Mat4 {
    match apart(m) {
        Some((scale, _)) => Mat4::from_quat(raise(up)) * Mat4::from_scale(scale),
        None => linear(m),
    }
}
fn linear(m: &Mat4) -> Mat4 {
    Mat4 { w_axis: Vec4::W, ..*m }
}
/// Platz eines Dings, wenn das Modell schon die Form hat, die `back` zurücknimmt
fn row(m: &Mat4, back: &Mat4) -> Option<Row> {
    let (scale, turn) = apart(&(linear(m) * *back))?;
    Some(Row { pos: m.w_axis.truncate(), turn, scale })
}
/// Größe und Drehung. Nichts, wenn es verzerrt oder gespiegelt ist
fn apart(m: &Mat4) -> Option<(Vec3, Quat)> {
    let m = linear(m);
    if m.determinant() <= 0.0 {
        return None;
    }
    let (scale, turn, _) = m.to_scale_rotation_translation();
    let turn = turn.normalize();
    let same = Mat4::from_quat(turn) * Mat4::from_scale(scale);
    let off = (0..3).map(|k| (m.col(k) - same.col(k)).length() / scale[k]).fold(0.0, f32::max);
    (off < 2e-3).then_some((scale, turn))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn of(scale: Vec3, turn: Quat, pos: Vec3) -> Mat4 {
        Mat4::from_scale_rotation_translation(scale, turn, pos)
    }
    fn back(form: &Mat4, r: &Row) -> Mat4 {
        of(r.scale, r.turn, r.pos) * *form
    }
    #[test]
    fn model_and_place_together_are_the_thing_in_the_file() {
        let lying = Quat::from_rotation_x(-FRAC_PI_2);
        let a = of(Vec3::new(100.0, 100.0, 50.0), Quat::from_rotation_y(0.7) * lying, Vec3::new(1.0, 2.0, 3.0));
        let b = of(Vec3::new(50.0, 100.0, 150.0), Quat::from_rotation_y(-2.0) * lying, Vec3::X);
        let up = upright([(4, a), (4, b), (7, Mat4::IDENTITY)].into_iter());
        assert_eq!((UP[up[&4]], up[&7]), (Vec3::Z, 0));
        let f = form(&a, up[&4]);
        for m in [a, b] {
            let r = row(&m, &f.inverse()).unwrap();
            assert!(back(&f, &r).abs_diff_eq(m, 1e-2), "{r:?}");
            assert!((r.turn * Vec3::Y).distance(Vec3::Y) < 1e-3, "it only turns around the vertical axis");
        }
        assert!(row(&a, &f.inverse()).unwrap().scale.distance(Vec3::ONE) < 1e-4, "the model has its real size");
        for k in 0..6 {
            assert!((raise(k) * UP[k]).distance(Vec3::Y) < 1e-5, "{k}");
        }
    }
    #[test]
    fn what_no_place_can_say_goes_into_the_model() {
        let mirrored = of(Vec3::new(-1.0, 1.0, 1.0), Quat::from_rotation_y(0.3), Vec3::Z);
        let sheared = Mat4 { y_axis: Vec4::new(0.5, 1.0, 0.0, 0.0), ..Mat4::IDENTITY };
        for m in [mirrored, sheared] {
            assert!(apart(&m).is_none());
            let f = form(&m, 0);
            let r = row(&m, &f.inverse()).unwrap();
            assert!(back(&f, &r).abs_diff_eq(m, 1e-4));
            // Dasselbe noch einmal, nur gedreht, braucht kein zweites Modell
            assert!(row(&(Mat4::from_rotation_y(1.0) * m), &f.inverse()).is_some());
        }
    }
}
