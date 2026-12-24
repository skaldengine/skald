//! Prüfungen über das Ganze: Welt, Netz, Strahl, Wasser, Wege, Speichern.
mod mesh;
mod play;

use crate::{
    AIR, BlocksDesc, Cell, EDGE, Key, Maker, Stand, Wire,
    cell::{SIDES, index, inside, place},
};
use glam::{IVec2, IVec3, Vec3};
use std::sync::Arc;

const HILLS: &str = r#"
seed = 7
height = 128
sea = 40
water = "water"
bed = "bedrock"
[block.stone]
[block.bedrock]
hard = -1
[block.dirt]
[block.grass]
bottom = "dirt"
[block.sand]
falls = true
[block.coal]
[block.log]
[block.leaves]
clear = true
[block.planks]
[block.reed]
shape = "cross"
stands = true
[block.lamp]
light = { power = 2 }
[block.water]
shape = "liquid"
[[biome]]
name = "meadow"
base = 44
hills = 12
shore = "sand"
tree = [{ kind = "oak", percent = 20 }]
plant = [{ block = "reed", percent = 10 }]
[[biome]]
name = "peaks"
warm = 0.1
base = 60
peaks = 40
[tree.oak]
[[ore]]
block = "coal"
nests = 2
[[build]]
name = "hut"
every = 64
key = { P = "planks", L = "lamp" }
foot = "stone"
layers = ["PPP\nPPP\nPPP", "PPP\nP P\nP P", "PPP\nPLP\nPPP"]
"#;
/// Eine Welt ohne Hügel: Boden bis Schicht 32, darüber Luft
const FLAT: &str = r#"
height = 64
sea = 0
[block.stone]
[block.grass]
[block.glass]
clear = true
[block.sand]
falls = true
[block.water]
shape = "liquid"
[block.reed]
shape = "cross"
stands = true
[[biome]]
base = 32
hills = 0
top = "grass"
under = "stone"
[cave]
tunnels = 0
halls = 0
"#;
fn stand(text: &str) -> Stand {
    Stand::new(Arc::new(Maker::new(BlocksDesc::parse(&[("test".into(), text.into())]).unwrap())))
}
fn cell(s: &Stand, n: &str) -> Cell {
    s.maker.stock.cell(n).unwrap()
}

