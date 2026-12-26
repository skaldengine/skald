use super::*;
use glam::{Vec3, Vec3Swizzles};
use std::sync::Arc;

fn road(name: &str, a: [f32; 2], b: [f32; 2]) -> Lay {
    let (a, b) = (Vec3::new(a[0], 0.0, a[1]), Vec3::new(b[0], 0.0, b[1]));
    let n = (a.distance(b) / 4.0) as usize;
    let points = (0..=n).map(|i| a.lerp(b, i as f32 / n as f32)).collect();
    Lay { name: name.into(), points, width: 7.0, speed: 14.0, lanes: 1, ..Default::default() }
}
fn plus() -> Vec<Lay> {
    vec![road("we", [-300.0, 0.0], [300.0, 0.0]), road("ns", [0.0, -300.0], [0.0, 300.0])]
}
fn ruled(rule: Rule) -> TrafficDesc {
    TrafficDesc { junction: vec![CrossDesc { rule, ..Default::default() }], ..Default::default() }
}
fn flow(net: Net, count: usize) -> Flow {
    Flow::new(Arc::new(net), vec![Kind { long: 2.2, half: 0.9, pull: 2.0 }], &[1.0], count, 7)
}
fn closest(f: &Flow) -> f32 {
    let all: Vec<Vec3> = f.agents.iter().map(|a| a.spot(&f.net, 0.0).0).collect();
    let mut best = f32::MAX;
    for i in 0..all.len() {
        (i + 1..all.len()).for_each(|j| best = best.min(all[i].distance(all[j])));
    }
    best
}

