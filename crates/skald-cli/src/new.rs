//! `skald new`: kleines, sofort spielbares Startspiel. Alle Modelle und Oberflächen entstehen hier aus Rechenregeln,
//! danach liegen sie als ganz normale Dateien im Spiel und dürfen ersetzt werden.
use anyhow::{Result, ensure};
use glam::{Quat, Vec2, Vec3};
use rayon::prelude::*;
use skald_asset::{
    Bone, RawMesh, Skin, Vertex,
    make::{Surface, Texel, Tile, fbm, fbm3, mix, rnd, save_height, st},
    oct_encode, pack_normal, unpack_normal,
};
use std::{f32::consts::TAU, path::Path};

/// Textdateien des Startspiels. `NAME` wird durch den Namen ersetzt.
const FILES: [(&str, &str); 8] = [
    ("materials.toml", include_str!("../template/materials.toml")),
    ("scenes/start.toml", include_str!("../template/start.toml")),
    ("scripts/start.luau", include_str!("../template/start.luau")),
    ("characters/wanderer.toml", include_str!("../template/character.toml")),
    ("anims/wanderer.toml", include_str!("../template/anims.toml")),
    ("bots/walk.luau", include_str!("../template/walk.luau")),
    ("pictures.toml", include_str!("../template/pictures.toml")),
    ("game.toml", include_str!("../template/game.toml")),
];

