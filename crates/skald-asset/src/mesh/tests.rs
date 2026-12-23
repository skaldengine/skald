//! Prüft an erfundenen Netzen: keine Risse zwischen Stufen, Halme behalten ihre Fläche, Dateien überstehen das
//! Speichern.
use super::*;
use glam::Vec3;
use std::collections::HashMap;

fn bumpy(n: u32) -> RawMesh {
    let mut m = RawMesh { materials: vec!["a".into(), "b".into()], ..Default::default() };
    for y in 0..=n {
        for x in 0..=n {
            let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
            m.vertices.push(Vertex {
                pos: [u * 10.0, (u * 30.0).sin() * (v * 25.0).cos() * 0.2, v * 10.0],
                normal: pack_normal(Vec3::Y),
                uv: [u, v],
                color: [255; 4],
                ..Default::default()
            });
        }
    }
    for y in 0..n {
        for x in 0..n {
            let i = y * (n + 1) + x;
            m.indices.extend([i, i + n + 1, i + 1, i + 1, i + n + 1, i + n + 2]);
            let mat = (x > n / 2) as u32;
            m.tri_material.extend([mat, mat]);
        }
    }
    m
}

/// Alle Dreiecke der Darstellung mit höchstens diesem Fehler
fn cut(m: &Mesh, error: f32) -> Vec<[[f32; 3]; 3]> {
    m.clusters
        .iter()
        .filter(|c| c.in_cut(error))
        .flat_map(|c| (0..c.tris()).map(|t| m.corners(c, t).map(|i| m.vertices[i as usize].pos)))
        .collect()
}

fn errors(m: &Mesh) -> Vec<f32> {
    let mut e: Vec<f32> = m.clusters.iter().map(|c| c.lod_error).collect();
    e.sort_by(f32::total_cmp);
    e
}

/// Jeder Schnitt durch die Hierarchie muss die Fläche genau einmal und ohne Risse abdecken.
#[test]
fn every_lod_cut_is_watertight() {
    let m = bumpy(160).cook(&[], &[]).unwrap();
    let errs = errors(&m);
    let mut last = usize::MAX;
    for q in [0.0, 0.3, 0.6, 0.8, 0.95, 1.0] {
        let e = errs[((errs.len() - 1) as f32 * q) as usize];
        let mut edges: HashMap<([u32; 3], [u32; 3]), i32> = HashMap::new();
        let tris = cut(&m, e);
        for t in &tris {
            let v = t.map(|p| p.map(f32::to_bits));
            for k in 0..3 {
                let (a, b) = (v[k], v[(k + 1) % 3]);
                *edges.entry(if a < b { (a, b) } else { (b, a) }).or_default() += 1;
            }
        }
        // Randkanten dürfen nur am Außenrand des Gitters liegen.
        for ((a, b), n) in &edges {
            if *n == 1 {
                let on = |p: &[u32; 3]| {
                    let (x, z) = (f32::from_bits(p[0]), f32::from_bits(p[2]));
                    x == 0.0 || x == 10.0 || z == 0.0 || z == 10.0
                };
                assert!(on(a) && on(b), "crack at error {e}");
            }
            assert!(*n <= 2, "duplicate surface at error {e}");
        }
        assert!(tris.len() <= last);
        last = tris.len();
    }
    assert!(last < 160 * 160 * 2 / 20, "the coarsest level still has {last} triangles");
}

/// Halme dürfen in der Ferne weniger werden, aber nicht verschwinden: die Fläche bleibt gleich.
#[test]
fn needles_keep_their_area() {
    let mut m = RawMesh { materials: vec!["a".into()], ..Default::default() };
    let mut s = 1u32;
    let mut rnd = || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        (s >> 8) as f32 / (1 << 24) as f32
    };
    for _ in 0..4000 {
        let o = Vec3::new(rnd(), rnd(), rnd()) * 3.0;
        let d = Vec3::new(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5).normalize() * 0.1;
        let w = d.any_orthonormal_vector() * 0.004;
        let q = d.normalize().cross(w);
        let n = m.vertices.len() as u32;
        for p in [o - w, o + w, o + q, o + d] {
            m.vertices.push(Vertex {
                pos: p.into(),
                normal: pack_normal(Vec3::Y),
                color: [255; 4],
                ..Default::default()
            });
        }
        m.indices.extend([n, n + 1, n + 3, n + 1, n + 2, n + 3, n + 2, n, n + 3]);
        m.tri_material.extend([0; 3]);
    }
    let m = m.cook(&[], &[]).unwrap();
    let errs: Vec<f32> = errors(&m).into_iter().filter(|e| *e > 0.0).collect();
    let area = |e: f32| {
        cut(&m, e)
            .iter()
            .map(|t| t.map(Vec3::from))
            .map(|v| (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5)
            .sum::<f32>()
    };
    let full = area(0.0);
    for q in [0.7, 0.9, 1.0] {
        let a = area(errs[((errs.len() - 1) as f32 * q) as usize]);
        // Flaches Dreieck: halbe Oberfläche bei gleicher Wirkung.
        assert!((a / full - 0.5).abs() < 0.12, "area {a} instead of {}", full * 0.5);
    }
    assert!(cut(&m, f32::MAX * 0.5).len() < 60);
}

