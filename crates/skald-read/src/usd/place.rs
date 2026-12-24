//! Lage eines Dings zu seinem Elternding: eine Kette aus Verschieben, Drehen, Dehnen und ganzen Matrizen.
use super::{Prim, Val};
use glam::{DMat4, DQuat, DVec3};

/// Eigenschaften, deren Bewegung jemand braucht. Von den anderen genügt der erste Wert
pub fn moves(name: &str) -> bool {
    let bones = ["translations", "rotations", "scales"];
    name.starts_with("xformOp:") || bones.contains(&name)
}
/// Wert zu einer Zeit, dazwischen gemischt. Ohne Zeit der gewöhnliche
pub fn at(p: &super::Prop, time: Option<f64>) -> Option<Val> {
    let Some(t) = time.filter(|_| !p.samples.is_empty()) else { return p.now().cloned() };
    let k = p.samples.partition_point(|s| s.0 <= t);
    let (a, b) = (&p.samples[k.saturating_sub(1)], p.samples.get(k).unwrap_or(&p.samples[k.saturating_sub(1)]));
    let long = b.0 - a.0;
    if k == 0 || long < 1e-9 || a.1.nums.len() != b.1.nums.len() {
        return Some(a.1.clone());
    }
    let f = ((t - a.0) / long).clamp(0.0, 1.0);
    // Eine Drehung und ihr Gegenteil bedeuten dasselbe, also geht es den kurzen Weg
    let turn = p.kind.starts_with("quat");
    let mut v = a.1.clone();
    let wide = if turn { 4 } else { v.nums.len().max(1) };
    for (x, y) in v.nums.chunks_mut(wide).zip(b.1.nums.chunks(wide)) {
        let dot: f64 = x.iter().zip(y).map(|(x, y)| x * y).sum();
        let sign = if turn && dot < 0.0 { -1.0 } else { 1.0 };
        x.iter_mut().zip(y).for_each(|(x, y)| *x += (y * sign - *x) * f);
    }
    Some(v)
}
/// Drehung aus vier Zahlen, die reelle zuerst
pub fn turn(q: &[f64]) -> DQuat {
    let [w, x, y, z]: [f64; 4] = std::array::from_fn(|k| q.get(k).copied().unwrap_or(0.0));
    let q = DQuat::from_xyzw(x, y, z, w);
    if q.is_finite() && q.length() > 1e-9 { q.normalize() } else { DQuat::IDENTITY }
}
/// Matrizen stehen hier zeilenweise für Zeilenvektoren. Das ist dieselbe Reihenfolge wie spaltenweise für Spalten
pub fn matrix(v: &[f64]) -> Option<DMat4> {
    let m: [f64; 16] = v.get(..16)?.try_into().ok()?;
    Some(DMat4::from_cols_array(&m)).filter(|m| m.is_finite())
}
/// Ein Glied der Kette. `sort` ist zum Beispiel `rotateXYZ`
fn link(sort: &str, v: &[f64]) -> Option<DMat4> {
    let three = || Some(DVec3::new(*v.first()?, *v.get(1)?, *v.get(2)?));
    let axis = |c: u8| [DVec3::X, DVec3::Y, DVec3::Z][(c.clamp(b'X', b'Z') - b'X') as usize];
    if let Some(axes) = sort.strip_prefix("rotate") {
        // Die erste Achse dreht zuerst, steht als Spaltenmatrix also ganz rechts
        let all = axes.bytes().filter(|c| (b'X'..=b'Z').contains(c));
        let mut m = DMat4::IDENTITY;
        for c in all {
            let own = if axes.len() == 1 { 0 } else { (c - b'X') as usize };
            m = DMat4::from_axis_angle(axis(c), v.get(own)?.to_radians()) * m;
        }
        return Some(m);
    }
    Some(match sort {
        "translate" => DMat4::from_translation(three()?),
        "scale" => DMat4::from_scale(three()?),
        "orient" => DMat4::from_quat(turn(v)),
        "transform" => matrix(v)?,
        _ => {
            let (what, c) = sort.split_at_checked(sort.len().checked_sub(1)?)?;
            let c = c.bytes().next()?;
            let x = axis(c) * *v.first()?;
            match what {
                "translate" => DMat4::from_translation(x),
                "scale" => DMat4::from_scale(DVec3::ONE - axis(c) + x),
                _ => return None,
            }
        }
    })
}
/// Namen der Kette, und ob die Lage der Eltern nicht gilt
fn chain(p: &Prim) -> (Vec<&str>, bool) {
    let all = p.value("xformOpOrder").map_or(&[][..], |v| &v.texts);
    // Vor diesem Wort zählt nichts
    let from = all.iter().rposition(|n| n == "!resetXformStack!");
    (all[from.map_or(0, |k| k + 1)..].iter().map(String::as_str).collect(), from.is_some())
}
/// Lage zu einer Zeit, und ob sie ab ganz oben gilt statt ab dem Elternding
pub fn local(p: &Prim, time: Option<f64>) -> (DMat4, bool) {
    let (all, free) = chain(p);
    let mut m = DMat4::IDENTITY;
    for n in all {
        let own = n.strip_prefix("!invert!").unwrap_or(n);
        let sort = own.strip_prefix("xformOp:").unwrap_or(own).split(':').next().unwrap_or_default();
        let v = p.props.get(own).and_then(|p| at(p, time));
        let Some(o) = v.and_then(|v| link(sort, &v.nums)) else { continue };
        let o = if own.len() < n.len() { o.inverse() } else { o };
        if o.is_finite() {
            m *= o;
        }
    }
    (m, free)
}
/// Zeiten, zu denen sich die Lage ändert. Wo sich etwas weit dreht, stehen welche dazwischen, sonst ginge eine halbe
/// Umdrehung den falschen Weg
pub fn times(p: &Prim) -> Vec<f64> {
    let mut out: Vec<f64> = vec![];
    for n in chain(p).0 {
        let Some(a) = p.props.get(n.strip_prefix("!invert!").unwrap_or(n)) else { continue };
        out.extend(a.samples.iter().map(|s| s.0));
        if !n.contains("rotate") {
            continue;
        }
        for w in a.samples.windows(2) {
            let far = w[0].1.nums.iter().zip(&w[1].1.nums).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            let steps = (far / 60.0).ceil().clamp(1.0, 64.0) as u32;
            out.extend((1..steps).map(|k| w[0].0 + (w[1].0 - w[0].0) * k as f64 / steps as f64));
        }
    }
    out.retain(|t| t.is_finite());
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}
/// Verschiebung, Drehung und Größe. Eine Scherung geht dabei verloren
pub fn parts(m: &DMat4) -> ([f32; 3], [f32; 4], [f32; 3]) {
    let (s, r, t) = m.to_scale_rotation_translation();
    let r = if r.is_finite() { r.normalize() } else { DQuat::IDENTITY };
    (t.as_vec3().to_array(), r.as_quat().to_array(), s.as_vec3().to_array())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usd::Prop;
    use std::rc::Rc;
    fn thing(order: &[&str], ops: &[(&str, &[f64])]) -> Prim {
        let mut p = Prim::default();
        let val = |nums: &[f64], texts: &[&str]| {
            let texts = texts.iter().map(|t| t.to_string()).collect();
            Prop { value: Some(Rc::new(Val { wide: nums.len(), nums: nums.into(), texts })), ..Prop::default() }
        };
        p.props.insert("xformOpOrder".into(), val(&[], order));
        ops.iter().for_each(|(n, v)| drop(p.props.insert(n.to_string(), val(v, &[]))));
        p
    }
    fn near(p: &Prim, from: DVec3, to: DVec3) {
        let got = local(p, None).0.transform_point3(from);
        assert!((got - to).length() < 1e-9, "{got} instead of {to}");
    }
    #[test]
    fn a_chain_goes_from_the_inside_out() {
        let ops: [(&str, &[f64]); 3] = [
            ("xformOp:translate", &[1.0, 0.0, 0.0]),
            ("xformOp:rotateXYZ", &[90.0, 0.0, 90.0]),
            ("xformOp:scale", &[2.0; 3]),
        ];
        let p = thing(&["xformOp:translate", "xformOp:rotateXYZ", "xformOp:scale"], &ops);
        // y dreht um x nach z, und z bleibt bei der Drehung um z stehen
        near(&p, DVec3::Y, DVec3::new(1.0, 0.0, 2.0));
        near(&p, DVec3::X, DVec3::new(1.0, 2.0, 0.0));
        let around = ["xformOp:translate", "xformOp:rotateZ", "!invert!xformOp:translate"];
        let p = thing(&around, &[("xformOp:translate", &[1.0, 0.0, 0.0]), ("xformOp:rotateZ", &[180.0])]);
        near(&p, DVec3::ZERO, DVec3::X * 2.0);
        let p = thing(
            &["xformOp:translate", "!resetXformStack!", "xformOp:orient"],
            &[("xformOp:translate", &[9.0; 3]), ("xformOp:orient", &[0.0, 0.0, 0.0, 2.0])],
        );
        assert!(local(&p, None).1);
        near(&p, DVec3::X, DVec3::NEG_X);
    }
    #[test]
    fn a_full_turn_keeps_its_way() {
        let mut p = thing(&["xformOp:rotateY"], &[]);
        let key = |t: f64, x: f64| (t, Val { wide: 1, nums: vec![x], texts: vec![] });
        let samples = Rc::new(vec![key(0.0, 0.0), key(10.0, 360.0)]);
        p.props.insert("xformOp:rotateY".into(), Prop { samples, ..Prop::default() });
        assert_eq!(times(&p).len(), 7);
        let at = local(&p, Some(2.5)).0.transform_point3(DVec3::Z);
        assert!((at - DVec3::X).length() < 1e-9, "{at}");
    }
}