/// Taugt der Text als Ordner- und Dateiname?
pub fn name_ok(n: &str) -> bool {
    n.starts_with(|c: char| c.is_ascii_alphanumeric())
        && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn create(root: &Path, name: &str) -> Result<()> {
    ensure!(name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    let dir = root.join("games").join(name);
    ensure!(!dir.exists(), "{} already exists, nothing was overwritten", dir.display());
    println!("Creating {} …", dir.display());
    let r = fill(&dir, name);
    if r.is_err() {
        // Halbe Spiele nicht liegen lassen, der Ordner ist von eben
        std::fs::remove_dir_all(&dir).ok();
    }
    r?;
    println!(
        "Done. Next steps:\n  skald --game {name} play     play it\n  skald --game {name} dev      open it, every saved file appears at once\n  skald --game {name} check    check everything without a graphics card\n  games/{name}/scenes/start.toml and scripts/start.luau are the best places to start"
    );
    Ok(())
}
fn fill(dir: &Path, name: &str) -> Result<()> {
    let mut title = name.replace(['_', '-'], " ");
    title[..1].make_ascii_uppercase();
    let tex = dir.join("textures");
    let (a, b) = rayon::join(|| textures(&tex), || models(&dir.join("models")));
    a?;
    b?;
    save_height(&dir.join("terrain.hgt"), 481, -120.0, 0.5, height)?;
    for (f, t) in FILES {
        let p = dir.join(f);
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, t.replace("\r\n", "\n").replace("TITLE", &title).replace("NAME", name))?;
    }
    Ok(())
}

// ---------------------------------------------------------------- Oberflächen
fn textures(dir: &Path) -> Result<()> {
    let v = Vec3::new;
    let all: Vec<(&str, Box<dyn Fn() -> Surface + Sync + Send>)> = vec![
        ("grass", Box::new(grass)),
        (
            "earth",
            Box::new(move || {
                let t = Tile(3);
                Surface::new(1024, 1.5, 0.06, |p| {
                    let q = t.warp(p, 5, 0.05, 0);
                    let (lump, fine) = (t.billow(q, [13; 2], 6, 0.6, 2), t.billow(p, [90; 2], 3, 0.6, 5));
                    let (mut stone, mut tone) = (0.0f32, 0.0);
                    for (n, keep, r) in [(15, 0.72, 0.42), (37, 0.62, 0.40), (88, 0.55, 0.38)] {
                        let (c, _, id) = t.cells(q, n, n as u32);
                        let s = (1.0 - ((c + 0.06 * fine) / r).powi(2)).max(0.0).sqrt() * 17.0 / n as f32;
                        if id > keep && s > stone {
                            (stone, tone) = (s, id * 7.0 % 1.0);
                        }
                    }
                    let on = st(0.02, 0.10, stone);
                    let h = 0.4 * lump + 0.1 * fine + 0.7 * stone + 0.25 * t.fbm(p, [3; 2], 4, 0.5, 8);
                    let wet = st(0.25, -0.1, h) * (1.0 - on);
                    let earth = mix(v(0.042, 0.027, 0.017), v(0.165, 0.110, 0.068), 0.45 + 0.6 * lump + 0.25 * fine);
                    let c = mix(earth, mix(v(0.085, 0.078, 0.070), v(0.30, 0.27, 0.235), tone), on * 0.95);
                    Texel::new(c * (1.0 - 0.4 * wet), h, 0.9 - 0.3 * wet)
                })
            }),
        ),
        (
            "rock",
            Box::new(move || {
                let t = Tile(5);
                Surface::new(1024, 4.0, 0.22, |p| {
                    // Bruchstufen: gequetschte, verzerrte Zellen, Risse nur hier und da
                    let q = t.warp(t.warp(p, 3, 0.10, 0), 11, 0.025, 4);
                    let (a, b, id) = t.cells(q, 6, 1);
                    let (c, d, id2) = t.cells(q, 17, 2);
                    let open = st(-0.05, 0.35, t.fbm(p, [4; 2], 4, 0.5, 6));
                    let crack = (open * st(0.07, 0.0, b - a)).max(0.5 * open * st(0.08, 0.0, d - c));
                    let (big, fine) = (t.ridge(q, [5, 8], 6, 0.55, 3), t.fbm(p, [40; 2], 5, 0.6, 4));
                    let h = 0.30 * id + 0.12 * id2 + 0.6 * big + 0.15 * fine - 0.35 * crack;
                    let lichen = st(0.18, 0.4, t.fbm(p, [6; 2], 6, 0.62, 9)) * st(0.0, 0.25, fine + 0.12);
                    let c = mix(
                        v(0.105, 0.098, 0.090),
                        v(0.33, 0.305, 0.27),
                        0.45 + 0.38 * big + 0.30 * fine + 0.25 * (id - 0.5),
                    );
                    let c = mix(c, v(0.29, 0.29, 0.13), lichen * 0.6);
                    Texel::new(mix(c, v(0.03, 0.026, 0.022), crack * 0.6), h, 0.86 - 0.08 * fine)
                })
            }),
        ),
        (
            "stone",
            Box::new(move || {
                // Behauener Stein: körnig, mit Meißelspuren, Löchern und Flechten
                let t = Tile(7);
                Surface::new(1024, 1.2, 0.016, |p| {
                    let (grain, _, id) = t.cells(p, 170, 1);
                    let (big, fine) = (t.fbm(p, [4; 2], 6, 0.58, 2), t.fbm(p, [48; 2], 4, 0.6, 3));
                    let pit = st(0.24, 0.5, t.fbm(p, [38; 2], 3, 0.55, 5));
                    let chisel =
                        st(0.35, 0.75, t.ridge(t.warp(p, 6, 0.06, 1), [9, 46], 2, 0.4, 6)) * st(-0.1, 0.3, big);
                    let crack = st(0.965, 0.995, t.ridge(t.warp(p, 9, 0.04, 3), [3; 2], 3, 0.35, 8));
                    let h = 0.5 + 0.35 * big + 0.16 * fine + 0.05 * id - 0.35 * pit - 0.18 * chisel - 0.6 * crack;
                    let c = mix(v(0.22, 0.205, 0.185), v(0.46, 0.43, 0.385), 0.5 + 0.45 * big + 0.35 * fine)
                        * (0.86 + 0.28 * id - 0.1 * grain);
                    let (d, _, k) = t.cells(t.warp(p, 12, 0.03, 5), 9, 12);
                    let lichen =
                        st(0.42, 0.30, d + 0.12 * fine) * st(0.55, 0.6, k) * (0.45 + 0.55 * st(0.0, 0.3, fine + 0.1));
                    let c = mix(c, mix(v(0.40, 0.39, 0.27), v(0.36, 0.24, 0.07), st(0.8, 0.9, k)), lichen * 0.7);
                    Texel::new(c * (1.0 - 0.6 * pit.max(crack)), h, 0.84 + 0.08 * pit - 0.06 * id)
                })
            }),
        ),
        (
            "moss",
            Box::new(move || {
                let t = Tile(9);
                Surface::new(512, 0.6, 0.03, |p| {
                    let q = t.warp(p, 7, 0.03, 0);
                    let ((a, _, id), (b, _, _)) = (t.cells(q, 13, 1), t.cells(p, 90, 2));
                    let fuzz = t.fbm(p, [70; 2], 3, 0.6, 3);
                    let h = 0.6 * (1.0 - a * a) + 0.2 * (1.0 - b) + 0.2 * fuzz + 0.25 * t.fbm(p, [4; 2], 3, 0.5, 5);
                    let c = mix(v(0.020, 0.034, 0.009), v(0.135, 0.185, 0.034), h * 0.9 - 0.05 + 0.2 * fuzz);
                    Texel::new(mix(c, v(0.19, 0.17, 0.05), 0.35 * st(0.7, 1.0, id)), h, 0.95)
                })
            }),
        ),
        (
            "wood",
            Box::new(move || {
                // Fasern laufen in v-Richtung, so erwartet es `grain = true`
                let t = Tile(11);
                Surface::new(1024, 0.5, 0.004, |p| {
                    let q = t.warp(p, 3, 0.02, 0);
                    let (fibre, pore) = (t.fbm(q, [120, 5], 3, 0.6, 1), st(0.35, 0.7, t.fbm(q, [150, 9], 2, 0.5, 2)));
                    let ring = (q.x * 15.0 + 1.3 * t.fbm(q, [4, 1], 3, 0.5, 3)).fract();
                    let late = st(0.35, 0.95, ring) * st(1.0, 0.96, ring);
                    let c = mix(v(0.44, 0.285, 0.155), v(0.235, 0.125, 0.056), late * 0.75 + 0.22 * fibre);
                    Texel::new(
                        c * (1.0 - 0.55 * pore),
                        0.5 + 0.18 * fibre - 0.2 * late - 0.5 * pore,
                        0.52 + 0.14 * pore + 0.08 * fibre,
                    )
                })
            }),
        ),
        (
            "cloth",
            Box::new(move || {
                // Leinwandbindung
                let t = Tile(13);
                Surface::new(512, 0.16, 0.0016, |p| {
                    let q = (p + 0.0012 * Vec2::new(t.fbm(p, [20; 2], 3, 0.5, 1), t.fbm(p, [20; 2], 3, 0.5, 2))) * 64.0;
                    let (i, f) = (q.floor(), q - q.floor() - 0.5);
                    let over = if (i.x + i.y) as i32 & 1 == 0 { 1.0 } else { -1.0 };
                    let round = |a: f32| (1.0 - (a / 0.48).powi(2)).max(0.0).sqrt();
                    let (a, b) = (
                        round(f.x) * (0.6 + 0.4 * (f.y * TAU / 2.0).cos() * over),
                        round(f.y) * (0.6 - 0.4 * (f.x * TAU / 2.0).cos() * over),
                    );
                    let (h, k) = if a > b { (a, i.x) } else { (b, i.y + 99.0) };
                    let tone = rnd((k as i32).rem_euclid(256), 0, 5);
                    Texel::new(Vec3::splat(0.30 + 0.35 * h + 0.12 * tone + 0.10 * t.fbm(p, [3; 2], 4, 0.6, 7)), h, 0.93)
                })
            }),
        ),
    ];
    all.par_iter().try_for_each(|(n, f)| f().save(dir, n))
}
/// Kurzes Gras: zehntausende einzeln gemalte Halme, der höchste gewinnt.
fn grass() -> Surface {
    const N: usize = 1024;
    let (t, v) = (Tile(15), Vec3::new);
    let mut s = Surface::new(N, 2.0, 0.05, |p| {
        let h = 0.12 * t.billow(p, [20; 2], 4, 0.6, 1);
        Texel::new(mix(v(0.022, 0.018, 0.010), v(0.050, 0.044, 0.018), 0.5 + 2.0 * h), h, 0.95)
    });
    for i in 0..52_000 {
        let r = |k: i32| rnd(i, k, 21);
        let at = Vec2::new(r(0), r(1));
        let lush = 0.5 + 0.9 * t.fbm(at, [5; 2], 4, 0.55, 3);
        let (len, w) = ((0.012 + 0.030 * r(2)) * N as f32, 0.8 + 0.9 * r(3));
        let (mut a, bend, top) = (r(4) * TAU, (r(5) - 0.5) * 1.6 / len, 0.25 + 0.75 * r(6));
        let green = mix(v(0.040, 0.066, 0.012), v(0.150, 0.190, 0.040), r(7) * 0.75 + 0.3 * lush - 0.1);
        let col = if r(8) > 0.90 - 0.10 * (1.0 - lush) {
            mix(v(0.19, 0.15, 0.062), v(0.31, 0.25, 0.115), r(9))
        } else {
            green
        };
        let mut p = at * N as f32;
        for k in 0..len as i32 {
            let q = k as f32 / len;
            let half = w * (1.0 - q * q);
            let side = Vec2::new(-a.sin(), a.cos());
            let m = half.ceil() as i32;
            for o in -m..=m {
                let x = p + side * o as f32;
                let i = (x.y.round() as i32).rem_euclid(N as i32) as usize * N
                    + (x.x.round() as i32).rem_euclid(N as i32) as usize;
                let (edge, h) =
                    (1.0 - (o as f32 / (half + 0.5)).powi(2), top * (0.35 + 0.65 * (q * 2.6).sin().max(0.0)));
                if edge > 0.0 && h > s.px[i].h {
                    s.px[i] = Texel::new(col * (0.55 + 0.45 * h + 0.25 * q) * (0.8 + 0.2 * edge), h, 0.72);
                }
            }
            p += Vec2::new(a.cos(), a.sin());
            a += bend;
        }
    }
    s
}

// ---------------------------------------------------------------- Gelände
/// Abstand vom Weg, der von Süden zum Steinkreis führt
fn way(x: f32, z: f32) -> f32 {
    let c = 2.2 * (z * 0.16).sin() * st(9.0, 18.0, z);
    (x - c).abs().hypot((z - 40.0).max(0.0)).hypot((2.0 - z).max(0.0))
}
fn height(x: f32, z: f32) -> f32 {
    let r = x.hypot(z);
    let free = st(10.0, 26.0, r).min(0.25 + 0.75 * st(1.5, 9.0, way(x, z)));
    let hills = free
        * (1.3 * fbm(x * 0.045, z * 0.045, 3, 1)
            + st(20.0, 75.0, r) * (4.5 + 7.0 * fbm(x * 0.017 + 4.0, z * 0.017, 4, 2)));
    let far = st(85.0, 460.0, r);
    let ridge = if far > 0.0 {
        let q = Vec2::new(x, z) * 0.0042
            + 0.35 * Vec2::new(fbm(x * 0.004, z * 0.004, 2, 5), fbm(x * 0.004 + 9.0, z * 0.004, 2, 6));
        far * (28.0
            + 85.0 * (1.0 - 2.0 * (fbm(q.x, q.y, 3, 7).powi(2) + 0.004).sqrt())
            + 11.0 * fbm(x * 0.012, z * 0.012, 2, 8))
    } else {
        0.0
    };
    hills + ridge.max(0.0) + 0.04 * fbm(x * 0.6, z * 0.6, 2, 3) * (0.3 + 0.7 * free) * st(48.0, 22.0, r)
}
fn slope(x: f32, z: f32, e: f32) -> Vec3 {
    Vec3::new(height(x - e, z) - height(x + e, z), 2.0 * e, height(x, z - e) - height(x, z + e)).normalize()
}
fn vert(pos: Vec3, n: Vec3, col: [f32; 4]) -> Vertex {
    Vertex {
        pos: pos.into(),
        normal: pack_normal(n),
        color: col.map(|c| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8),
        ..Default::default()
    }
}
/// Gitter aus nu × nv Vierecken, vorne ist gegen den Uhrzeigersinn. `round`: die letzte Spalte schließt an die erste an.
fn grid(m: &mut RawMesh, mat: &str, nu: usize, nv: usize, round: bool, f: impl Fn(f32, f32) -> Vertex + Sync) -> usize {
    let (from, w) = (m.vertices.len(), if round { nu } else { nu + 1 });
    let mat = m.material(mat);
    m.vertices.par_extend(
        (0..w * (nv + 1)).into_par_iter().map(|i| f((i % w) as f32 / nu as f32, (i / w) as f32 / nv as f32)),
    );
    for j in 0..nv {
        for i in 0..nu {
            let id = |a: usize, b: usize| (from + b * w + a % w) as u32;
            let q = [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)];
            m.indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            m.tri_material.extend([mat; 2]);
        }
    }
    from
}
/// Geschlossenen Körper nach außen drehen und weich beleuchten
fn close(m: &mut RawMesh, from: usize) {
    let p = |i: u32| Vec3::from(m.vertices[i as usize].pos);
    let first = m.indices.chunks_exact(3).position(|t| t[0] as usize >= from).unwrap_or(0) * 3;
    let volume: f32 = m.indices[first..].chunks_exact(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2])))).sum();
    if volume < 0.0 {
        m.indices[first..].chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    }
    m.smooth(from);
}

