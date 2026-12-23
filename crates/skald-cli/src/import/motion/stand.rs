//! Eine Haltung suchen, in der die Figur aufrecht steht: die Bindung, das erste Bild oder das beste Bild der Aufnahme.
use super::{
    bones::Bones,
    source::{Place, Source},
};
use anyhow::{Result, ensure};
use glam::Vec3;
use skald_asset::motion::Human as H;

/// Wie sehr eine Haltung zum Vergleichen taugt, 1 = steht gerade mit hängenden oder seitlich gestreckten Armen
pub fn score(b: &Bones, f: &[Place]) -> f32 {
    let p = |k: usize| f[b[k].unwrap()].1;
    let feet = (p(H::FOOT[0]) + p(H::FOOT[1])) * 0.5;
    let up = (p(H::HEAD) - feet).normalize_or_zero();
    let k = (0..3).max_by(|a, c| up[*a].abs().total_cmp(&up[*c].abs())).unwrap();
    let up = up * (up[k].abs() / 0.98).min(1.0);
    let right = (p(H::LEG[1]) - p(H::LEG[0])).normalize_or_zero();
    let ahead = Vec3::cross(up, right).normalize_or_zero();
    let dir = |a: usize, c: usize| (p(c) - p(a)).normalize_or_zero();
    let mut s = up.length() * (1.0 - right.dot(up).abs());
    for k in 0..2 {
        s *= (-dir(H::LEG[k], H::SHIN[k]).dot(up)).max(0.0) * (-dir(H::SHIN[k], H::FOOT[k]).dot(up)).max(0.0);
        for (a, c) in [(H::ARM, H::FORE), (H::FORE, H::HAND)] {
            let d = dir(a[k], c[k]);
            s *= 1.0 - (d.dot(ahead).abs() - 0.15).max(0.0);
            s *= 1.0 - d.dot(up).max(0.0);
        }
        if b[H::TOE[k]].is_some() {
            s *= dir(H::FOOT[k], H::TOE[k]).dot(ahead).max(0.0).powf(0.25);
        }
    }
    let spine = dir(H::HIPS, H::CHEST).dot(up).max(0.0) * dir(H::CHEST, H::HEAD).dot(up).max(0.0);
    s * spine
}
pub fn find(s: &Source, b: &Bones) -> Result<(Vec<Place>, String)> {
    if score(b, &s.rest) > 0.8 {
        return Ok((s.rest.clone(), "rest pose".into()));
    }
    if score(b, &s.frames[0]) > 0.8 {
        return Ok((s.frames[0].clone(), "first frame".into()));
    }
    let i = (0..s.frames.len()).max_by(|x, y| score(b, &s.frames[*x]).total_cmp(&score(b, &s.frames[*y]))).unwrap();
    let q = score(b, &s.frames[i]);
    ensure!(
        q > 0.35,
        "no frame shows the figure standing upright, which is needed to compare the skeletons. \
         Name one of another file with `ref`"
    );
    Ok((s.frames[i].clone(), format!("frame at {:.2} s, {:.0} % upright", i as f32 / s.rate, q * 100.0)))
}
