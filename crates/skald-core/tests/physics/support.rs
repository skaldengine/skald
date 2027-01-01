use glam::Vec3;
use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_core::{assets::Assets, input::Input, script::Game};

const HUMAN: [(&str, &str, [f32; 3]); 5] = [
    ("hips", "", [0.0, 0.96, 0.0]),
    ("spine", "hips", [0.0, 1.08, 0.01]),
    ("chest", "spine", [0.0, 1.26, 0.02]),
    ("neck", "chest", [0.0, 1.5, 0.02]),
    ("head", "neck", [0.0, 1.58, 0.01]),
];
const SIDE: [(&str, &str, [f32; 3]); 9] = [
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
fn bones() -> Vec<skald_asset::Bone> {
    let mut all: Vec<(String, String, Vec3)> =
        HUMAN.iter().map(|(n, p, at)| (n.to_string(), p.to_string(), Vec3::from(*at))).collect();
    for (s, x) in [("l", -1.0), ("r", 1.0)] {
        for (n, p, at) in SIDE {
            let p = if ["chest", "hips"].contains(&p) { p.into() } else { format!("{p}_{s}") };
            all.push((format!("{n}_{s}"), p, Vec3::from(at) * Vec3::new(x, 1.0, 1.0)));
        }
    }
    let find = |n: &str| all.iter().position(|b| b.0 == n);
    let bone = |(n, p, at): &(String, String, Vec3)| skald_asset::Bone {
        name: n.clone(),
        parent: find(p).map_or(-1, |i| i as i32),
        pos: *at - find(p).map_or(Vec3::ZERO, |i| all[i].2),
        rot: Default::default(),
    };
    all.iter().map(bone).collect()
}
pub fn block(min: Vec3, max: Vec3) -> RawMesh {
    blocks(&[(min, max)])
}
fn blocks(all: &[(Vec3, Vec3)]) -> RawMesh {
    let mut m = RawMesh { materials: vec!["stone".into()], ..Default::default() };
    all.iter().for_each(|(min, max)| add(*min, *max, &mut m));
    m
}
fn add(min: Vec3, max: Vec3, m: &mut RawMesh) {
    for k in 0..6 {
        let (a, s) = (k / 2, if k % 2 == 0 { 1.0 } else { -1.0 });
        let n = Vec3::AXES[a] * s;
        let (u, v) = (Vec3::AXES[(a + 1) % 3], Vec3::AXES[(a + 2) % 3] * s);
        let i = m.vertices.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = (min + max) * 0.5 + (max - min) * 0.5 * (n + u * x + v * y);
            m.vertices.push(Vertex { pos: p.into(), normal: pack_normal(n), ..Default::default() });
        }
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        m.tri_material.extend([0, 0]);
    }
}
fn bridge() -> RawMesh {
    let deck = (0..6).map(|k| (Vec3::new(k as f32 - 3.0, 3.0, -1.0), Vec3::new(k as f32 - 2.005, 3.4, 1.0)));
    let piers = (0..12).map(|k| {
        let low = Vec3::new(if k < 6 { -2.75 } else { 2.25 }, (k % 6) as f32 * 0.5, -0.25);
        (low, low + Vec3::new(0.5, 0.495, 0.5))
    });
    blocks(&deck.chain(piers).collect::<Vec<_>>())
}

pub struct Yard {
    pub g: Game,
    a: Assets,
}
fn models(dir: &std::path::Path) {
    std::fs::create_dir_all(dir).unwrap();
    block(Vec3::new(-2.0, 0.0, -0.15), Vec3::new(2.0, 2.0, 0.15)).save(&dir.join("wall.skraw")).unwrap();
    block(Vec3::new(-0.15, 0.0, -0.15), Vec3::new(0.15, 0.4, 0.15)).save(&dir.join("jar.skraw")).unwrap();
    block(Vec3::new(-0.2, 0.0, -0.2), Vec3::new(0.2, 3.0, 0.2)).save(&dir.join("tower.skraw")).unwrap();
    block(Vec3::new(-0.25, 0.0, -0.2), Vec3::new(0.25, 0.4, 0.2)).save(&dir.join("sack.skraw")).unwrap();
    bridge().save(&dir.join("bridge.skraw")).unwrap();
    let mut man = block(Vec3::new(-0.2, 0.0, -0.1), Vec3::new(0.2, 1.8, 0.1));
    man.bones = bones();
    man.skin = vec![skald_asset::Skin { joints: [0; 4], weights: [255, 0, 0, 0] }; man.vertices.len()];
    man.save(&dir.join("man.skraw")).unwrap();
    man.save(&dir.join("man_bare.skraw")).unwrap();
}
const CARS: &str = "format = 2\nname = \"cars\"\nversion = \"0.1.0\"\nnative = [\"cars\"]\n";
const PEDALS: &str = "[[action]]\nname = \"throttle\"\npad = [\"RightTrigger2\"]\nanalog = true\n\
                      [[action]]\nname = \"brake\"\nanalog = true\n[[action]]\nname = \"clutch\"\nanalog = true\n\
                      [[action]]\nname = \"handbrake\"\nanalog = true\n";