fn terrain() -> RawMesh {
    let mut m = RawMesh::default();
    // Innen alle 20 cm eine Ecke, am Rand alle 1,5 m
    let warp = |t: f32| {
        let s = t * 2.0 - 1.0;
        120.0 * s * (0.28 + 0.72 * s * s)
    };
    grid(&mut m, "ground", 340, 340, false, |v, u| {
        let (x, z) = (warp(u), warp(v));
        let d = way(x, z) + 0.9 * fbm(x * 0.5, z * 0.5, 4, 11);
        let ring = st(2.7, 2.4, x.hypot(z) + 0.8 * fbm(x * 0.7, z * 0.7, 4, 12));
        let bare = 0.8 * st(0.52, 0.56, fbm(x * 0.13 + 31.0, z * 0.13, 5, 13));
        let soil = st(1.25, 0.95, d).max(ring).max(bare);
        vert(Vec3::new(x, height(x, z), z), slope(x, z, 0.12), [1.0, soil, 0.0, 0.0])
    });
    m
}
fn mountains() -> RawMesh {
    let mut m = RawMesh::default();
    grid(&mut m, "mountain", 720, 150, true, |a, t| {
        let (r, (s, c)) = (104.0 * (t * 2.2).exp(), (a * TAU).sin_cos());
        let (x, z) = (c * r, s * r);
        let (y, n) = (height(x, z) - 1.6 * st(119.0, 106.0, r), slope(x, z, r * 0.004));
        let green = st(0.74, 0.90, n.y + 0.12 * fbm(x * 0.03, z * 0.03, 4, 21))
            * st(150.0, 70.0, y + 25.0 * fbm(x * 0.01, z * 0.01, 3, 22));
        vert(Vec3::new(x, y, z), n, [1.0, 0.0, 0.5, green])
    });
    // Ansicht von oben: linksherum in x/z läuft hier andersherum
    if m.vertices.iter().map(|v| unpack_normal(v.normal).y).sum::<f32>() > 0.0 {
        let t = [m.indices[0], m.indices[1], m.indices[2]].map(|i| Vec3::from(m.vertices[i as usize].pos));
        if (t[1] - t[0]).cross(t[2] - t[0]).y < 0.0 {
            m.indices.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        }
    }
    m
}

