//! Woher die Straßen des Verkehrs kommen: aus dem Land der Szene, oder aus Punkten in `[[traffic.road]]`.
use crate::world::World;
use anyhow::{Result, bail, ensure};
use glam::Vec3;
use skald_drive::street::{Lay, LayDesc, TrafficDesc};
use skald_land::{Line, desc::SplineKind};

/// Abstand der Punkte, m
const STEP: f32 = 3.0;
/// So breit muss eine Straße sein, damit zwei aneinander vorbeikommen, und so breit ist eine Spur sonst, m
const TWO: f32 = 4.6;
const LANE: f32 = 3.1;
/// Breite ohne Angabe, m
const WIDE: f32 = 7.0;

pub(super) fn lays(w: &World, d: &TrafficDesc) -> Result<Vec<Lay>> {
    let country = w.scape.as_ref().map(|s| s.country.clone());
    let lines = country.iter().flat_map(|c| &c.land.lines);
    let roads: Vec<&Line> = lines.filter(|l| l.kind == SplineKind::Road && l.way.length() > STEP * 2.0).collect();
    let have = || roads.iter().map(|l| l.name.as_str()).collect::<Vec<_>>().join(", ");
    let own = |n: &str| d.road.iter().find(|r| r.name == n);
    for n in &d.roads {
        ensure!(roads.iter().any(|l| l.name == *n), "traffic.roads: the land has no road '{n}'. Available: {}", have());
    }
    let mut out = vec![];
    for l in &roads {
        let told = own(&l.name);
        if told.is_some_and(|r| r.off) || !d.roads.is_empty() && !d.roads.contains(&l.name) {
            continue;
        }
        let r = told.cloned().unwrap_or_default();
        let len = l.way.length();
        let n = (len / STEP).ceil() as usize;
        let spots = || (0..=n).map(move |i| l.way.at(i as f32 * len / n as f32));
        let width = r.width.unwrap_or_else(|| spots().map(|s| s.width).sum::<f32>() / (n + 1) as f32);
        // Auf einem schmalen Weg fährt nur jemand, wenn die Szene es ausdrücklich will
        if told.is_none() && width < TWO && d.roads.is_empty() {
            continue;
        }
        let mut points: Vec<Vec3> = spots().map(|s| s.pos).collect();
        let closed = l.way.closed();
        if closed && let Some(p) = points.last_mut() {
            *p = l.way.at(0.0).pos;
        }
        let speed = r.speed.or((l.desc.speed > 0.0).then_some(l.desc.speed));
        out.push(lay(&LayDesc { name: l.name.clone(), closed, speed, ..r }, points, width, d)?);
    }
    for r in &d.road {
        if r.points.is_empty() {
            ensure!(
                roads.iter().any(|l| l.name == r.name),
                "[[traffic.road]] '{}' has no points, and the scene has no land with a road of this name. Available: {}",
                r.name,
                have()
            );
        } else if !r.off {
            out.push(lay(r, dense(w, r), r.width.unwrap_or(WIDE), d)?);
        }
    }
    if out.is_empty() {
        bail!("[traffic] has no road. Give points in [[traffic.road]], or a land with a road at least {TWO} m wide");
    }
    Ok(out)
}
fn lay(r: &LayDesc, points: Vec<Vec3>, width: f32, d: &TrafficDesc) -> Result<Lay> {
    ensure!(
        r.one_way || width >= TWO,
        "the road '{}' is {width:.1} m wide, too narrow for two cars to pass. In [[traffic.road]] set width, one_way = \
         true or off = true",
        r.name
    );
    let half = if r.one_way { width } else { width * 0.5 };
    let lanes = r.lanes.unwrap_or(((half / LANE) as u32).clamp(1, 4));
    ensure!(
        half / lanes as f32 >= 2.2,
        "the road '{}' is {width:.1} m wide, too narrow for {lanes} lanes in each direction",
        r.name
    );
    let speed = r.speed.unwrap_or(d.speed) / 3.6;
    Ok(Lay {
        name: r.name.clone(),
        points,
        closed: r.closed,
        width,
        speed,
        lanes,
        one_way: r.one_way,
        priority: r.priority,
    })
}
/// Zwischen den Ecken alle paar Meter ein Punkt. Die Höhe zählt ab dem Boden
fn dense(w: &World, r: &LayDesc) -> Vec<Vec3> {
    let mut ends = r.points.clone();
    ends.extend(r.closed.then(|| r.points[0]));
    let round = rounded(&ends, r.closed);
    let mut out: Vec<Vec3> = vec![];
    for p in round.windows(2) {
        let n = (p[0].distance(p[1]) / STEP).ceil().max(1.0) as usize;
        out.extend((0..n).map(|i| p[0].lerp(p[1], i as f32 / n as f32)));
    }
    out.extend(round.last());
    out.iter_mut().for_each(|p| p.y += w.ground(p.x, p.z));
    out
}
/// Ecken abrunden: Um eine scharfe käme niemand herum, ohne beinahe zu stehen
fn rounded(p: &[Vec3], closed: bool) -> Vec<Vec3> {
    /// So weit vor der Ecke beginnt der Bogen, m
    const REACH: f32 = 12.0;
    let n = p.len();
    let bend = |a: Vec3, c: Vec3, b: Vec3| {
        let (u, v) = (a - c, b - c);
        let near = REACH.min(u.length() * 0.45).min(v.length() * 0.45);
        let (from, to) = (c + u.normalize_or_zero() * near, c + v.normalize_or_zero() * near);
        (0..=6).map(move |i| {
            let t = i as f32 / 6.0;
            from.lerp(c, t).lerp(c.lerp(to, t), t)
        })
    };
    let mut out = vec![];
    if closed {
        for i in 0..n - 1 {
            out.extend(bend(p[(i + n - 2) % (n - 1)], p[i], p[i + 1]));
        }
        out.push(out[0]);
    } else {
        out.push(p[0]);
        (1..n - 1).for_each(|i| out.extend(bend(p[i - 1], p[i], p[i + 1])));
        out.push(p[n - 1]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_become_bends_and_a_ring_closes() {
        let p = [[0.0, 0.0], [100.0, 0.0], [100.0, 80.0], [0.0, 80.0]].map(|p| Vec3::new(p[0], 0.0, p[1]));
        let open = rounded(&p, false);
        assert_eq!((open[0], open[open.len() - 1]), (p[0], p[3]));
        assert!(open.iter().all(|q| q.distance(p[1]) > 3.0), "the corner is still there");
        let mut ring = p.to_vec();
        ring.push(p[0]);
        let ring = rounded(&ring, true);
        assert_eq!(ring[0], ring[ring.len() - 1]);
        assert!(ring.iter().all(|q| p.iter().all(|c| q.distance(*c) > 3.0)));
    }
    #[test]
    fn a_narrow_road_needs_one_way() {
        let d = TrafficDesc::default();
        let r = LayDesc { name: "lane".into(), ..Default::default() };
        let points = vec![Vec3::ZERO, Vec3::X * 50.0];
        assert!(lay(&r, points.clone(), 4.0, &d).unwrap_err().to_string().contains("one_way"));
        let one = LayDesc { one_way: true, ..r.clone() };
        assert_eq!(lay(&one, points.clone(), 4.0, &d).unwrap().lanes, 1);
        assert_eq!(lay(&r, points, 14.0, &d).unwrap().lanes, 2);
    }
}