#[test]
fn a_crossing_has_all_its_ways() {
    let n = Net::build(&plus(), &TrafficDesc::default()).unwrap();
    assert_eq!((n.nodes.len(), n.nodes[0].arms.len(), n.nodes[0].phases), (1, 4, 2));
    assert!(n.nodes[0].pos.length() < 0.1);
    let lanes = n.links.iter().filter(|l| l.lane()).count();
    let turns: Vec<_> = n.links.iter().filter(|l| matches!(l.kind, LinkKind::Turn { .. })).collect();
    let backs = n.links.iter().filter(|l| l.kind == LinkKind::Back).count();
    assert_eq!((lanes, turns.len(), backs), (8, 12, 4));
    assert!(turns.iter().all(|t| !t.foes.is_empty() && t.next.len() == 1));
    let (l, s, far) = n.nearest(Vec3::new(-100.0, 0.0, 1.0), Some(glam::Vec2::X)).unwrap();
    let (at, dir) = n.links[l as usize].path.at(s);
    assert!(dir.x > 0.99 && (at.z - 1.75).abs() < 0.05 && far < 0.8, "{at} {dir}");
}
#[test]
fn a_bridge_is_no_crossing_and_an_end_is_one() {
    let mut all = plus();
    all[1].points.iter_mut().for_each(|p| p.y = 6.0);
    assert!(Net::build(&all, &TrafficDesc::default()).unwrap().nodes.is_empty());
    let all = [road("we", [-300.0, 0.0], [300.0, 0.0]), road("up", [40.0, -200.0], [40.0, -3.0])];
    let n = Net::build(&all, &TrafficDesc::default()).unwrap();
    assert_eq!((n.nodes.len(), n.nodes[0].arms.len()), (1, 3));
    let arms = &n.nodes[0].arms;
    let stem = arms.iter().find(|a| a.road == 1).unwrap();
    assert!(arms.iter().filter(|a| a.road == 0).all(|a| a.rank > stem.rank + 1.0), "the through road goes first");
}
#[test]
fn nobody_collides_and_nobody_waits_forever() {
    for rule in [Rule::Priority, Rule::Right, Rule::Stop, Rule::Lights] {
        let mut f = flow(Net::build(&plus(), &ruled(rule)).unwrap(), 26);
        assert_eq!(f.agents.len(), 26);
        let mut close = f32::MAX;
        let mut went = vec![0.0f32; f.agents.len()];
        for k in 0..60 * 240 {
            f.step(1.0 / 60.0, &[]);
            if k > 300 {
                close = close.min(closest(&f));
            }
            if k > 60 * 120 {
                f.agents.iter().zip(&mut went).for_each(|(a, w)| *w += a.v / 60.0);
            }
        }
        assert!(close > 1.7, "{rule:?}: {close} m between two cars");
        let least = went.iter().copied().fold(f32::MAX, f32::min);
        assert!(least > 150.0, "{rule:?}: one car only came {least} m far in two minutes");
    }
}
#[test]
fn red_means_stop() {
    let mut f = flow(Net::build(&plus(), &ruled(Rule::Lights)).unwrap(), 20);
    for _ in 0..60 * 120 {
        let was: Vec<u32> = f.agents.iter().map(|a| a.link).collect();
        f.step(1.0 / 60.0, &[]);
        for (a, was) in f.agents.iter().zip(was).filter(|(a, was)| a.link != *was) {
            let LinkKind::Turn { node, from, .. } = f.net.links[a.link as usize].kind else { continue };
            let light = |t: f64| f.net.nodes[node as usize].light(node as usize, from as usize, t);
            assert!((0..14).any(|k| light(f.now - k as f64 * 0.25) != Light::Red), "from {was} at {}", f.now);
        }
    }
}
#[test]
fn lights_go_on_changing_after_a_week() {
    let mut f = flow(Net::build(&plus(), &ruled(Rule::Lights)).unwrap(), 20);
    f.now = 7.0 * 86400.0;
    let light = |f: &Flow| f.net.nodes[0].light(0, 0, f.now);
    let mut seen = vec![light(&f)];
    for _ in 0..60 * 60 {
        f.step(1.0 / 60.0, &[]);
        seen.push(light(&f));
    }
    assert!((f.now - 7.0 * 86400.0 - 60.0).abs() < 1e-3, "a minute lasted {}", f.now - 7.0 * 86400.0);
    assert!([Light::Green, Light::Yellow, Light::Red].iter().all(|l| seen.contains(l)));
}
#[test]
fn a_parked_car_is_passed_when_the_other_lane_is_free() {
    let mut f = flow(Net::build(&[road("we", [-300.0, 0.0], [300.0, 0.0])], &TrafficDesc::default()).unwrap(), 1);
    let at = |x: f32, z: f32| Thing {
        who: NONE,
        pos: Vec3::new(x, 0.0, z),
        vel: Vec3::ZERO,
        dir: Vec3::X,
        long: 2.2,
        half: 0.9,
    };
    let stuck = [at(0.0, 1.75), at(60.0, -1.75)];
    let (mut near, mut far) = (f32::MAX, 0.0f32);
    for _ in 0..60 * 150 {
        f.step(1.0 / 60.0, &stuck);
        let a = &f.agents[0];
        let p = a.spot(&f.net, 0.0).0;
        near = stuck.iter().fold(near, |m, t| m.min(t.pos.distance(p)));
        far = far.max(a.aside.abs());
    }
    assert!(near > 1.9 && far > 1.9, "{near} m apart, {far} m aside");
    assert!(f.agents[0].v > 1.0, "it still waits");
}
#[test]
fn it_brakes_for_somebody_who_steps_out() {
    let mut f = flow(Net::build(&[road("we", [-300.0, 0.0], [300.0, 0.0])], &TrafficDesc::default()).unwrap(), 1);
    (0..60).for_each(|_| f.step(1.0 / 60.0, &[]));
    let (p, d) = f.agents[0].spot(&f.net, 30.0);
    let wall = Thing { who: NONE, pos: p.with_z(0.0), vel: Vec3::ZERO, dir: Vec3::Z, long: 6.0, half: 0.3 };
    let mut honks = 0;
    for _ in 0..600 {
        f.step(1.0 / 60.0, &[wall]);
        honks += f.notes.len();
    }
    let gap = (p - f.agents[0].spot(&f.net, 0.0).0).dot(d);
    assert!(f.agents[0].v < 0.1 && gap > 2.4, "{gap} m");
    assert!(honks > 0);
}
#[test]
fn whoever_was_pushed_aside_on_a_crossing_drives_on_from_there() {
    let mut f = flow(Net::build(&plus(), &ruled(Rule::Lights)).unwrap(), 20);
    let mut ways = std::collections::BTreeSet::new();
    for _ in 0..60 * 240 {
        f.step(1.0 / 60.0, &[]);
        let inside = |a: &Agent| {
            let l = &f.net.links[a.link as usize];
            matches!(l.kind, LinkKind::Turn { .. }) && a.s > l.path.len * 0.4 && a.s < l.path.len * 0.6
        };
        let Some(i) = f.agents.iter().position(inside).filter(|i| ways.insert(f.agents[*i].link)) else { continue };
        let (link, (pos, dir)) = (f.agents[i].link, f.agents[i].spot(&f.net, 0.0));
        f.agents[i].loose = true;
        (0..30).for_each(|_| f.step(1.0 / 60.0, &[]));
        assert!(f.rejoin(i, pos + super::path::right(dir) * 0.8, dir), "it stands on way {link} forever");
        assert_eq!(f.agents[i].link, link);
        assert!((f.agents[i].spot(&f.net, 0.0).0 - pos).length() < 1.2);
        (0..60 * 20).for_each(|_| f.step(1.0 / 60.0, &[]));
        assert!(f.agents[i].link != link, "it never left the crossing");
    }
    assert!(ways.len() > 3, "only {} ways were tried", ways.len());
}
#[test]
fn a_route_follows_the_lanes() {
    let n = Net::build(&plus(), &TrafficDesc::default()).unwrap();
    let way = n.route(Vec3::new(-200.0, 0.0, 2.0), Vec3::new(2.0, 0.0, -200.0), Some(Vec3::X)).unwrap();
    assert!(way[0].distance(Vec3::new(-200.0, 0.0, 1.75)) < 0.1);
    assert!(way.last().unwrap().distance(Vec3::new(1.75, 0.0, -200.0)) < 0.1, "{:?}", way.last());
    assert!(way.windows(2).all(|w| w[0].xz().distance(w[1].xz()) < 9.0));
}
#[test]
fn every_run_is_the_same() {
    let go = || {
        let mut f = flow(Net::build(&plus(), &TrafficDesc::default()).unwrap(), 20);
        (0..1800).for_each(|_| f.step(1.0 / 60.0, &[]));
        f.agents
    };
    assert_eq!(go(), go());
}