// ---------------------------------------------------------------- Steine
/// Würfelhülle aus sechs Gittern, `f` macht aus einem Punkt auf [−1, 1]³ die Ecke
fn cube(m: &mut RawMesh, mat: &str, n: usize, f: impl Fn(Vec3) -> Vertex + Sync) {
    let from = m.vertices.len();
    for k in 0..6 {
        let (a, s) = (k % 3, if k < 3 { 1.0 } else { -1.0 });
        // Mehr Ecken an den Kanten, dort liegt die Rundung
        let q = |t: f32| (t * 2.0 - 1.0) * (1.45 - 0.45 * (t * 2.0 - 1.0).powi(2));
        grid(m, mat, n, n, false, |u, v| {
            let mut p = Vec3::ZERO;
            (p[a], p[(a + 1) % 3], p[(a + 2) % 3]) = (s, q(u) * s, q(v));
            f(p)
        });
    }
    close(m, from);
}
/// Findling: Kugel, von zufälligen Ebenen beschnitten
fn rock(seed: u32, size: Vec3, n: usize) -> RawMesh {
    let r = |k: i32, l: i32| rnd(k, l, seed);
    let planes: Vec<(Vec3, f32)> = (0..15)
        .map(|k| (Vec3::new(r(k, 0) - 0.5, r(k, 1) - 0.5, r(k, 2) - 0.5).normalize_or(Vec3::Y), 0.62 + 0.36 * r(k, 3)))
        .collect();
    let mut m = RawMesh::default();
    cube(&mut m, "rock", n, |c| {
        let d = (c * Vec3::new(1.0 - c.y * c.y * 0.3, 1.0 - c.z * c.z * 0.3, 1.0 - c.x * c.x * 0.3)).normalize();
        let sum: f32 =
            planes.iter().map(|(n, k)| (-(k / d.dot(*n).max(0.05)) * 16.0).exp()).sum::<f32>() + (-16.0f32).exp();
        let (a, b) = (fbm3(d * 2.6 + seed as f32, 3, seed), fbm3(d * 9.0, 4, seed + 5));
        let p = d * (-sum.ln() / 16.0 + 0.07 * a + 0.030 * b) * size;
        let moss = st(0.35, 0.85, d.y + 0.45 * a) * st(-0.25, 0.25, fbm3(p * 1.7 + 5.0, 4, seed + 9));
        vert(p, d, [0.75 + 0.25 * st(-0.5, 0.2, b) - 0.25 * st(0.0, -0.5, d.y), 0.0, 0.5 + 0.35 * a, moss])
    });
    m
}
/// Behauener Block mit runden, ausgebrochenen Kanten. `bend` verformt die Form am Ende.
fn block(
    m: &mut RawMesh,
    mat: &str,
    half: Vec3,
    round: f32,
    n: usize,
    seed: u32,
    moss: f32,
    bend: impl Fn(Vec3) -> Vec3 + Sync,
) {
    cube(m, mat, n, |c| {
        let p = c * half;
        let q = p.clamp(-(half - round), half - round);
        let d = (p - q).normalize_or(c);
        let edge = 1.0 - (d.abs().max_element() - 0.58).max(0.0) / 0.42;
        let (a, b) = (fbm3(p * 2.2 + seed as f32 * 3.7, 3, seed), fbm3(p * 8.0, 4, seed + 3));
        let chip = edge * st(0.0, 0.55, fbm3(p * 4.5 + 9.0, 3, seed + 7));
        let v = q + d * (round + 0.035 * a + 0.014 * b - 0.075 * chip);
        let low = st(0.35, 0.0, (v.y + half.y) / (2.0 * half.y));
        let green = moss * st(0.25, 0.75, d.y.max(0.0) * 0.8 + low * 0.55 + 0.5 * fbm3(v * 2.4, 4, seed + 11));
        vert(bend(v), d, [0.8 + 0.2 * st(-0.4, 0.1, b) - 0.3 * low, 0.0, 0.5 + 0.3 * a + 0.35 * chip, green])
    });
}
fn menhir(seed: u32, half: Vec3) -> RawMesh {
    let mut m = RawMesh::default();
    let r = |k| rnd(k, 3, seed) - 0.5;
    block(&mut m, "stone", half, 0.14, 56, seed, 1.0, |p| {
        let t = (p.y + half.y) / (2.0 * half.y);
        let w = 1.0 - 0.34 * t * t + 0.10 * (t * 5.0 + r(0) * 6.0).sin() * (1.0 - t);
        let q = Quat::from_rotation_y((t - 0.5) * r(1) * 0.7) * Vec3::new(p.x * w, 0.0, p.z * (1.0 - 0.2 * t));
        // Oben schräg abgebrochen, unten steckt der Stein in der Erde
        Vec3::new(
            q.x + r(2) * 0.3 * t * t,
            p.y + half.y - 0.35 + t * t * (p.x * r(3) * 0.9 + 0.12 * r(4)),
            q.z + r(5) * 0.24 * t,
        )
    });
    m
}
/// Drehkörper um y. `f`: Winkel und Höhe 0..1 → Radius und Höhe in Metern
fn lathe(m: &mut RawMesh, mat: &str, nu: usize, nv: usize, seed: u32, f: impl Fn(f32, f32) -> (f32, f32) + Sync) {
    let from = grid(m, mat, nu, nv, true, |a, t| {
        let (r, y) = f(a * TAU, t);
        let (s, c) = (a * TAU).sin_cos();
        let p = Vec3::new(c * r, y, s * r);
        let b = fbm3(p * 7.0, 4, seed);
        let k = if r > 0.0 { 1.0 + 0.02 * b / r.max(0.1) } else { 1.0 };
        let moss = 0.9 * st(0.3, 0.8, st(0.7, 0.0, y) * 0.7 + 0.55 * fbm3(p * 2.1, 4, seed + 3));
        vert(
            Vec3::new(p.x * k, y + if r > 0.0 { 0.012 * b } else { 0.0 }, p.z * k),
            Vec3::Y,
            [0.85 + 0.15 * st(-0.4, 0.2, b), 0.0, 0.5 + 0.3 * b, moss],
        )
    });
    close(m, from);
}
/// Säule mit Kanneluren auf einer Platte. `broken`: in dieser Höhe abgebrochen
fn column(seed: u32, broken: Option<f32>) -> RawMesh {
    let mut m = RawMesh::default();
    let top = broken.unwrap_or(3.3);
    block(&mut m, "stone", Vec3::new(0.52, 0.16, 0.52), 0.05, 26, seed, 1.0, |p| p + Vec3::Y * 0.10);
    lathe(&mut m, "stone", 180, 90, seed, |a, t| {
        // Erst außen hinauf, dann oben zur Mitte
        let y = 0.22 + (top - 0.22) * (t / 0.9).min(1.0);
        let foot = 0.10 * st(0.42, 0.36, y) + 0.05 * st(0.52, 0.48, y);
        let flute = 0.030 * ((a * 9.0).sin().abs().powf(0.7) - 1.0) * st(0.50, 0.62, y) * st(3.18, 3.10, y);
        let r = 0.345 - 0.05 * (y / 3.3) + foot + flute;
        let edge = if broken.is_some() { 0.55 * fbm(a.cos() * 1.3 + seed as f32, a.sin() * 1.3, 4, seed) } else { 0.0 };
        let q = ((t - 0.9) / 0.1).max(0.0);
        let rough = if broken.is_some() {
            0.20 * fbm3(Vec3::new(a.cos() * (1.0 - q), a.sin() * (1.0 - q), 0.0) * 2.4, 4, seed + 1) * st(0.0, 0.4, q)
        } else {
            0.0
        };
        (r * (1.0 - q), y + edge * st(top - 1.2, top, y) * (1.0 - q * q) + rough)
    });
    if broken.is_none() {
        block(&mut m, "stone", Vec3::new(0.50, 0.17, 0.50), 0.05, 26, seed + 1, 0.6, |p| {
            let w = 0.82 + 0.18 * st(-0.17, 0.05, p.y);
            Vec3::new(p.x * w, p.y + 3.42, p.z * w)
        });
    }
    m
}