static ROOT: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

fn own_root() -> std::path::PathBuf {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("physics");
    let one_process_per_test = std::env::var_os("NEXTEST").is_some();
    let test = std::thread::current().name().unwrap_or("main").replace("::", "-");
    if one_process_per_test { root.join(test) } else { root }
}

impl Yard {
    pub fn new(name: &str, scene: &str) -> Self {
        let mut lock = ROOT.lock().unwrap_or_else(|e| e.into_inner());
        let first = lock.is_none();
        let root = lock.get_or_insert_with(own_root).clone();
        if first {
            std::fs::remove_dir_all(&root).ok();
        }
        let scene = format!(
            "{scene}\n[[entity]]\nname = \"floor\"\npos = [0, -1, 0]\n\
             collider = {{ shape = \"box\", size = [40, 1, 40], material = \"earth\" }}\n"
        );
        let who = "model = \"man\"\nanims = \"a\"\nidle = \"stands\"\nradius = 0.3\nheight = 1.8\naccel = 60\n";
        let ram = format!("{who}weight = 900\n[smash]\nrun = 1\n");
        let fist = format!("{who}[smash]\nblow = 400\n");
        let game = format!(
            "title = \"t\"\nstart = \"{name}\"\n\
             preload = [\"wall\", \"jar\", \"tower\", \"sack\", \"bridge\", \"man_bare\"]\n[packages]\ncars = \"0.1\""
        );
        let [scene_file, script] = [format!("games/t/scenes/{name}.toml"), format!("games/t/scripts/{name}.luau")];
        let files = [
            ("games/t/game.toml", &game[..]),
            ("games/t/packages/cars/package.toml", CARS),
            ("games/t/materials.toml", ""),
            (
                "games/t/breakables.toml",
                "[wall]\npieces = 60\nstrength = 1.0\n[jar]\nkind = \"clay\"\npieces = 14\n[tower]\npieces = 40\nseed = 3\n\
                 [bridge]\nparts = true\npieces = 18\nbuilding = true\n",
            ),
            ("games/t/bots/hands.luau", "return function() return store.hands end"),
            ("games/t/input.toml", PEDALS),
            ("games/t/fabrics.toml", "[sack]\nsolid = true\nspacing = 0.1\ndensity = 90\nfirm = 15\n"),
            ("games/t/characters/man.toml", who),
            ("games/t/characters/ram.toml", &ram[..]),
            ("games/t/characters/fist.toml", &fist[..]),
            ("games/t/anims/a.toml", "[stands]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n"),
            (&scene_file[..], &scene),
            (
                &script,
                "log = {}\nlocal all = {'touch','fall','rest','rise','break','crack','snap','enter','leave','bump','rip','collapse'}\n\
                 for _, n in all do\n\
                 log[n] = 0; on(n, function() log[n] += 1 end) end\nheld = world:find('held')\n",
            ),
            ("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
        ];
        for (f, t) in files {
            let p = root.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            if std::fs::read(&p).ok().as_deref() != Some(t.as_bytes()) {
                std::fs::write(&p, t).unwrap();
            }
        }
        if first {
            models(&root.join("games/t/models"));
        }
        let mut a = Assets::open(&skald_core::files::Workspace::flat(root.clone()), "t").unwrap();
        let all = a.all_models().unwrap();
        a.load_infos(&all).unwrap();
        let g = Game::new(&a, name, Default::default()).unwrap();
        drop(lock);
        Self { g, a }
    }
    pub fn eval(&mut self, code: &str) -> String {
        self.g.eval(code).unwrap_or_else(|e| panic!("{code}: {e:#}"))
    }
    pub fn num(&mut self, code: &str) -> f32 {
        let t = self.eval(&format!("return {code}"));
        t.parse().unwrap_or_else(|_| panic!("{code} = {t}"))
    }
    pub fn hands(&mut self, t: &str, frames: usize) {
        self.eval(&format!("store.hands = {t}"));
        self.g.set_bot(&self.a, Some("hands")).unwrap();
        self.frames(frames, 1.0 / 60.0);
    }
    pub fn reload(&mut self) {
        let (name, store) = {
            let mut w = self.g.world.borrow_mut();
            (w.scene_name.clone(), w.kept(true))
        };
        self.g = Game::new(&self.a, &name, store).unwrap();
    }
    pub fn run(&mut self, secs: f32) {
        self.frames((secs * 60.0).round() as usize, 1.0 / 60.0);
    }
    pub fn frames(&mut self, n: usize, dt: f32) {
        for _ in 0..n {
            self.g.tick(&self.a, Input { dt, ..Default::default() }, [1920, 1080]).unwrap();
        }
    }
}
