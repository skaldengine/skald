//! Ein Mensch ohne Netz in einer Welt aus Quadern, dazu ein Protokoll jedes Bildes.
use glam::Vec3;
use skald_asset::{Bone, MeshInfo};
use skald_core::{assets::Assets, input::Input, script::Game};
use std::sync::Arc;

pub const DT: f32 = 1.0 / 60.0;

pub fn bones() -> Vec<Bone> {
    let mid =
        [("hips", "", [0.0, 0.96, 0.0]), ("spine", "hips", [0.0, 1.08, 0.01]), ("chest", "spine", [0.0, 1.26, 0.02])];
    let top = [("neck", "chest", [0.0, 1.5, 0.02]), ("head", "neck", [0.0, 1.58, 0.01])];
    let side = [
        ("clav", "chest", [0.03, 1.44, 0.01]),
        ("arm", "clav", [0.185, 1.45, 0.02]),
        ("fore", "arm", [0.36, 1.22, 0.02]),
        ("hand", "fore", [0.52, 1.01, 0.02]),
        ("fingers", "hand", [0.57, 0.94, 0.02]),
        ("leg", "hips", [0.095, 0.93, 0.0]),
        ("shin", "leg", [0.1, 0.5, -0.005]),
        ("foot", "shin", [0.105, 0.085, 0.02]),
        ("toe", "foot", [0.11, 0.03, -0.12]),
    ];
    let mut all: Vec<(String, String, Vec3)> =
        mid.iter().chain(&top).map(|(n, p, at)| (n.to_string(), p.to_string(), Vec3::from(*at))).collect();
    for (s, x) in [("l", -1.0), ("r", 1.0)] {
        for (n, p, at) in side {
            let p = if ["chest", "hips"].contains(&p) { p.into() } else { format!("{p}_{s}") };
            all.push((format!("{n}_{s}"), p, Vec3::from(at) * Vec3::new(x, 1.0, 1.0)));
        }
    }
    let find = |n: &str| all.iter().position(|b| b.0 == n);
    all.iter()
        .map(|(n, p, at)| Bone {
            name: n.clone(),
            parent: find(p).map_or(-1, |i| i as i32),
            pos: *at - find(p).map_or(Vec3::ZERO, |i| all[i].2),
            rot: Default::default(),
        })
        .collect()
}

/// Quader der Szene
pub struct Quader {
    pub name: String,
    pub at: Vec3,
    pub half: Vec3,
    /// Gieren, Nicken, Rollen in Grad
    pub rot: [f32; 3],
}
pub fn quader(at: [f32; 3], half: [f32; 3]) -> Quader {
    Quader { name: String::new(), at: at.into(), half: half.into(), rot: [0.0; 3] }
}
/// Treppe entlang −z: `n` Stufen, die erste beginnt bei z = 0
pub fn stairs(n: usize, high: f32, deep: f32) -> Vec<Quader> {
    (0..n)
        .map(|k| {
            let y = (k + 1) as f32 * high * 0.5;
            quader([0.0, y, -(k as f32 + 0.5) * deep], [1.5, y, deep * 0.5])
        })
        .collect()
}

/// Ein Bild aus dem Leben des Helden
#[derive(Clone, Debug, PartialEq)]
pub struct Bild {
    pub pos: Vec3,
    /// Höhe des sichtbaren Körpers
    pub smooth: f32,
    pub grounded: bool,
    pub feet: [Vec3; 2],
    pub hips: f32,
    pub yaw: f32,
}
pub struct Lauf {
    pub g: Game,
    pub a: Assets,
    pub film: Vec<Bild>,
    pub dt: f32,
}
impl Lauf {
    pub fn new(name: &str, at: [f32; 3], boxes: &[Quader]) -> Self {
        let root = std::env::temp_dir().join(format!("skald_laufen_{name}"));
        std::fs::remove_dir_all(&root).ok();
        let mut scene = format!("[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\npos = {at:?}\n");
        for b in boxes {
            let name = if b.name.is_empty() { String::new() } else { format!("name = \"{}\"\n", b.name) };
            scene += &format!(
                "[[entity]]\n{name}pos = {:?}\nrot = {:?}\ncollider = {{ shape = \"box\", size = {:?} }}\n",
                b.at.to_array(),
                b.rot,
                b.half.to_array()
            );
        }
        let who = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\naccel = 60\n";
        let files = [
            ("games/t/game.toml", "title = \"t\"\nstart = \"s\""),
            ("games/t/materials.toml", ""),
            ("games/t/characters/mensch.toml", who),
            ("games/t/anims/a.toml", "[steht]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n"),
            ("games/t/scenes/s.toml", &scene),
            ("games/t/scripts/s.luau", "held = world:find('held')\nfunction tick(dt) if zieh then zieh(dt) end end"),
            ("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
        ];
        for (f, t) in files {
            let p = root.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            // Ein anderer Test liest vielleicht gerade: Gleiches nicht noch einmal schreiben
            if std::fs::read(&p).ok().as_deref() != Some(t.as_bytes()) {
                std::fs::write(&p, t).unwrap();
            }
        }
        let mut a = Assets::open(&skald_core::files::Workspace::flat(root), "t").unwrap();
        let mut m = MeshInfo::default();
        m.bones = bones();
        a.models.insert("mensch".into(), Arc::new(m));
        let g = Game::new(&a, "s", Default::default()).unwrap();
        Self { g, a, film: vec![], dt: DT }
    }
    pub fn eval(&mut self, code: &str) -> String {
        self.g.eval(code).unwrap()
    }
    pub fn tick(&mut self) -> Bild {
        self.g.tick(&self.a, Input { dt: self.dt, ..Default::default() }, [1920, 1080]).unwrap();
        let w = self.g.world.borrow();
        let e = w.get(w.find("held").unwrap()).unwrap();
        let c = e.char.as_ref().unwrap();
        let bone = |n| c.anim.bone_pos(n).unwrap();
        let b = Bild {
            pos: e.pos,
            smooth: e.pos.y + c.stance.ease,
            grounded: c.grounded,
            feet: [bone("foot_l"), bone("foot_r")],
            hips: bone("hips").y,
            yaw: c.yaw,
        };
        drop(w);
        self.film.push(b.clone());
        b
    }
    /// `s` Sekunden mit dieser Geschwindigkeit laufen, den Blick voraus
    pub fn walk(&mut self, x: f32, z: f32, s: f32) -> Bild {
        let yaw = (-x).atan2(-z).to_degrees();
        let turn = if x == 0.0 && z == 0.0 { String::new() } else { format!("; held.yaw = {yaw}") };
        self.eval(&format!("held.vel = v3({x}, 0, {z}){turn}"));
        for _ in 0..(s / self.dt).round() as usize {
            self.tick();
        }
        self.film.last().unwrap().clone()
    }
    pub fn steps(&self) -> impl Iterator<Item = (&Bild, &Bild)> {
        self.film.iter().zip(&self.film[1..])
    }
}