// ---------------------------------------------------------------- Pflanzen
/// So weit wandert eine Halmspitze im Wind (m)
const SWAY: f32 = 0.09;
/// Halm aus drei Stücken, der sich zur Spitze neigt
fn blade(m: &mut RawMesh, mat: u32, root: Vec3, lean: Vec3, len: f32, w: f32, tone: f32, up: f32) {
    let side = lean.cross(Vec3::Y).normalize_or(Vec3::X) * w * 0.5;
    let from = m.vertices.len() as u32;
    for k in 0..=3 {
        let t = k as f32 / 3.0;
        let p = root + Vec3::Y * len * (t - 0.22 * t * t * lean.length()) + lean * len * t * t;
        let n = (Vec3::Y * up + side.cross(Vec3::Y).normalize_or(Vec3::Z) * 0.35 + lean * 0.3).normalize();
        let c = [0.62 + 0.38 * t, 0.0, tone, SWAY * t * t];
        m.vertices.push(vert(p - side * (1.0 - t), n, c));
        if k < 3 {
            m.vertices.push(vert(p + side * (1.0 - t), n, c));
        }
    }
    m.indices.extend([0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4, 4, 5, 6].map(|i| from + i));
    m.tri_material.extend([mat; 5]);
}
fn meadow(seed: u32, flowers: usize) -> RawMesh {
    let mut m = RawMesh::default();
    let (g, r) = (m.material("grass_blade"), |k: i32, l: i32| rnd(k, l, seed));
    for k in 0..330 {
        let (a, d) = (r(k, 0) * TAU, r(k, 1).sqrt());
        let root = Vec3::new(a.cos(), 0.0, a.sin()) * d * 0.95 - Vec3::Y * 0.02;
        // Wächst in Büscheln, am Rand kürzer
        let tuft = 0.55 + 0.9 * fbm3(root * 3.1 + seed as f32, 2, seed).max(-0.3);
        let b = r(k, 2) * TAU;
        blade(
            &mut m,
            g,
            root,
            Vec3::new(b.cos(), 0.0, b.sin()) * (0.2 + 0.6 * r(k, 3)),
            (0.20 + 0.32 * r(k, 4)) * tuft * (1.15 - 0.5 * d * d),
            0.011 + 0.008 * r(k, 5),
            0.35 + 0.65 * r(k, 6),
            1.0,
        );
    }
    for k in 0..flowers as i32 {
        let k = k + 1000;
        let (a, d, h) = (r(k, 0) * TAU, r(k, 1).sqrt() * 0.8, 0.24 + 0.16 * r(k, 2));
        let p = Vec3::new(a.cos() * d, 0.0, a.sin() * d);
        blade(&mut m, g, p, Vec3::new(0.05, 0.0, 0.05), h, 0.005, 0.4, 1.0);
        let (mat, from, top) = (m.material("blossom"), m.vertices.len() as u32, p + Vec3::Y * h);
        m.vertices.push(vert(top - Vec3::Y * 0.004, Vec3::Y, [0.7, 0.0, 0.1, SWAY]));
        for i in 0..10 {
            let (s, c) = (i as f32 / 10.0 * TAU).sin_cos();
            let q = if i % 2 == 0 { 0.021 } else { 0.010 };
            m.vertices.push(vert(top + Vec3::new(c * q, 0.004, s * q), Vec3::Y, [1.0, 0.0, 0.6, SWAY]));
            m.indices.extend([from, from + 1 + (i + 1) % 10, from + 1 + i]);
            m.tri_material.push(mat);
        }
    }
    m
}
/// Nadelbaum: Stamm, Äste in Quirlen, Nadeln als kurze Halme an den Zweigen
fn tree(seed: u32, tall: f32) -> RawMesh {
    let mut m = RawMesh::default();
    let r = |k: i32, l: i32| rnd(k, l, seed);
    lathe(&mut m, "bark", 20, 40, seed, |a, t| {
        let root = 0.12 * st(0.09, 0.0, t) * (1.0 + 0.5 * (a * 5.0 + seed as f32).sin());
        ((0.021 * tall * (1.0 - t).powf(0.85) + root).max(0.0) * (t < 1.0) as u32 as f32, t * tall - 0.3)
    });
    let n = m.material("needles");
    let count = (tall * 17.0) as i32;
    for k in 0..count {
        let t = (k as f32 + r(k, 0)) / count as f32;
        let (y, a) = ((0.13 + 0.86 * t) * tall, k as f32 * 2.399 + r(k, 1));
        let len = (0.27 * tall * (1.0 - t).powf(0.8) * st(-0.15, 0.10, t) + 0.12) * (0.72 + 0.5 * r(k, 2));
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-out.z, 0.0, out.x);
        // Äste hängen unten und streben oben zum Licht
        let at = |q: f32| Vec3::Y * (y - 0.3 + len * q * (0.30 * t - 0.12) - len * 0.24 * q * q) + out * len * q;
        let needles = (len * 58.0) as i32;
        for i in 0..needles {
            let j = k * 400 + i;
            let q = 0.10 + 0.90 * r(j, 3).powf(0.75);
            let wide = (r(j, 4) - 0.5) * 2.0;
            let p = at(q) + side * wide * len * 0.30 * (1.0 - q * 0.75) + Vec3::Y * (r(j, 5) - 0.7) * 0.10;
            let dir = (out * (0.6 + 0.4 * q) + side * wide * 0.9 + Vec3::Y * (0.35 - 0.9 * r(j, 6))).normalize();
            let (l, w) = (0.17 + 0.13 * r(j, 7), 0.030 + 0.016 * r(j, 8));
            let across = dir.cross(Vec3::Y).normalize_or(Vec3::X) * w;
            let nrm = (Vec3::Y * 0.75 + out * 0.6 + dir * 0.2).normalize();
            let from = m.vertices.len() as u32;
            let c = |s: f32| [(0.30 + 0.70 * q) * s, 0.0, r(j, 9), 0.25 + 0.5 * q];
            m.vertices.extend([
                vert(p - across * 0.5, nrm, c(0.8)),
                vert(p + across * 0.5, nrm, c(0.8)),
                vert(p + dir * l * 0.6 + across * 0.7, nrm, c(1.0)),
                vert(p + dir * l - Vec3::Y * 0.03, nrm, c(1.0)),
                vert(p + dir * l * 0.6 - across * 0.7, nrm, c(1.0)),
            ]);
            m.indices.extend([0, 1, 2, 0, 2, 4, 4, 2, 3].map(|i| from + i));
            m.tri_material.extend([n; 3]);
        }
    }
    m
}