/// Viele lose Teile, deren Flächen keine Ecken teilen: Keines passt in einen Cluster, der Zeichner erlaubt nicht mehr
#[test]
fn loose_blocks_fit_into_clusters() {
    let mut m = RawMesh { materials: vec!["a".into()], ..Default::default() };
    for part in 0..220 {
        for t in 0..40u32 {
            let (x, y) = ((t / 2 % 5) as f32 + part as f32 * 9.0, (t / 10) as f32);
            let square = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
            for k in if t % 2 == 0 { [0, 1, 2] } else { [2, 1, 3] } {
                m.indices.push(m.vertices.len() as u32);
                let normal = pack_normal(Vec3::new(t as f32, 9.0, 1.0).normalize());
                let [a, b] = square[k];
                m.vertices.push(Vertex { pos: [x + a, 0.0, y + b], normal, ..Default::default() });
            }
            m.tri_material.push(0);
        }
    }
    let m = m.cook(&[], &[]).unwrap();
    assert!(m.clusters.iter().all(|c| c.verts() <= MAX_V && c.tris() <= MAX_T));
}

fn saved(m: &Mesh, name: &str) -> Model {
    let dir = std::env::temp_dir().join(format!("skald_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("mesh.skm");
    m.save(&p).unwrap();
    Model::open(&p).unwrap()
}

/// Mit jeder erlaubten Auswahl geladener Seiten bedeckt die Auswahl der Karte die Fläche genau einmal.
#[test]
fn any_set_of_pages_gives_a_whole_surface() {
    let m = saved(&bumpy(420).cook(&[], &[]).unwrap(), "pages");
    assert!(m.pages.len() > 8, "{} pages", m.pages.len());
    let pages: Vec<Blob> = (0..m.pages.len()).map(|p| m.page(p).unwrap()).collect();
    for (p, b) in m.pages.iter().zip(&pages) {
        assert!(b.size() == p.size as usize && b.size() <= PAGE);
    }
    let need = |p: usize| &m.needs[m.pages[p].need as usize..][..m.pages[p].needs as usize];
    let mut seed = 7u32;
    for round in 0..12 {
        let mut here = vec![false; pages.len()];
        for p in 0..pages.len() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            here[p] = need(p).iter().all(|n| here[*n as usize]) && (seed >> 16) % 12 >= round;
        }
        let error = [0.0, 0.002, 0.02][round as usize % 3];
        let mut area = 0.0f64;
        for n in m.nodes.iter().filter(|n| n.count & LEAF != 0 && n.error > error) {
            let b = if n.page == HERE { &m.root } else { &pages[n.page as usize] };
            if n.page != HERE && !here[n.page as usize] {
                continue;
            }
            let all: Vec<u8> = b.bytes();
            let words: &[u32] = bytemuck::cast_slice(&all);
            for c in &b.clusters[n.first as usize..][..(n.count & !LEAF) as usize] {
                let finer = c.child == HERE || c.child != FINEST && here[c.child as usize];
                if c.lod_error > error && finer {
                    continue;
                }
                let corner = |k: u8| -> Vec3 {
                    let at = c.vert_off as usize + k as usize * 5;
                    m.grid.place(bytemuck::cast::<[u32; 5], Corner>(words[at..at + 5].try_into().unwrap()).cell())
                };
                for t in 0..c.tris() {
                    let at = c.tri_off as usize * 4 + t * 3;
                    let v = [0, 1, 2].map(|k| corner(all[at + k]));
                    // Von oben gesehen, damit Höhen nicht zählen
                    let (a, b) = (v[1] - v[0], v[2] - v[0]);
                    area += (a.z * b.x - a.x * b.z) as f64 * 0.5;
                }
            }
        }
        assert!((area - 100.0).abs() < 0.2, "round {round}: area {area}");
    }
}

/// Jede Stufe des Strahlennetzes bedeckt das Ganze, und die Teile überlappen nicht.
#[test]
fn ray_levels_cover_everything() {
    let m = saved(&bumpy(300).cook(&[], &[]).unwrap(), "rays");
    assert!(m.levels.len() > 2 && m.levels[0].count >= 4, "{:?}", m.levels);
    for l in &m.levels {
        let mut area = 0.0f64;
        for p in l.first..l.first + l.count {
            let p = m.part(p as usize).unwrap();
            let at = p.places(&m.grid);
            assert!(p.tris.len() < 65536 && at.len() < 65536);
            for t in &p.tris {
                let v = t.v.map(|i| at[i as usize]);
                let (a, b) = (v[1] - v[0], v[2] - v[0]);
                area += (a.z * b.x - a.x * b.z) as f64 * 0.5;
            }
        }
        assert!((area - 100.0).abs() < 0.2, "error {}: area {area}", l.error);
    }
    assert!(!m.surface().unwrap().is_empty());
}

/// Formziele folgen ihren Ecken durch alle Schritte und überstehen das Speichern
#[test]
fn morph_targets_follow_their_vertices() {
    let mut m = bumpy(40);
    m.skin = vec![Skin { joints: [0; 4], weights: [255, 0, 0, 0] }; m.vertices.len()];
    m.bones = vec![Bone { name: "a".into(), parent: -1, pos: Vec3::ZERO, rot: glam::Quat::IDENTITY }];
    let slots: Vec<u32> = (0..m.vertices.len() as u32).collect();
    // Jede Ecke mit x > 5 hebt sich um x cm, daran ist sie später wiederzuerkennen
    let pos: Vec<[f32; 3]> =
        m.vertices.iter().map(|v| [0.0, (v.pos[0] > 5.0) as u32 as f32 * v.pos[0] * 0.01, 0.0]).collect();
    let up = RawMorph { name: "up".into(), slots: slots.clone(), normal: vec![[0.0; 3]; pos.len()], pos };
    m.morphs = RawMorphs { of: slots, targets: vec![up] };
    let m = m.cook(&[], &[]).unwrap();
    let model = saved(&m, "morph");
    let k = &model.figure;
    let info = model.info.morph.as_ref().unwrap();
    assert_eq!((info.targets[0].name.as_str(), k.morph_of.len()), ("up", k.vertices.len()));
    let mut lift = vec![0.0; info.slots as usize];
    k.morphs.iter().for_each(|e| lift[e.slot() as usize] = e.pos(info.targets[0].reach)[1]);
    for (v, s) in k.vertices.iter().zip(&k.morph_of) {
        let got = if *s == STILL { 0.0 } else { lift[*s as usize] };
        let want = if v.pos[0] > 5.0 { v.pos[0] * 0.01 } else { 0.0 };
        assert!((got - want).abs() < 1e-4, "{got} instead of {want}");
    }
}

/// Kein Test, sondern eine Tabelle zum Ansehen: Dreiecke und Cluster je Material und Fehler bei Pflanzen und Wänden.
/// `cargo test --release -p skald-asset stufen -- --ignored --nocapture`
#[test]
#[ignore]
fn stufen() {
    for n in [
        "wand0",
        "wand7",
        "wand9",
        "jacaranda_tree",
        "island_tree_01",
        "island_tree_02",
        "tree_small_02",
        "shrub_01",
        "shrub_04",
        "hoch0",
    ] {
        let raw = format!("../../games/klamm/models/{n}.skraw");
        let Ok(m) = RawMesh::load(std::path::Path::new(&raw)).and_then(|r| r.cook(&[], &[])) else {
            println!("{n} is missing");
            continue;
        };
        for (k, name) in m.info.materials.iter().enumerate() {
            print!("{n:16} {name:26}|");
            for e in [0.0, 0.01, 0.03, 0.1, 0.3, 1.0, 1e20] {
                let c: Vec<_> = m.clusters.iter().filter(|c| c.material() == k as u32 && c.in_cut(e)).collect();
                let tris: usize = c.iter().map(|c| c.tris()).sum();
                print!(" {}:{tris}/{}", if e > 1e10 { -1.0 } else { e }, c.len());
            }
            println!();
        }
    }
}
