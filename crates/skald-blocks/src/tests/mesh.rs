//! Netze und welche davon zu sehen sind.
use super::{FLAT, HILLS, cell, stand};
use crate::{
    Key,
    cell::index,
    net::{Known, Ring, net},
};
use glam::{IVec3, Vec3};

#[test]
fn a_flat_world_is_one_square_per_piece() {
    let s = stand(FLAT);
    let top = Key::of(IVec3::new(0, 32, 0));
    let n = net(&s, top);
    // Eine Fläche oben. Am Rand steht nebenan dasselbe
    assert_eq!(n.quads.len(), 1 + 4, "the ground and four skirts: {:?}", n.quads);
    let up = n.quads.iter().find(|q| q.side == 3).unwrap();
    assert_eq!(up.open, [255; 4]);
    let area = (up.at[1] - up.at[0]).cross(up.at[3] - up.at[0]);
    assert!((area.length() - 1024.0).abs() < 1.0 && area.y > 0.0, "{area}");
    assert!(net(&s, Key::of(IVec3::new(0, 60, 0))).quads.iter().all(|q| q.at[0].y < 32.0));
}
#[test]
fn a_block_on_the_ground_darkens_its_corners() {
    let s = stand(FLAT);
    s.set(IVec3::new(8, 33, 8), cell(&s, "stone")).unwrap();
    let n = net(&s, Key::of(IVec3::new(8, 33, 8)));
    let up: Vec<_> = n.quads.iter().filter(|q| q.side == 3).collect();
    assert!(up.iter().any(|q| q.open.iter().any(|o| *o < 255)));
    // Zusammen immer noch die ganze Fläche
    let area: f32 = up.iter().map(|q| (q.at[1] - q.at[0]).cross(q.at[3] - q.at[0]).length()).sum();
    assert!((area - 1024.0).abs() < 2.0, "{area}");
    for q in &n.quads {
        let face = (q.at[1] - q.at[0]).cross(q.at[2] - q.at[0]);
        assert!(face.dot(q.normal) > 0.0, "a square looks the wrong way: {q:?}");
    }
}
#[test]
fn glass_hides_nothing() {
    let s = stand(FLAT);
    s.set(IVec3::new(8, 33, 8), cell(&s, "glass"));
    s.set(IVec3::new(9, 33, 8), cell(&s, "glass"));
    let n = net(&s, Key::of(IVec3::new(8, 33, 8)));
    let glass = s.maker.stock.materials.iter().position(|m| m == "glass").unwrap() as u16;
    // Ein Kasten von zwei Blöcken: keine Scheibe in der Mitte
    assert_eq!(n.quads.iter().filter(|q| q.material == glass && (q.side == 0 || q.side == 1)).count(), 2);
}
#[test]
fn pieces_cover_everything_once() {
    let s = stand(HILLS);
    let ring = Ring::new(&s.maker.desc, 1.0);
    let (mut known, mut draw, mut want) = (Known::new(), vec![], vec![]);
    let eye = Vec3::new(130.0, 60.0, -77.0);
    for _ in 0..20 {
        ring.select(eye, &known, &mut draw, &mut want);
        known.extend(want.iter().copied());
        if want.is_empty() {
            break;
        }
    }
    assert!(want.is_empty() && draw.len() < 1500, "{}", draw.len());
    for i in 0..2000 {
        let a = i as f32 * 2.399;
        let r = (i as f32 / 2000.0) * 600.0;
        let p = eye + Vec3::new(a.cos() * r, (i % 120) as f32 - 58.0, a.sin() * r);
        let p = p.floor().as_ivec3();
        let over = draw.iter().filter(|k| p.cmpge(k.lo()).all() && p.cmplt(k.lo() + k.size()).all()).count();
        assert_eq!(over, 1, "{p}");
    }
    assert!(draw.iter().all(|k| ring.keep(*k, eye)));
}
#[test]
fn a_wall_is_there_from_afar() {
    let s = stand(FLAT);
    let stone = cell(&s, "stone");
    for x in 0..8 {
        for y in 33..41 {
            s.set(IVec3::new(x, y, 3), stone);
        }
    }
    let far = Key::new(2, IVec3::ZERO);
    let at = |p: IVec3| s.body(far).get(index(p / 4));
    assert_eq!(at(IVec3::new(2, 37, 3)), stone);
    assert!(at(IVec3::new(2, 37, 9)).is_air());
}