// ---------------------------------------------------------------- Kristall
fn crystal() -> RawMesh {
    let mut m = RawMesh::default();
    let mat = m.material("crystal");
    let ring = |y: f32, r: f32, k: i32| {
        let (s, c) = ((k % 6) as f32 / 6.0 * TAU + 0.2).sin_cos();
        Vec3::new(c * r * (1.0 + 0.12 * (k % 2) as f32), y + 0.03 * rnd(k % 6, 0, 3), s * r)
    };
    let (lo, hi) = (Vec3::Y * -0.42, Vec3::Y * 0.52);
    for k in 0..6 {
        let (a, b, c, d) =
            (ring(-0.16, 0.13, k), ring(-0.16, 0.13, k + 1), ring(0.20, 0.15, k + 1), ring(0.20, 0.15, k));
        for t in [[lo, a, b], [a, c, b], [a, d, c], [d, hi, c]] {
            // Flache Flächen: jede bekommt eigene Ecken
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize();
            let from = m.vertices.len() as u32;
            m.vertices.extend(t.map(|p| vert(p, n, [1.0, 0.0, 0.30 + 0.6 * rnd(k, (n.y * 9.0) as i32, 5), 0.0])));
            m.indices.extend([from, from + 1, from + 2]);
            m.tri_material.push(mat);
        }
    }
    m
}