#[test]
fn the_same_place_is_always_the_same() {
    let (a, b) = (stand(HILLS), stand(HILLS));
    let keys: Vec<Key> = (0..64).map(|i| Key::new(0, IVec3::new(i % 4 - 2, i / 16, i / 4 % 4 - 2))).collect();
    let one: Vec<_> = keys.iter().map(|k| a.body(*k)).collect();
    // Andersherum gefragt kommt dasselbe heraus
    for (k, x) in keys.iter().zip(&one).rev() {
        assert_eq!(**x, *b.body(*k), "{k:?}");
    }
    let has = |n: &str| {
        let c = cell(&a, n);
        one.iter().any(|b| (0..crate::cell::CELLS).any(|i| b.get(i) == c))
    };
    for n in ["stone", "bedrock", "grass", "coal", "log", "leaves", "reed"] {
        assert!(has(n), "no {n}");
    }
}
#[test]
fn trees_and_houses_cross_borders() {
    let s = stand(HILLS);
    let (log, leaves) = (cell(&s, "log"), cell(&s, "leaves"));
    let near = s.near();
    let mut seen = 0;
    for x in -96..96 {
        for z in -96..96 {
            let c = s.maker.column(x, z);
            let p = IVec3::new(x, c.y + 1, z);
            if near.get(p) == log {
                seen += 1;
                let top = (0..12).map(|y| near.get(p + IVec3::Y * y)).any(|c| c == leaves);
                assert!(top, "the tree at {p} has no crown");
            }
        }
    }
    assert!(seen > 10, "{seen}");
}
#[test]
fn water_stays_where_it_belongs() {
    let s = stand(HILLS);
    let water = cell(&s, "water");
    let near = s.near();
    for x in -48..48 {
        for z in -48..48 {
            for y in 20..60 {
                let p = IVec3::new(x, y, z);
                if near.get(p) == water {
                    assert!(y < 40);
                    for d in SIDES.iter().filter(|d| d.y <= 0) {
                        assert!(!near.get(p + *d).is_air(), "water at {p} would run out");
                    }
                }
            }
        }
    }
}
#[test]
fn only_changes_are_kept() {
    let s = stand(HILLS);
    let p = IVec3::new(5, 70, -9);
    let was = s.get(p);
    assert!(s.edits().is_empty() && s.set(p, was).is_none());
    let turn = s.turn();
    s.set(p, cell(&s, "planks")).unwrap();
    let kept = s.edits();
    assert_eq!(kept.values().map(|m| m.len()).sum::<usize>(), 1);
    assert!(s.since(turn).1.contains(&Key::of(p)));
    s.set(p, was).unwrap();
    assert!(s.edits().is_empty(), "as on the first day");
    s.restore(kept);
    assert_eq!(s.get(p), cell(&s, "planks"));
    assert!(s.set(IVec3::new(0, 500, 0), was).is_none() && s.get(IVec3::new(0, 500, 0)) == AIR);
}
#[test]
fn edits_survive_a_file_and_new_blocks() {
    let s = stand(HILLS);
    for i in 0..300 {
        s.set(IVec3::new(i * 7 - 900, 50 + i % 30, i * 3), cell(&s, ["planks", "lamp", "stone"][i as usize % 3]));
    }
    let data = Wire::pack(&s.edits(), &s.maker.stock);
    assert_eq!(Wire::unpack(&data, &s.maker.stock).unwrap(), s.edits());
    // Ein Block mehr verschiebt alle Nummern
    let t = stand(&format!("{HILLS}\n[block.apple]\n"));
    let edits = Wire::unpack(&data, &t.maker.stock).unwrap();
    t.restore(edits);
    let p = IVec3::new(-900, 50, 0);
    assert_eq!((t.maker.stock.name(t.get(p)), s.maker.stock.name(s.get(p))), ("planks", "planks"));
    assert!(Wire::unpack(b"nonsense", &s.maker.stock).is_err());
    assert!(Wire::unpack(&data[..data.len() / 2], &s.maker.stock).is_err());
}
#[test]
fn numbers_and_places_agree() {
    for i in [0, 1, 31, 32, 1023, 1024, 32767] {
        assert_eq!(index(place(i)), i);
    }
    let p = IVec3::new(-1, 40, 33);
    assert_eq!(Key::of(p).lo() + inside(p), p);
    assert_eq!(Key::of(p), Key::new(0, IVec3::new(-1, 1, 1)));
    assert_eq!(Key::new(1, IVec3::new(-1, 0, 0)).away(Vec3::new(1.0, 5.0, 5.0)), 1.0);
    assert!(EDGE == 32 && Key::new(3, IVec3::ONE).parent() == Key::new(4, IVec3::ZERO));
}
#[test]
fn there_is_a_dry_place_to_begin() {
    let s = stand(HILLS);
    let p = s.maker.dry(IVec2::new(40, -20));
    assert!(s.maker.stock.is_solid(s.get(p - IVec3::Y)) && !s.maker.stock.is_solid(s.get(p)), "{p}");
}
#[test]
fn mistakes_have_names() {
    let bad = |a: &str, b: &str| {
        let t = HILLS.replace(a, b);
        assert_ne!(t, HILLS);
        format!("{:#}", BlocksDesc::parse(&[("test".into(), t)]).unwrap_err())
    };
    assert!(bad("height = 128", "height = 100").contains("multiple of 32"));
    assert!(bad("kind = \"oak\"", "kind = \"fir\"").contains("[tree.fir]"));
    assert!(bad(", L = \"lamp\"", "").contains("missing in key"));
    assert!(bad("[tree.oak]", "[tree.oak]\nlog = \"wood\"").contains("Available"));
}