// ---------------------------------------------------------------- Figur
/// Gliederpuppe aus Holz mit Umhang. Vorne = −z, rechts = +x, 1,80 m groß. Die Knochennamen erwartet die Engine genau so.
fn puppet() -> RawMesh {
    let v = Vec3::new;
    let (d, inw) = (v(0.60, -0.80, 0.0), v(-0.80, -0.60, 0.0));
    let (sh, hip) = (v(0.185, 1.455, 0.02), v(0.095, 0.93, 0.0));
    let (el, knee, foot, toe) = (sh + d * 0.29, v(0.10, 0.50, -0.005), v(0.105, 0.085, 0.02), v(0.11, 0.03, -0.12));
    let wrist = el + d * 0.265;
    let mut bones: Vec<(String, i32, Vec3)> = vec![];
    let add = |n: String, parent: &str, p: Vec3, b: &mut Vec<(String, i32, Vec3)>| {
        let i = b.iter().position(|x| x.0 == parent).map_or(-1, |i| i as i32);
        b.push((n, i, p));
    };
    for (n, p, at) in [
        ("hips", "", v(0.0, 0.96, 0.0)),
        ("spine", "hips", v(0.0, 1.08, 0.01)),
        ("chest", "spine", v(0.0, 1.26, 0.02)),
        ("neck", "chest", v(0.0, 1.50, 0.025)),
        ("head", "neck", v(0.0, 1.585, 0.01)),
    ] {
        add(n.into(), p, at, &mut bones);
    }
    for (s, x) in [("l", -1.0), ("r", 1.0)] {
        for (n, p, at) in [
            ("clav", "chest", v(0.03, 1.44, 0.01)),
            ("arm", "clav", sh),
            ("fore", "arm", el),
            ("hand", "fore", wrist),
            ("fingers", "hand", wrist + d * 0.09 - inw * 0.012),
            ("leg", "hips", hip),
            ("shin", "leg", knee),
            ("foot", "shin", foot),
            ("toe", "foot", toe),
        ] {
            let p = if p == "chest" || p == "hips" { p.to_string() } else { format!("{p}_{s}") };
            add(format!("{n}_{s}"), &p, at * v(x, 1.0, 1.0), &mut bones);
        }
    }
    // Umhang: 5 Bahnen zu 6 Knochen, Namen `cape_<spalte>_<reihe>` bewegt die Engine als Stoff
    const COLS: usize = 5;
    const ROWS: usize = 6;
    let cape = |u: f32, t: f32| {
        let a = (u - 0.5) * (2.5 + 0.35 * t);
        let (rx, rz) =
            (0.205 + 0.13 * t + 0.02 * (u * 19.0).sin() * t, 0.135 + 0.13 * t + 0.022 * (u * 24.0 + 1.0).sin() * t);
        v(a.sin() * rx, 1.485 - 0.035 * (a.sin().abs()).powi(2) - 0.98 * t, 0.02 + a.cos() * rz)
    };
    let sheet = bones.len();
    for c in 0..COLS {
        for r in 0..ROWS {
            let p = if r == 0 { "chest".into() } else { format!("cape_{c}_{}", r - 1) };
            add(format!("cape_{c}_{r}"), &p, cape(c as f32 / (COLS - 1) as f32, r as f32 / ROWS as f32), &mut bones);
        }
    }
    let id = |n: &str| bones.iter().position(|b| b.0 == n).unwrap() as u8;
    let mut m = RawMesh::default();
    // Glied: Ellipsoid zwischen zwei Punkten, `bulge` verschiebt die dickste Stelle
    let limb = |m: &mut RawMesh, mat: &str, bone: &str, a: Vec3, b: Vec3, wide: Vec2, bulge: f32| {
        let (axis, mid) = ((b - a).normalize(), (a + b) * 0.5);
        let side = if axis.y.abs() > 0.5 { (Vec3::X - axis * axis.x).normalize() } else { Vec3::Y };
        let (front, half) = (axis.cross(side), a.distance(b) * 0.5);
        let from = grid(m, mat, 28, 22, true, |u, t| {
            let ((s, c), (sp, cp)) = ((u * TAU).sin_cos(), ((t - 0.5) * TAU * 0.5).sin_cos());
            // Etwas voller als eine Ellipse, damit es gedrechselt aussieht
            let r = cp.max(0.0).powf(0.72) * (1.0 + bulge * sp);
            let p = mid + axis * sp * half + (side * c * wide.x + front * s * wide.y) * r;
            Vertex { uv: (oct_encode(axis) + 3.0).to_array(), ..vert(p, axis, [1.0, 0.0, 0.5, 0.0]) }
        });
        close(m, from);
        m.skin.resize(m.vertices.len(), Skin { joints: [id(bone), 0, 0, 0], weights: [255, 0, 0, 0] });
    };
    let w = Vec2::new;
    limb(&mut m, "wood", "hips", v(0.0, 0.86, 0.0), v(0.0, 1.06, 0.005), w(0.150, 0.108), -0.12);
    limb(&mut m, "joint", "spine", v(0.0, 1.00, 0.005), v(0.0, 1.22, 0.012), w(0.098, 0.080), 0.0);
    limb(&mut m, "wood", "chest", v(0.0, 1.13, 0.012), v(0.0, 1.51, 0.022), w(0.163, 0.112), 0.22);
    limb(&mut m, "joint", "neck", v(0.0, 1.45, 0.025), v(0.0, 1.62, 0.010), w(0.044, 0.044), 0.0);
    limb(&mut m, "wood", "head", v(0.0, 1.565, -0.012), v(0.0, 1.815, 0.012), w(0.082, 0.098), 0.18);
    for (s, x) in [("l", -1.0), ("r", 1.0)] {
        let q = v(x, 1.0, 1.0);
        let mut part = |mat: &str, bone: &str, a: Vec3, b: Vec3, wide: Vec2, bulge: f32| {
            limb(&mut m, mat, &format!("{bone}_{s}"), a * q, b * q, wide, bulge)
        };
        part("joint", "arm", sh - d * 0.055, sh + d * 0.055, w(0.056, 0.056), 0.0);
        part("wood", "arm", sh + d * 0.03, el - d * 0.018, w(0.047, 0.050), -0.12);
        part("joint", "fore", el - d * 0.036, el + d * 0.036, w(0.036, 0.036), 0.0);
        part("wood", "fore", el + d * 0.016, wrist - d * 0.010, w(0.039, 0.043), -0.22);
        part("joint", "hand", wrist - d * 0.024, wrist + d * 0.024, w(0.024, 0.024), 0.0);
        part("wood", "hand", wrist + d * 0.004, wrist + d * 0.105, w(0.024, 0.041), 0.05);
        part("wood", "fingers", wrist + d * 0.085, wrist + d * 0.185, w(0.017, 0.036), -0.2);
        part("joint", "leg", hip + Vec3::Y * 0.065, hip - Vec3::Y * 0.065, w(0.066, 0.066), 0.0);
        part("wood", "leg", hip - Vec3::Y * 0.03, knee + Vec3::Y * 0.020, w(0.076, 0.080), -0.20);
        part("joint", "shin", knee + Vec3::Y * 0.048, knee - Vec3::Y * 0.048, w(0.048, 0.048), 0.0);
        part("wood", "shin", knee - Vec3::Y * 0.020, foot + Vec3::Y * 0.022, w(0.050, 0.056), -0.22);
        part("joint", "foot", foot + Vec3::Y * 0.034, foot - Vec3::Y * 0.034, w(0.034, 0.034), 0.0);
        part("wood", "foot", v(0.106, 0.042, 0.085), v(0.110, 0.034, -0.135), w(0.037, 0.045), 0.1);
        part("wood", "toe", v(0.110, 0.030, -0.095), v(0.112, 0.028, -0.185), w(0.026, 0.041), 0.0);
    }
    // Kragen, danach der Umhang
    let from = grid(&mut m, "cloak", 48, 14, true, |u, t| {
        let ((s, c), (b, a)) = ((u * TAU).sin_cos(), (t * TAU).sin_cos());
        let r = 0.034 + 0.006 * (u * TAU * 5.0).sin();
        let p = v(
            c * (0.112 + r * a),
            1.490 + 0.012 * (u * TAU * 3.0).cos() + 0.020 * s + r * b * 0.9,
            0.020 + s * (0.090 + r * a),
        );
        vert(p, Vec3::Y, [0.8 + 0.2 * b, 0.0, 0.5, 0.0])
    });
    close(&mut m, from);
    m.skin.resize(m.vertices.len(), Skin { joints: [id("chest"), 0, 0, 0], weights: [255, 0, 0, 0] });
    let (nu, nv) = (72, 90);
    let from = grid(&mut m, "cloak", nu, nv, false, |u, t| vert(cape(u, t), Vec3::Z, [1.0, 0.0, 0.5 - 0.25 * t, 0.0]));
    // Außen ist hinten: Dreiecke so drehen, dass die Normale vom Rücken weg zeigt
    m.smooth(from);
    if unpack_normal(m.vertices[from + (nv / 2) * (nu + 1) + nu / 2].normal).z < 0.0 {
        m.indices.chunks_exact_mut(3).filter(|t| t[0] as usize >= from).for_each(|t| t.swap(1, 2));
        m.smooth(from);
    }
    for i in 0..(nu + 1) * (nv + 1) {
        let (a, b) = (
            (i % (nu + 1)) as f32 / nu as f32 * (COLS - 1) as f32,
            ((i / (nu + 1)) as f32 / nv as f32 * ROWS as f32 - 0.5).clamp(0.0, (ROWS - 1) as f32),
        );
        let (a0, b0) = ((a as usize).min(COLS - 2), (b as usize).min(ROWS - 2));
        let (fa, fb) = (a - a0 as f32, b - b0 as f32);
        let j = |c: usize, r: usize| (sheet + c * ROWS + r) as u8;
        m.skin.push(Skin {
            joints: [j(a0, b0), j(a0 + 1, b0), j(a0, b0 + 1), j(a0 + 1, b0 + 1)],
            weights: weights([(1.0 - fa) * (1.0 - fb), fa * (1.0 - fb), (1.0 - fa) * fb, fa * fb]),
        });
    }
    m.bones = bones
        .iter()
        .map(|(n, p, at)| Bone {
            name: n.clone(),
            parent: *p,
            pos: *at - if *p >= 0 { bones[*p as usize].2 } else { Vec3::ZERO },
            rot: Quat::IDENTITY,
        })
        .collect();
    m
}
/// Vier Gewichte auf Bytes runden, Summe bleibt genau 255
pub fn weights(w: [f32; 4]) -> [u8; 4] {
    let s = w.iter().sum::<f32>().max(1e-9);
    let mut q = w.map(|x| (x / s * 255.0).round() as i32);
    let k = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap();
    q[k] += 255 - q.iter().sum::<i32>();
    q.map(|x| x.clamp(0, 255) as u8)
}

type Make = Box<dyn Fn() -> RawMesh + Sync + Send>;
fn models(dir: &Path) -> Result<()> {
    let v = Vec3::new;
    let all: Vec<(&str, Make)> = vec![
        ("terrain", Box::new(terrain)),
        ("mountains", Box::new(mountains)),
        ("rock0", Box::new(move || rock(3, v(0.95, 0.70, 0.80), 44))),
        ("rock1", Box::new(move || rock(8, v(0.70, 0.62, 0.95), 44))),
        ("rock2", Box::new(move || rock(14, v(1.10, 0.52, 0.85), 44))),
        ("menhir0", Box::new(move || menhir(1, v(0.56, 1.45, 0.32)))),
        ("menhir1", Box::new(move || menhir(5, v(0.46, 1.62, 0.36)))),
        ("menhir2", Box::new(move || menhir(9, v(0.68, 1.22, 0.30)))),
        ("column", Box::new(|| column(2, None))),
        ("column_broken", Box::new(|| column(6, Some(1.7)))),
        (
            "lintel",
            Box::new(move || {
                let mut m = RawMesh::default();
                block(&mut m, "stone", v(2.05, 0.24, 0.42), 0.06, 60, 4, 0.8, |p| p + Vec3::Y * 0.24);
                m
            }),
        ),
        (
            "pedestal",
            Box::new(move || {
                let mut m = RawMesh::default();
                block(&mut m, "stone", v(0.85, 0.15, 0.85), 0.05, 34, 21, 1.0, |p| p + Vec3::Y * 0.08);
                block(&mut m, "stone", v(0.40, 0.42, 0.40), 0.05, 34, 22, 0.7, |p| {
                    v(p.x * (1.0 - 0.22 * p.y), p.y + 0.60, p.z * (1.0 - 0.22 * p.y))
                });
                m
            }),
        ),
        ("crystal", Box::new(crystal)),
        ("meadow0", Box::new(|| meadow(2, 0))),
        ("meadow1", Box::new(|| meadow(5, 9))),
        ("tree0", Box::new(|| tree(1, 9.5))),
        ("tree1", Box::new(|| tree(4, 7.0))),
        ("wanderer", Box::new(puppet)),
    ];
    all.par_iter().try_for_each(|(n, f)| f().save(&dir.join(format!("{n}.skraw"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Alle Startmodelle lassen sich aufbereiten, und die Figur hat das Skelett, das die Engine will.
    #[test]
    fn starter_models_cook() {
        let d = std::env::temp_dir().join(format!("skald_new_{}", std::process::id()));
        models(&d).unwrap();
        for f in std::fs::read_dir(&d).unwrap().flatten() {
            let m = RawMesh::load(&f.path()).unwrap().cook(&[]).unwrap();
            if f.file_name() == "wanderer.skraw" {
                skald_core::anim::Rig::new(&m.info.bones).unwrap();
            }
        }
        std::fs::remove_dir_all(d).ok();
    }
    #[test]
    fn names() {
        assert!(name_ok("mein_spiel-2"));
        for n in ["", "..", "a/b", "a b", "-x", "ä"] {
            assert!(!name_ok(n), "{n}");
        }
    }
}
