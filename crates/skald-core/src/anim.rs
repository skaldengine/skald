//! Figuren bewegen. Animationen sind Text: Statt Knochenwinkeln beschreibt man Ziele, also wo Hände,
//! Klinge, Füße und Hüfte sein sollen. Arme und Beine berechnet die Engine selbst, Füße treten auf
//! und bleiben stehen, Umhänge folgen der Bewegung.
//!
//! Achsen einer Figur: vorne = -z, rechts = +x, oben = +y. Winkel in Grad als [drehen, neigen, rollen].
use crate::scene::quat_deg;
use anyhow::{Context, Result, bail, ensure};
use glam::{Mat3, Mat4, Quat, Vec3};
use serde::Deserialize;
use skald_asset::Bone;
use std::{collections::BTreeMap, sync::Arc};

pub const FWD: Vec3 = Vec3::NEG_Z;

// ---------------------------------------------------------------- Skelett
#[derive(Clone, Debug)]
struct Limb {
    a: usize,
    b: usize,
    c: usize,
    end: Option<usize>,
    la: f32,
    lb: f32,
}
/// Stoffbahnen: Spalten × Reihen von Knochen, z. B. `cape_0_0` … `cape_4_5`.
#[derive(Clone, Debug)]
struct Sheet {
    parent: usize,
    cols: usize,
    rows: usize,
    bones: Vec<usize>,
    closed: bool,
}
#[derive(Clone, Debug)]
pub struct Rig {
    pub names: Vec<String>,
    pub parent: Vec<i32>,
    /// Ruhelage im Modell. Alle Knochen sind dort unverdreht.
    pub bind: Vec<Vec3>,
    spine: [usize; 5],
    clav: [usize; 2],
    arm: [Limb; 2],
    leg: [Limb; 2],
    toe: [Option<usize>; 2],
    sheets: Vec<Sheet>,
    pub ankle: f32,
    /// Kein Mensch: Knochenketten statt Arme und Beine, der Körper folgt einer Linie (`e:body`)
    pub free: Option<Free>,
}
/// Schlangen, Drachen, Fische: `body` ist die Wirbelsäule vom Hals zum Schwanz, `hair` weht von selbst mit.
#[derive(Clone, Debug, Default)]
pub struct Free {
    body: Vec<usize>,
    hair: Vec<Vec<usize>>,
}
impl Rig {
    /// Skelett ohne Menschenform. Ketten heißen `name_0, name_1 …` oder `name_00, name_01 …`.
    pub fn creature(bones: &[Bone], body: &str, hair: &[String]) -> Result<Self> {
        let names: Vec<String> = bones.iter().map(|b| b.name.clone()).collect();
        let parent: Vec<i32> = bones.iter().map(|b| b.parent).collect();
        let mut bind = vec![Vec3::ZERO; bones.len()];
        for (i, b) in bones.iter().enumerate() {
            ensure!(b.parent < i as i32, "bone '{}': parents must come before their children", b.name);
            bind[i] = b.pos + if b.parent >= 0 { bind[b.parent as usize] } else { Vec3::ZERO };
        }
        let chain = |n: &str| -> Result<Vec<usize>> {
            let c: Vec<usize> = (0..)
                .map_while(|k| names.iter().position(|x| *x == format!("{n}_{k}") || *x == format!("{n}_{k:02}")))
                .collect();
            ensure!(c.len() > 1, "bone chain '{n}_0, {n}_1 …' is missing. Available: {names:?}");
            Ok(c)
        };
        let free = Free { body: chain(body)?, hair: hair.iter().map(|h| chain(h)).collect::<Result<_>>()? };
        let limb = Limb { a: 0, b: 0, c: 0, end: None, la: 0.0, lb: 0.0 };
        Ok(Self {
            names,
            parent,
            bind,
            spine: [0; 5],
            clav: [0; 2],
            arm: [limb.clone(), limb.clone()],
            leg: [limb.clone(), limb],
            toe: [None; 2],
            sheets: vec![],
            ankle: 0.0,
            free: Some(free),
        })
    }
    pub fn new(bones: &[Bone]) -> Result<Self> {
        let names: Vec<String> = bones.iter().map(|b| b.name.clone()).collect();
        let parent: Vec<i32> = bones.iter().map(|b| b.parent).collect();
        let mut bind = vec![Vec3::ZERO; bones.len()];
        for (i, b) in bones.iter().enumerate() {
            ensure!(b.parent < i as i32, "bone '{}': parents must come before their children", b.name);
            bind[i] = b.pos + if b.parent >= 0 { bind[b.parent as usize] } else { Vec3::ZERO };
        }
        let find = |n: &str| names.iter().position(|x| x == n);
        let need = |n: &str| find(n).with_context(|| format!("the skeleton needs a bone called '{n}'"));
        let limb = |a: &str, b: &str, c: &str, e: &str| -> Result<Limb> {
            let (a, b, c) = (need(a)?, need(b)?, need(c)?);
            Ok(Limb { a, b, c, end: find(e), la: bind[a].distance(bind[b]), lb: bind[b].distance(bind[c]) })
        };
        let mut sheets = vec![];
        for (i, n) in names.iter().enumerate() {
            let Some(base) = n.strip_suffix("_0_0") else { continue };
            let cols = (0..).take_while(|c| find(&format!("{base}_{c}_0")).is_some()).count();
            let rows = (0..).take_while(|r| find(&format!("{base}_0_{r}")).is_some()).count();
            let mut b = vec![];
            for c in 0..cols {
                for r in 0..rows {
                    b.push(need(&format!("{base}_{c}_{r}"))?);
                }
            }
            sheets.push(Sheet {
                parent: parent[i].max(0) as usize,
                cols,
                rows,
                bones: b,
                closed: base.starts_with("skirt"),
            });
        }
        Ok(Self {
            spine: [need("hips")?, need("spine")?, need("chest")?, need("neck")?, need("head")?],
            clav: [need("clav_l")?, need("clav_r")?],
            arm: [limb("arm_l", "fore_l", "hand_l", "fingers_l")?, limb("arm_r", "fore_r", "hand_r", "fingers_r")?],
            leg: [limb("leg_l", "shin_l", "foot_l", "")?, limb("leg_r", "shin_r", "foot_r", "")?],
            toe: [find("toe_l"), find("toe_r")],
            ankle: bind[need("foot_l")?].y,
            sheets,
            names,
            parent,
            bind,
            free: None,
        })
    }
    pub fn bone(&self, n: &str) -> Option<usize> {
        self.names.iter().position(|x| x == n)
    }
    /// Alles auf eine Figur von 1,80 m bezogen: Posen passen dadurch auch auf Riesen.
    pub fn unit(&self) -> f32 {
        if self.free.is_some() {
            return 1.0;
        }
        self.bind[self.spine[0]].y / 0.96
    }
}

// ---------------------------------------------------------------- Pose
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub hips: Vec3,
    pub hips_r: Quat,
    pub spine: Quat,
    pub chest: Quat,
    pub head: Quat,
    /// Links, rechts. Positionen relativ zur Mitte zwischen den Schultern.
    pub hand: [Vec3; 2],
    /// Richtung, in die ein gehaltener Stab zeigt (Daumenseite)
    pub blade: [Vec3; 2],
    pub roll: [f32; 2],
    /// Ellenbogen anheben, Grad
    pub elbow: [f32; 2],
    pub foot: [Vec3; 2],
    pub foot_yaw: [f32; 2],
    pub knee: [f32; 2],
    pub grip: [f32; 2],
    /// Linke Hand liegt mit an der Waffe (0..1)
    pub two: f32,
    /// Füße folgen genau der Pose, ohne eigenen Nachstellschritt (0..1)
    pub exact: f32,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            hips: Vec3::ZERO,
            hips_r: Quat::IDENTITY,
            spine: Quat::IDENTITY,
            chest: Quat::IDENTITY,
            head: Quat::IDENTITY,
            hand: [Vec3::new(-0.26, -0.56, -0.04), Vec3::new(0.26, -0.56, -0.04)],
            blade: [FWD, FWD],
            roll: [0.0; 2],
            elbow: [0.0; 2],
            foot: [Vec3::new(-0.11, 0.0, 0.0), Vec3::new(0.11, 0.0, 0.0)],
            foot_yaw: [8.0, -8.0],
            knee: [0.0; 2],
            grip: [0.35, 0.35],
            two: 0.0,
            exact: 0.0,
        }
    }
}
fn slerp_dir(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    let (a, b) = (a.normalize_or(FWD), b.normalize_or(FWD));
    let q = Quat::from_rotation_arc(a, b);
    Quat::IDENTITY.slerp(q, t) * a
}
/// Hände laufen auf Bögen um die Schultern statt auf geraden Linien.
fn arc(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    let (la, lb) = (a.length(), b.length());
    if la < 0.05 || lb < 0.05 { a.lerp(b, t) } else { slerp_dir(a, b, t) * (la + (lb - la) * t) }
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
impl Pose {
    pub fn lerp(&self, b: &Pose, t: f32) -> Pose {
        self.lerp2(b, t, t)
    }
    /// Unter- und Oberkörper getrennt überblenden
    pub fn lerp2(&self, b: &Pose, low: f32, up: f32) -> Pose {
        let a = self;
        let p = |f: fn(&Pose) -> [f32; 2], t: f32| [mix(f(a)[0], f(b)[0], t), mix(f(a)[1], f(b)[1], t)];
        Pose {
            hips: a.hips.lerp(b.hips, low),
            hips_r: a.hips_r.slerp(b.hips_r, low),
            spine: a.spine.slerp(b.spine, up),
            chest: a.chest.slerp(b.chest, up),
            head: a.head.slerp(b.head, up),
            hand: [0, 1].map(|i| arc(a.hand[i], b.hand[i], up)),
            blade: [0, 1].map(|i| slerp_dir(a.blade[i], b.blade[i], up)),
            roll: p(|q| q.roll, up),
            elbow: p(|q| q.elbow, up),
            foot: [0, 1].map(|i| a.foot[i].lerp(b.foot[i], low)),
            foot_yaw: p(|q| q.foot_yaw, low),
            knee: p(|q| q.knee, low),
            grip: p(|q| q.grip, up),
            two: mix(a.two, b.two, up),
            exact: mix(a.exact, b.exact, low),
        }
    }
}

// ---------------------------------------------------------------- Clips aus Text
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct KeyDesc {
    t: f32,
    /// Verlauf bis hierher: "weich", "rein" (beschleunigt), "raus" (bremst), "linear", "halt"
    ease: Option<String>,
    hips: Option<Vec3>,
    hips_rot: Option<[f32; 3]>,
    spine: Option<[f32; 3]>,
    chest: Option<[f32; 3]>,
    head: Option<[f32; 3]>,
    hand_l: Option<Vec3>,
    hand_r: Option<Vec3>,
    blade: Option<Vec3>,
    blade_l: Option<Vec3>,
    roll: Option<f32>,
    elbow_l: Option<f32>,
    elbow_r: Option<f32>,
    foot_l: Option<[f32; 4]>,
    foot_r: Option<[f32; 4]>,
    knees: Option<[f32; 2]>,
    grip: Option<[f32; 2]>,
    two: Option<f32>,
    exact: Option<f32>,
    /// Zurückgelegter Weg bis hierher: [rechts, vorne] in Metern
    r#move: Option<[f32; 2]>,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct EventDesc {
    pub t: f32,
    pub name: String,
    #[serde(default)]
    pub value: f32,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ClipDesc {
    #[serde(default)]
    r#loop: bool,
    /// Ausgangspose, Standard: erste Pose der Datei
    base: Option<String>,
    /// Nur Oberkörper: Beine laufen weiter
    #[serde(default)]
    upper: bool,
    key: Vec<KeyDesc>,
    #[serde(default)]
    event: Vec<EventDesc>,
}
#[derive(Clone, Debug)]
struct Key {
    t: f32,
    ease: u8,
    pose: Pose,
    mv: Vec3,
}
#[derive(Clone, Debug)]
pub struct Clip {
    pub name: String,
    pub looped: bool,
    pub upper: bool,
    pub len: f32,
    keys: Vec<Key>,
    pub events: Vec<EventDesc>,
}
fn ease(k: u8, t: f32) -> f32 {
    match k {
        1 => t * t * t.sqrt(),
        2 => 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t).sqrt(),
        3 => t,
        4 => (t >= 1.0) as u32 as f32,
        _ => t * t * (3.0 - 2.0 * t),
    }
}
impl Clip {
    pub fn sample(&self, t: f32) -> (Pose, Vec3) {
        let k = &self.keys;
        let t = if self.looped { t.rem_euclid(self.len.max(1e-3)) } else { t.clamp(0.0, self.len) };
        let i = k.iter().rposition(|k| k.t <= t).unwrap_or(0);
        if i + 1 >= k.len() {
            return (k[i].pose, k[i].mv);
        }
        let (a, b) = (&k[i], &k[i + 1]);
        let u = ease(b.ease, ((t - a.t) / (b.t - a.t).max(1e-4)).clamp(0.0, 1.0));
        (a.pose.lerp(&b.pose, u), a.mv.lerp(b.mv, u))
    }
}
pub struct ClipSet(pub BTreeMap<String, Arc<Clip>>);
impl ClipSet {
    pub fn parse(text: &str, file: &str) -> Result<Self> {
        let d: BTreeMap<String, ClipDesc> = toml::from_str(text).with_context(|| format!("error in {file}"))?;
        let mut out: BTreeMap<String, Arc<Clip>> = BTreeMap::new();
        // Clips können aufeinander aufbauen: so oft durchgehen, bis alle fertig sind
        let mut left: Vec<_> = d.into_iter().collect();
        while !left.is_empty() {
            let n = left.len();
            let mut wait = vec![];
            for (name, c) in left {
                let base = match &c.base {
                    Some(b) => match out.get(b) {
                        Some(b) => b.keys[0].pose,
                        None => {
                            wait.push((name, c));
                            continue;
                        }
                    },
                    None => Pose::default(),
                };
                let clip = Self::build(&name, c, base).with_context(|| format!("{file}, animation '{name}'"))?;
                out.insert(name, Arc::new(clip));
            }
            if wait.len() == n {
                bail!(
                    "{file}: the base pose is missing or refers to itself for {:?}",
                    wait.iter().map(|w| format!("{} → {}", w.0, w.1.base.as_ref().unwrap())).collect::<Vec<_>>()
                );
            }
            left = wait;
        }
        Ok(Self(out))
    }
    fn build(name: &str, c: ClipDesc, base: Pose) -> Result<Clip> {
        ensure!(!c.key.is_empty(), "needs at least one [[{name}.key]]");
        let mut p = base;
        let mut mv = Vec3::ZERO;
        let mut keys = vec![];
        for (i, k) in c.key.iter().enumerate() {
            ensure!(i == 0 || k.t > c.key[i - 1].t, "times must ascend (key {} at t = {})", i + 1, k.t);
            if let Some(v) = k.hips {
                p.hips = v;
            }
            for (o, q) in
                [(k.hips_rot, &mut p.hips_r), (k.spine, &mut p.spine), (k.chest, &mut p.chest), (k.head, &mut p.head)]
            {
                if let Some(r) = o {
                    *q = quat_deg(r);
                }
            }
            for (i, (h, b, e)) in
                [(k.hand_l, k.blade_l, k.elbow_l), (k.hand_r, k.blade, k.elbow_r)].into_iter().enumerate()
            {
                p.hand[i] = h.unwrap_or(p.hand[i]);
                p.blade[i] = b.map_or(p.blade[i], |b| b.normalize_or(FWD));
                p.elbow[i] = e.unwrap_or(p.elbow[i]);
            }
            p.roll[1] = k.roll.unwrap_or(p.roll[1]);
            for (i, f) in [k.foot_l, k.foot_r].into_iter().enumerate() {
                if let Some(f) = f {
                    p.foot[i] = Vec3::new(f[0], f[1], f[2]);
                    p.foot_yaw[i] = f[3];
                }
            }
            p.knee = k.knees.unwrap_or(p.knee);
            p.grip = k.grip.unwrap_or(p.grip);
            p.two = k.two.unwrap_or(p.two);
            p.exact = k.exact.unwrap_or(p.exact);
            if let Some(m) = k.r#move {
                mv = Vec3::new(m[0], 0.0, -m[1]);
            }
            let e = match k.ease.as_deref() {
                None | Some("weich") => 0,
                Some("rein") => 1,
                Some("raus") => 2,
                Some("linear") => 3,
                Some("halt") => 4,
                Some(x) => bail!("unknown ease '{x}'. Allowed: weich, rein, raus, linear, halt"),
            };
            keys.push(Key { t: k.t, ease: e, pose: p, mv });
        }
        let len = keys.last().unwrap().t.max(1e-3);
        let mut events = c.event;
        events.sort_by(|a, b| a.t.total_cmp(&b.t));
        if let Some(e) = events.iter().find(|e| e.t > len) {
            bail!("event '{}' is at {} s, but the animation ends at {len} s", e.name, e.t);
        }
        Ok(Clip { name: name.into(), looped: c.r#loop, upper: c.upper, len, keys, events })
    }
}

// ---------------------------------------------------------------- Laufzeit
#[derive(Clone, Debug)]
struct Playing {
    clip: Arc<Clip>,
    t: f32,
    speed: f32,
    w: f32,
    fade: f32,
    out: bool,
    hold: bool,
}
#[derive(Clone, Copy, Debug, Default)]
struct Step {
    pos: Vec3,
    yaw: f32,
    from: Vec3,
    from_yaw: f32,
    /// 0..1 während eines Schritts, sonst ≥ 1
    t: f32,
    lift: f32,
}
#[derive(Clone, Debug, Default)]
struct SheetSim {
    /// Lage des Elternknochens im letzten Bild
    at: (Quat, Vec3),
    p: Vec<Vec3>,
    old: Vec<Vec3>,
}
/// Eine Bewegung der Füße, für Schritte, Spuren und Geräusche.
#[derive(Clone, Copy, Debug)]
pub struct Footfall {
    pub pos: Vec3,
    pub yaw: f32,
    pub right: bool,
    pub force: f32,
}
#[derive(Clone, Debug)]
pub struct Input {
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    /// Geschwindigkeit in der Welt
    pub vel: Vec3,
    pub look: Option<Vec3>,
    pub wind: Vec3,
    /// Wie stark das Gelände die Füße kippt
    pub airborne: bool,
    /// Abstand der linken Hand von der rechten an der Waffe, Meter
    pub second: f32,
}
/// Linie, der ein freier Körper folgt, und was Skripte dazu drehen
#[derive(Default)]
pub struct Line {
    pub at: Vec<Vec3>,
    pub up: Vec<Vec3>,
    pub turn: BTreeMap<usize, Quat>,
}
pub struct Animator {
    pub line: Line,
    pub rig: Arc<Rig>,
    pub base: Arc<Clip>,
    old_base: Option<(Arc<Clip>, f32)>,
    layers: Vec<Playing>,
    pub phase: f32,
    walk: f32,
    gait: Vec3,
    feet: [Step; 2],
    sheets: Vec<SheetSim>,
    look: Vec3,
    lean: Vec3,
    last_vel: Vec3,
    hurt: Vec3,
    hurt_v: Vec3,
    time: f32,
    fresh: bool,
    /// War im letzten Bild in der Luft
    air: bool,
    moved: Vec3,
    /// Ergebnis: Knochen in der Welt
    pub global: Vec<(Quat, Vec3)>,
    pub skin: Vec<[[f32; 4]; 3]>,
    pub weapon: [Mat4; 2],
    pub falls: Vec<Footfall>,
    pub fired: Vec<EventDesc>,
    pub finished: Option<String>,
}

fn basis(d: Vec3, side: Vec3) -> Mat3 {
    let d = d.normalize_or(Vec3::Y);
    let s = (side - d * side.dot(d)).normalize_or_else(|| d.any_orthonormal_vector());
    Mat3::from_cols(d, s, d.cross(s))
}
trait OrElse {
    fn normalize_or_else(self, f: impl FnOnce() -> Vec3) -> Vec3;
}
impl OrElse for Vec3 {
    fn normalize_or_else(self, f: impl FnOnce() -> Vec3) -> Vec3 {
        self.try_normalize().unwrap_or_else(f)
    }
}
/// Zwei Knochen auf ein Ziel ausrichten. `pole` zeigt, wohin das Gelenk knickt.
fn two_bone(a: Vec3, target: Vec3, la: f32, lb: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = target - a;
    let full = la + lb;
    // Kurz vor ganz gestreckt weich abbremsen, sonst springt das Knie
    let raw = d.length().max(1e-4);
    let soft = full * 0.96;
    let l = if raw > soft { soft + (full - soft) * (1.0 - (-(raw - soft) / (full - soft)).exp()) } else { raw }
        .max((la - lb).abs() + 1e-3);
    let dir = d / raw;
    let x = (la * la - lb * lb + l * l) / (2.0 * l);
    let h = (la * la - x * x).max(0.0).sqrt();
    let p = (pole - dir * pole.dot(dir)).normalize_or_else(|| dir.any_orthonormal_vector());
    (a + dir * x + p * h, a + dir * l)
}
fn wrap(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}
fn damp(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

impl Clip {
    /// Für Körper ohne Animationsdatei
    pub fn empty() -> Self {
        Self {
            name: String::new(),
            looped: true,
            upper: false,
            len: 1.0,
            keys: vec![Key { t: 0.0, ease: 0, pose: Pose::default(), mv: Vec3::ZERO }],
            events: vec![],
        }
    }
}
/// Punkt, Richtung und Oben an der Stelle `s` (Meter) eines Linienzugs, vorne und hinten gerade verlängert
fn along(line: &Line, len: &[f32], s: f32) -> (Vec3, Vec3) {
    let n = line.at.len();
    let k = len.partition_point(|l| *l <= s).clamp(1, n - 1);
    let t = (s - len[k - 1]) / (len[k] - len[k - 1]).max(1e-5);
    let up = if line.up.len() == n { line.up[k - 1].lerp(line.up[k], t.clamp(0.0, 1.0)) } else { Vec3::Y };
    (line.at[k - 1] + (line.at[k] - line.at[k - 1]) * t, up)
}
impl Animator {
    /// Freier Körper: Wirbelsäule auf die Linie legen, Rest hängt daran, Haare wehen nach.
    pub fn solve_free(&mut self, i: &Input, dt: f32) {
        let rig = self.rig.clone();
        let Some(f) = &rig.free else { return };
        let sc = i.scale;
        let ry = Quat::from_rotation_y(i.yaw.to_radians());
        let first = f.body[0];
        let mut set = vec![false; rig.bind.len()];
        if self.line.at.len() > 1 {
            let mut len = vec![0.0];
            for w in self.line.at.windows(2) {
                len.push(len.last().unwrap() + w[0].distance(w[1]));
            }
            let mut rest = vec![0.0];
            for w in f.body.windows(2) {
                rest.push(rest.last().unwrap() + rig.bind[w[0]].distance(rig.bind[w[1]]) * sc);
            }
            let step = rest.last().unwrap() / (f.body.len() - 1) as f32;
            for (k, &b) in f.body.iter().enumerate() {
                let (p, up) = along(&self.line, &len, rest[k]);
                let d =
                    along(&self.line, &len, rest[k] + step * 0.6).0 - along(&self.line, &len, rest[k] - step * 0.6).0;
                let d0 = rig.bind[f.body[(k + 1).min(f.body.len() - 1)]] - rig.bind[f.body[k.max(1) - 1]];
                let q = Quat::from_mat3(
                    &(basis(d, d.cross(up).normalize_or(Vec3::X))
                        * basis(d0, d0.cross(Vec3::Y).normalize_or(Vec3::X)).transpose()),
                );
                self.global[b] = (q * self.line.turn.get(&b).copied().unwrap_or(Quat::IDENTITY), p);
                set[b] = true;
            }
        }
        let anchor = set[first].then(|| self.global[first]);
        for b in 0..rig.bind.len() {
            if set[b] {
                continue;
            }
            let (q, t, from) = match (rig.parent[b], anchor) {
                (p, _) if p >= 0 => (self.global[p as usize].0, self.global[p as usize].1, rig.bind[p as usize]),
                (_, Some(a)) => (a.0, a.1, rig.bind[first]),
                _ => (ry, i.pos, Vec3::ZERO),
            };
            self.global[b] =
                (q * self.line.turn.get(&b).copied().unwrap_or(Quat::IDENTITY), t + q * ((rig.bind[b] - from) * sc));
        }
        // ---- Haare, Barteln, Schwanzfedern: Ketten, die der Luft nachgeben
        self.sheets.resize_with(f.hair.len(), Default::default);
        for (h, (c, sim)) in f.hair.iter().zip(&mut self.sheets).enumerate() {
            let n = c.len() + 1;
            let bind =
                |r: usize| if r < c.len() { rig.bind[c[r]] } else { rig.bind[c[r - 1]] * 2.0 - rig.bind[c[r - 2]] };
            let (pq, pp) = self.global[c[0]];
            let goal = |r: usize| pp + pq * ((bind(r) - bind(0)) * sc);
            if sim.p.len() != n || self.fresh {
                sim.p = (0..n).map(goal).collect();
                sim.old = sim.p.clone();
            }
            let sub = 3;
            let dh = dt / sub as f32;
            for k in 0..sub {
                sim.p[0] = sim.p[0].lerp(pp, 1.0 / (sub - k) as f32);
                sim.old[0] = sim.p[0];
                for r in 1..n {
                    let x = r as f32 / (n - 1) as f32;
                    let v = (sim.p[r] - sim.old[r]) * (1.0 - 3.0 * dh);
                    let w = self.time * 2.6 - r as f32 * 0.85 + h as f32 * 1.9;
                    let wave = pq * Vec3::new(w.sin(), (w * 0.8 + 1.0).cos() * 0.7, 0.0) * (3.2 * x * sc);
                    let hold = (goal(r) - sim.p[r]) * (26.0 * (1.0 - x) * (1.0 - x) + 1.6);
                    let next = sim.p[r] + v + (hold + wave + i.wind * 0.8 - Vec3::Y * 1.2) * dh * dh;
                    sim.old[r] = sim.p[r];
                    sim.p[r] = next;
                }
                for _ in 0..3 {
                    for r in 1..n {
                        let d = sim.p[r] - sim.p[r - 1];
                        let e = d * (1.0 - bind(r).distance(bind(r - 1)) * sc / d.length().max(1e-5));
                        if r == 1 {
                            sim.p[r] -= e;
                        } else {
                            sim.p[r - 1] += e * 0.35;
                            sim.p[r] -= e * 0.65;
                        }
                    }
                }
            }
            let mut q = pq;
            for r in 0..c.len() {
                let (d, d0) = (sim.p[r + 1] - sim.p[r], q * (bind(r + 1) - bind(r)));
                q = Quat::from_rotation_arc(d0.normalize_or(Vec3::Z), d.normalize_or(Vec3::Z)) * q;
                self.global[c[r]] = (q.normalize(), sim.p[r]);
            }
        }
        self.fresh = false;
        self.write_skin(sc);
    }
    fn write_skin(&mut self, scale: f32) {
        let rig = self.rig.clone();
        for b in 0..rig.bind.len() {
            let (q, p) = self.global[b];
            // Duale Quaternion: Drehung, Verschiebung, Größe
            let t = p - q * (rig.bind[b] * scale);
            let d = Quat::from_xyzw(t.x, t.y, t.z, 0.0) * q;
            self.skin[b] = [q.into(), [d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5], [scale, 0.0, 0.0, 0.0]];
        }
    }
    pub fn new(rig: Arc<Rig>, base: Arc<Clip>) -> Self {
        let n = rig.bind.len();
        Self {
            line: Line::default(),
            sheets: vec![SheetSim::default(); rig.sheets.len()],
            rig,
            base,
            old_base: None,
            layers: vec![],
            phase: 0.0,
            walk: 0.0,
            gait: Vec3::ZERO,
            feet: Default::default(),
            look: Vec3::ZERO,
            lean: Vec3::ZERO,
            last_vel: Vec3::ZERO,
            hurt: Vec3::ZERO,
            hurt_v: Vec3::ZERO,
            time: 0.0,
            fresh: true,
            air: false,
            moved: Vec3::ZERO,
            global: vec![(Quat::IDENTITY, Vec3::ZERO); n],
            skin: vec![[[0.0; 4]; 3]; n],
            weapon: [Mat4::IDENTITY; 2],
            falls: vec![],
            fired: vec![],
            finished: None,
        }
    }
    pub fn play(&mut self, clip: Arc<Clip>, fade: f32, speed: f32, start: f32, hold: bool) {
        for l in &mut self.layers {
            l.out = true;
            l.fade = fade.max(0.01);
        }
        self.moved = clip.sample(start).1;
        self.layers.push(Playing {
            clip,
            t: start,
            speed,
            w: if fade <= 0.0 { 1.0 } else { 0.0 },
            fade: fade.max(0.01),
            out: false,
            hold,
        });
        self.finished = None;
    }
    pub fn stop(&mut self, fade: f32) {
        for l in &mut self.layers {
            l.out = true;
            l.fade = fade.max(0.01);
        }
    }
    pub fn current(&self) -> Option<(&str, f32, f32)> {
        self.layers.last().filter(|l| !l.out).map(|l| (l.clip.name.as_str(), l.t, l.clip.len))
    }
    /// Tempo der aktuellen Animation, ohne eine 1
    pub fn speed(&self) -> f32 {
        self.layers.last().filter(|l| !l.out).map_or(1.0, |l| l.speed)
    }
    pub fn set_speed(&mut self, s: f32) {
        if let Some(l) = self.layers.last_mut() {
            l.speed = s;
        }
    }
    /// Treffer: Oberkörper federt in Schlagrichtung (Welt) weg.
    pub fn flinch(&mut self, dir: Vec3) {
        self.hurt_v += dir;
    }
    /// Grundhaltung wechseln, weich überblendet.
    pub fn set_base(&mut self, c: Arc<Clip>) {
        if c.name != self.base.name {
            self.old_base = Some((std::mem::replace(&mut self.base, c), 1.0));
        }
    }
    pub fn is_fresh(&self) -> bool {
        self.fresh
    }
    /// Nach einem Ortswechsel: Füße und Stoff neu ansetzen.
    pub fn reset(&mut self) {
        self.fresh = true;
    }
    /// Zeit voranbringen. Gibt den Weg zurück, den die Animation in diesem Schritt vorgibt (Figurachsen).
    pub fn advance(&mut self, dt: f32) -> Vec3 {
        self.fired.clear();
        self.time += dt;
        let mut root = Vec3::ZERO;
        let n = self.layers.len();
        for (i, l) in self.layers.iter_mut().enumerate() {
            let old = l.t;
            l.t += dt * l.speed;
            l.w = (l.w + if l.out { -dt } else { dt } / l.fade).clamp(0.0, 1.0);
            if i + 1 != n || l.out {
                continue;
            }
            if l.clip.looped {
                if l.t >= l.clip.len {
                    l.t -= l.clip.len;
                    self.fired.extend(l.clip.events.iter().filter(|e| e.t >= old || e.t < l.t).cloned());
                } else {
                    self.fired.extend(l.clip.events.iter().filter(|e| e.t >= old && e.t < l.t).cloned());
                }
            } else {
                self.fired.extend(l.clip.events.iter().filter(|e| e.t >= old && e.t < l.t).cloned());
                let m = l.clip.sample(l.t).1;
                root = m - self.moved;
                self.moved = m;
                if l.t >= l.clip.len && !l.hold {
                    self.finished = Some(l.clip.name.clone());
                    l.out = true;
                    l.fade = 0.22;
                }
            }
        }
        self.layers.retain(|l| l.w > 0.0 || !l.out);
        root
    }

    /// Pose berechnen. `ground(x, z)` liefert Höhe und Normale des Bodens.
    pub fn solve(&mut self, i: &Input, dt: f32, ground: &dyn Fn(f32, f32) -> (f32, Vec3)) {
        self.falls.clear();
        let rig = self.rig.clone();
        let u = rig.unit() * i.scale;
        let ry = Quat::from_rotation_y(i.yaw.to_radians());
        let root = |v: Vec3| i.pos + ry * v;
        let lv = ry.inverse() * i.vel;
        let speed = Vec3::new(lv.x, 0.0, lv.z).length();

        // ---- Grundhaltung mit Atmung, darüber die Ebenen
        let mut pose = self.base.sample(self.time).0;
        if let Some((b, w)) = &mut self.old_base {
            *w -= dt * 3.5;
            pose = pose.lerp(&b.sample(self.time).0, (*w * *w * (3.0 - 2.0 * *w)).clamp(0.0, 1.0));
            if *w <= 0.0 {
                self.old_base = None;
            }
        }
        let br = (self.time * 1.55).sin();
        let mut act = 0.0f32;
        let mut full = 0.0f32;
        for l in &self.layers {
            let w = l.w * l.w * (3.0 - 2.0 * l.w);
            let p = l.clip.sample(l.t).0;
            pose = pose.lerp2(&p, if l.clip.upper { 0.0 } else { w }, w);
            act = act.max(w);
            if !l.clip.upper {
                full = full.max(w);
            }
        }
        let calm = 1.0 - act * 0.7;
        pose.chest = pose.chest * quat_deg([0.0, br * 1.3 * calm, 0.0]);
        pose.hand[0].y += br * 0.006 * calm;
        pose.hand[1].y += br * 0.006 * calm;

        // ---- Gang: Schrittlänge aus der Geschwindigkeit, dadurch rutschen die Füße nicht
        let sp = speed / u;
        self.walk +=
            ((if sp > 0.25 && !i.airborne { 1.0 } else { 0.0 }) * (1.0 - full) - self.walk).clamp(-dt * 6.0, dt * 6.0);
        self.gait = self.gait.lerp(lv / u, damp(12.0, dt));
        let g = self.gait;
        let gs = g.length().max(0.01);
        let run = ((gs - 2.4) / 2.2).clamp(0.0, 1.0);
        let cycle = mix(1.12 / (0.55 + 0.32 * gs).max(0.6), 0.70 / (0.72 + 0.055 * gs), run);
        let duty = mix(0.62, 0.36, run);
        let w = self.walk;
        let old_phase = self.phase;
        if w > 0.0 {
            self.phase = (self.phase + dt / cycle).fract();
        }
        let dir = g / gs;
        let ph = self.phase * std::f32::consts::TAU;
        if w > 0.0 {
            let up = 1.0 - act;
            let fw = -dir.z;
            // Auf und ab, Gewicht über dem Standbein, Gegendrehung von Hüfte und Brust
            pose.hips.y += w
                * (mix(-0.030, -0.075, run)
                    + mix(0.018, 0.038, run) * -(2.0 * ph).cos() * if run > 0.5 { -1.0 } else { 1.0 });
            pose.hips.x += w * mix(0.022, 0.008, run) * ph.sin();
            let sw = w * mix(6.0, 10.0, run) * ph.cos();
            pose.hips_r = pose.hips_r * quat_deg([sw * fw, 0.0, w * 2.0 * ph.sin()]);
            pose.spine = quat_deg([-sw * fw * 1.2, 0.0, 0.0]) * pose.spine;
            pose.chest = quat_deg([-sw * fw * 0.8 * up, 0.0, 0.0]) * pose.chest;
            let tilt = mix(2.0, 13.0, run) * w;
            pose.hips_r = quat_deg([0.0, -tilt * fw, -tilt * 0.6 * dir.x]) * pose.hips_r;
            for (k, s) in [(0, 1.0f32), (1, -1.0)] {
                let a = ph.cos() * s * w * up * if k == 0 { 1.0 - pose.two } else { 0.35 + 0.65 * (1.0 - pose.two) };
                pose.hand[k].z += a * mix(0.10, 0.24, run) * fw;
                pose.hand[k].y += w * up * (mix(0.01, 0.10, run) - a.abs() * 0.03);
            }
        }
        // Beschleunigung neigt den Körper, Bremsen richtet ihn auf
        let acc = (i.vel - self.last_vel) / dt.max(1e-3);
        self.last_vel = i.vel;
        self.lean = self.lean.lerp((ry.inverse() * acc / u).clamp_length_max(22.0), damp(7.0, dt));
        pose.hips_r = quat_deg([0.0, self.lean.z * 0.55, -self.lean.x * 0.55]) * pose.hips_r;
        // Treffer federn aus
        self.hurt_v += (-self.hurt * 190.0 - self.hurt_v * 17.0) * dt;
        self.hurt += self.hurt_v * dt;
        let h = ry.inverse() * self.hurt;
        pose.spine = quat_deg([h.x * 40.0, h.z * 60.0, -h.x * 50.0]) * pose.spine;
        pose.head = quat_deg([0.0, h.z * -50.0, h.x * 30.0]) * pose.head;

        // ---- Rumpf
        let g_ = &mut self.global;
        let off = |c: usize, p: usize| (rig.bind[c] - rig.bind[p]) * i.scale;
        let [hi, si, ci, ni, he] = rig.spine;
        let slope: f32;
        {
            // Hüfte sinkt so weit, dass der tiefere Fuß den Boden erreicht
            let (yl, yr) = (
                ground(root(pose.foot[0] * u).x, root(pose.foot[0] * u).z).0,
                ground(root(pose.foot[1] * u).x, root(pose.foot[1] * u).z).0,
            );
            slope = if i.airborne { 0.0 } else { (yl.min(yr) - i.pos.y).clamp(-0.45 * u, 0.0) };
        }
        let rh = ry * pose.hips_r;
        let ph_ = root(Vec3::new(0.0, rig.bind[hi].y * i.scale, 0.0) + pose.hips * u) + Vec3::Y * slope;
        g_[hi] = (rh, ph_);
        let rs = rh * pose.spine;
        g_[si] = (rs, ph_ + rh * off(si, hi));
        let rc = rs * pose.chest;
        g_[ci] = (rc, g_[si].1 + rs * off(ci, si));
        // Blick: Kopf dreht mit Grenzen, Hals übernimmt die Hälfte
        let want = i.look.map_or(Vec3::ZERO, |t| {
            let eye = g_[ci].1 + rc * off(he, ci);
            let d = rc.inverse() * (t - eye);
            Vec3::new(
                (-d.x).atan2(-d.z).to_degrees().clamp(-52.0, 52.0),
                d.y.atan2(Vec3::new(d.x, 0.0, d.z).length()).to_degrees().clamp(-35.0, 34.0),
                0.0,
            ) * if d.z > 0.4 * d.length() { 0.0 } else { 1.0 }
        });
        self.look = self.look.lerp(want, damp(7.0, dt));
        let lk = quat_deg([self.look.x * 0.5, self.look.y * 0.5, 0.0]);
        // Kopf hält sich gegen Oberkörperdrehung gerade
        let level = if i.look.is_none() { (rc.inverse() * ry).slerp(Quat::IDENTITY, 0.45) } else { Quat::IDENTITY };
        g_[ni] = (
            rc * level.slerp(Quat::IDENTITY, 0.5) * lk * pose.head.slerp(Quat::IDENTITY, 0.5),
            g_[ci].1 + rc * off(ni, ci),
        );
        g_[he] = (rc * level * lk * lk * pose.head, g_[ni].1 + g_[ni].0 * off(he, ni));

        // ---- Arme
        let mid_bind = (rig.bind[rig.arm[0].a] + rig.bind[rig.arm[1].a]) * 0.5;
        let mid = g_[ci].1 + rc * ((mid_bind - rig.bind[ci]) * i.scale);
        let mut hand_pos = [Vec3::ZERO; 2];
        let mut blade = [Vec3::ZERO; 2];
        for k in [1usize, 0] {
            let l = &rig.arm[k];
            let s = if k == 0 { -1.0 } else { 1.0 };
            let mut t = mid + ry * (pose.hand[k] * u);
            blade[k] = ry * pose.blade[k];
            if k == 0 && pose.two > 0.0 {
                // Zweite Hand sitzt hinter der ersten am Griff
                t = t.lerp(hand_pos[1] - blade[1] * i.second * u, pose.two);
                blade[0] = slerp_dir(blade[0], blade[1], pose.two);
            }
            // Schlüsselbein folgt der Hand ein Stück
            let cl = rig.clav[k];
            let base = g_[ci].1 + rc * off(cl, ci);
            let rest = rc * off(l.a, cl);
            let reach = (t - base).normalize_or(Vec3::Y);
            let rcl = Quat::from_rotation_arc(
                rest.normalize(),
                rest.normalize().lerp(reach, 0.16 + 0.14 * reach.y.max(0.0)).normalize(),
            ) * rc;
            g_[cl] = (rcl, base);
            let sh = base + rcl * off(l.a, cl);
            let e = (pose.elbow[k] * s).to_radians();
            let pole = ry * Quat::from_axis_angle(FWD, -e) * Vec3::new(s * 0.45, -0.75, 0.55);
            let (la, lb) = (l.la * i.scale, l.lb * i.scale);
            let (el, wr) = two_bone(sh, t, la, lb, pole);
            let d0 = rig.bind[l.b] - rig.bind[l.a];
            let d1 = rig.bind[l.c] - rig.bind[l.b];
            // Gelenkachse in Ruhe: Unterarm klappt nach vorne
            let hinge0 = d0.cross(FWD).normalize();
            let hinge = (el - sh).cross(wr - el).normalize_or_else(|| (el - sh).cross(-pole).normalize());
            let ra = Quat::from_mat3(&(basis(el - sh, hinge) * basis(d0, hinge0).transpose()));
            let rf = Quat::from_mat3(&(basis(wr - el, hinge) * basis(d1, hinge0).transpose()));
            // Hand: Stab liegt quer in der Faust, Fingerknöchel in Verlängerung des Unterarms
            let f = (wr - el).normalize_or(Vec3::NEG_Y);
            let rod = Quat::from_axis_angle(f, pose.roll[k].to_radians()) * blade[k];
            let rhand = Quat::from_mat3(&(basis(rod, f) * basis(FWD, d1).transpose()));
            // Unterarm dreht sich zur Hälfte mit
            let tw = rf.inverse() * rhand;
            let axis = d1.normalize();
            let ang = 2.0 * Vec3::new(tw.x, tw.y, tw.z).dot(axis).atan2(tw.w);
            let ang = if ang > std::f32::consts::PI {
                ang - std::f32::consts::TAU
            } else if ang < -std::f32::consts::PI {
                ang + std::f32::consts::TAU
            } else {
                ang
            };
            let rf2 = rf * Quat::from_axis_angle(axis, ang.clamp(-1.9, 1.9) * 0.5);
            g_[l.a] = (ra, sh);
            g_[l.b] = (rf2, el);
            g_[l.c] = (rhand, wr);
            if let Some(fi) = l.end {
                let curl = Quat::from_axis_angle(FWD, s * (pose.grip[k] - 0.35) * 1.2);
                g_[fi] = (rhand * curl, wr + rhand * off(fi, l.c));
            }
            // Griffmitte liegt in der Handfläche
            let palm = wr + rhand * (d1.normalize() * 0.085 * u + Vec3::new(-s * 0.018 * u, 0.0, 0.0));
            hand_pos[k] = wr;
            let x = rod.normalize();
            let z = (f - x * f.dot(x)).normalize_or_else(|| x.any_orthonormal_vector());
            self.weapon[k] = Mat4::from_cols(x.extend(0.0), z.cross(x).extend(0.0), z.extend(0.0), palm.extend(1.0));
        }

        // ---- Beine
        let stride = gs * cycle * duty;
        for k in 0..2 {
            let l = &rig.leg[k];
            let s = if k == 0 { -1.0 } else { 1.0 };
            let stance = pose.foot[k];
            let foot_u = Vec3::new(stance.x, 0.0, stance.z);
            // Gang
            let p = (self.phase + if k == 0 { 0.0 } else { 0.5 }).fract();
            let mut lift = 0.0;
            let pitch;
            let along = if p < duty {
                let q = p / duty;
                pitch = mix(18.0, 0.0, (q * 5.0).min(1.0)) - ((q - 0.62) / 0.38).max(0.0).powi(2) * 44.0;
                0.5 - q
            } else {
                let q = (p - duty) / (1.0 - duty);
                let c = q * q * (3.0 - 2.0 * q);
                lift =
                    (q * std::f32::consts::PI).sin().powf(0.8) * mix(0.085, 0.24, run) * (1.0 + 0.6 * (1.0 - q) * run);
                pitch = mix(-44.0, 18.0, c) - run * 24.0 * (q * std::f32::consts::PI).sin();
                c - 0.5
            };
            let fwd_pitch = pitch * (-dir.z).max(0.2);
            let gait_l =
                Vec3::new(mix(foot_u.x, s * mix(0.085, 0.05, run), 0.7), 0.0, foot_u.z * 0.3) + dir * along * stride;
            let gait_w = root(gait_l * u);
            // Stand: Fuß bleibt am Boden, bis er zu weit weg ist, dann macht er einen Schritt
            let want = root(foot_u * u);
            let want_yaw = i.yaw + pose.foot_yaw[k];
            let st = &mut self.feet[k];
            let landed = self.air && !i.airborne;
            if landed {
                self.falls.push(Footfall { pos: want, yaw: want_yaw, right: k == 1, force: 1.0 });
            }
            if self.fresh || landed || i.airborne || pose.exact > 0.5 {
                *st = Step { pos: want, yaw: want_yaw, from: want, from_yaw: want_yaw, t: 1.0, lift: 0.0 };
            }
            if st.t < 1.0 {
                let len = 0.20 + 0.05 * u;
                st.t = (st.t + dt / len).min(1.0);
                let q = st.t * st.t * (3.0 - 2.0 * st.t);
                st.pos = st.from.lerp(want, q);
                st.yaw = st.from_yaw + wrap(want_yaw - st.from_yaw) * q;
                st.lift = (st.t * std::f32::consts::PI).sin() * (0.05 + 0.18 * st.from.distance(want) / u).min(0.16);
                if st.t >= 1.0 && w < 0.5 {
                    self.falls.push(Footfall { pos: st.pos, yaw: st.yaw, right: k == 1, force: 0.6 });
                }
            }
            if w > 0.01 {
                // Beim Laufen führt der Gang, der Stand läuft unsichtbar mit
                if w > 0.6 {
                    *st = Step { pos: gait_w, yaw: want_yaw, from: gait_w, from_yaw: want_yaw, t: 1.0, lift: 0.0 };
                    let q = (old_phase + if k == 0 { 0.0 } else { 0.5 }).fract();
                    if q > p {
                        self.falls.push(Footfall { pos: gait_w, yaw: want_yaw, right: k == 1, force: 0.6 + 0.5 * run });
                    }
                }
            } else if st.t >= 1.0 {
                let far = Vec3::new(st.pos.x - want.x, 0.0, st.pos.z - want.z).length() / u;
                let other_busy = false;
                if (far > 0.17 || wrap(st.yaw - want_yaw).abs() > 38.0) && !other_busy {
                    (st.from, st.from_yaw, st.t) = (st.pos, st.yaw, 0.0);
                }
            }
            let st = self.feet[k];
            let mut pos = st.pos.lerp(gait_w, w);
            let yaw = st.yaw + wrap(want_yaw - st.yaw) * w;
            let (gy, gn) = ground(pos.x, pos.z);
            pos.y = if i.airborne { i.pos.y } else { gy } + (mix(st.lift, lift, w) + stance.y) * u;
            let up = if i.airborne || lift * w > 0.02 { 0.35 } else { 1.0 };
            let gn = Vec3::Y.lerp(gn, up).normalize();
            let heel = mix(-st.lift * 160.0, fwd_pitch, w);
            // Um den Ballen kippen: beim Abrollen hebt sich die Ferse
            let ry2 = Quat::from_rotation_arc(Vec3::Y, gn) * Quat::from_rotation_y(yaw.to_radians());
            let rf = ry2 * Quat::from_rotation_x(heel.to_radians());
            let a_off = Vec3::new(0.0, rig.ankle * i.scale, 0.0);
            let pivot = Vec3::new(0.0, 0.0, if heel < 0.0 { -0.13 } else { 0.05 } * u);
            let ankle = pos + ry2 * (pivot + Quat::from_rotation_x(heel.to_radians()) * (a_off - pivot));
            let hip = ph_ + rh * off(l.a, hi);
            let out = (pose.knee[k] * s).to_radians();
            let pole = (ry2 * Quat::from_rotation_y(-out) * Vec3::new(0.0, 0.25, -1.0)).lerp(rh * FWD, 0.35);
            let (kn, an) = two_bone(hip, ankle, l.la * i.scale, l.lb * i.scale, pole);
            let d0 = rig.bind[l.b] - rig.bind[l.a];
            let d1 = rig.bind[l.c] - rig.bind[l.b];
            let hinge0 = d0.cross(FWD).normalize();
            let side = (kn - hip).cross(pole).normalize_or_else(|| rh * Vec3::X);
            self.global[l.a] = (Quat::from_mat3(&(basis(kn - hip, side) * basis(d0, hinge0).transpose())), hip);
            self.global[l.b] = (Quat::from_mat3(&(basis(an - kn, side) * basis(d1, hinge0).transpose())), kn);
            self.global[l.c] = (rf, an);
            if let Some(t) = rig.toe[k] {
                let bend = if heel < 0.0 { Quat::from_rotation_x((-heel * 0.75).to_radians()) } else { Quat::IDENTITY };
                self.global[t] = (rf * bend, an + rf * ((rig.bind[t] - rig.bind[l.c]) * i.scale));
            }
        }

        self.cloth(i, dt, ground);
        self.fresh = false;
        self.air = i.airborne;

        // ---- Übrige Knochen hängen an ihren Eltern
        for b in 0..rig.bind.len() {
            let known = b == hi
                || b == si
                || b == ci
                || b == ni
                || b == he
                || rig.clav.contains(&b)
                || rig.arm.iter().chain(&rig.leg).any(|l| [Some(l.a), Some(l.b), Some(l.c), l.end].contains(&Some(b)))
                || rig.toe.contains(&Some(b))
                || rig.sheets.iter().any(|s| s.bones.contains(&b));
            if known {
                continue;
            }
            self.global[b] = if rig.parent[b] < 0 {
                (ry, i.pos + ry * (rig.bind[b] * i.scale))
            } else {
                let p = rig.parent[b] as usize;
                let (q, t) = self.global[p];
                (q, t + q * ((rig.bind[b] - rig.bind[p]) * i.scale))
            };
        }
        self.write_skin(i.scale);
    }

    /// Umhang und Röcke als Punktnetz mit Kollision am Körper.
    fn cloth(&mut self, i: &Input, dt: f32, ground: &dyn Fn(f32, f32) -> (f32, Vec3)) {
        let rig = self.rig.clone();
        let sc = i.scale;
        let u = rig.unit() * sc;
        let g = &self.global;
        // Körper als Kapseln: (a, b, Radius)
        let mut caps: Vec<(Vec3, Vec3, f32)> = vec![];
        let [hi, _, ci, ni, _] = rig.spine;
        caps.push((g[hi].1 - g[hi].0 * Vec3::Y * 0.04 * u, g[ci].1, 0.165 * u));
        caps.push((g[ci].1, g[ni].1, 0.17 * u));
        for l in rig.leg.iter() {
            caps.push((g[l.a].1, g[l.b].1, 0.105 * u));
            caps.push((g[l.b].1, g[l.c].1, 0.075 * u));
        }
        for l in rig.arm.iter() {
            caps.push((g[l.a].1, g[l.b].1, 0.075 * u));
        }
        for (s, sim) in rig.sheets.iter().zip(&mut self.sheets) {
            let (rows, cols) = (s.rows + 1, s.cols);
            let (pq, pp) = self.global[s.parent];
            let rest = |c: usize, r: usize| -> Vec3 {
                if r < s.rows {
                    rig.bind[s.bones[c * s.rows + r]]
                } else {
                    let a = rig.bind[s.bones[c * s.rows + r - 1]];
                    a + (a - rig.bind[s.bones[c * s.rows + r - 2]])
                }
            };
            let at = |c: usize, r: usize| pp + pq * ((rest(c, r) - rig.bind[s.parent]) * sc);
            if sim.p.is_empty() || self.fresh {
                sim.p = (0..cols * rows).map(|k| at(k / rows, k % rows)).collect();
                sim.old = sim.p.clone();
            } else {
                // Der größte Teil der Körperbewegung nimmt den Stoff mit, nur der Rest wird Schwung.
                // Ohne das schlägt der Umhang bei jedem Ausfallschritt über den Kopf.
                let turn = Quat::IDENTITY.slerp(pq * sim.at.0.inverse(), 0.7);
                let shift = (pp - sim.at.1) * 0.72;
                for q in sim.p.iter_mut().chain(&mut sim.old) {
                    *q = sim.at.1 + turn * (*q - sim.at.1) + shift;
                }
            }
            sim.at = (pq, pp);
            // So weit darf ein Punkt von seiner Ruhelage weg, gemessen an der Stofflänge bis dorthin
            let reach: Vec<f32> = (0..cols * rows)
                .map(|k| rest(k / rows, k % rows).distance(rest(k / rows, 0)) * sc * if s.closed { 0.75 } else { 0.85 })
                .collect();
            let sub = 3;
            let h = dt / sub as f32;
            for k in 0..sub {
                for c in 0..cols {
                    for r in 0..rows {
                        let id = c * rows + r;
                        if r == 0 {
                            let t = at(c, 0);
                            sim.p[id] = sim.p[id].lerp(t, 1.0 / (sub - k) as f32);
                            sim.old[id] = sim.p[id];
                            continue;
                        }
                        let v = ((sim.p[id] - sim.old[id]) * (1.0 - 2.2 * h)).clamp_length_max(0.35 * u);
                        let gust = i.wind
                            * (0.55 + 0.45 * (self.time * 2.3 + c as f32 * 0.7 + r as f32 * 0.5).sin())
                            * (r as f32 / rows as f32);
                        // Luftwiderstand: Stoff bleibt hinter der Bewegung zurück
                        let a = Vec3::new(0.0, -9.8, 0.0) + (gust - v / h.max(1e-4)) * 1.35;
                        let n = sim.p[id] + v + a * h * h;
                        sim.old[id] = sim.p[id];
                        sim.p[id] = n;
                    }
                }
                for _ in 0..4 {
                    for c in 0..cols {
                        for r in 1..rows {
                            let (a, b) = (c * rows + r - 1, c * rows + r);
                            let l = rest(c, r - 1).distance(rest(c, r)) * sc;
                            let d = sim.p[b] - sim.p[a];
                            let e = d * (1.0 - l / d.length().max(1e-5));
                            if r == 1 {
                                sim.p[b] -= e;
                            } else {
                                sim.p[a] += e * 0.4;
                                sim.p[b] -= e * 0.6;
                            }
                        }
                    }
                    let links = if s.closed { cols } else { cols - 1 };
                    for c in 0..links {
                        for r in 1..rows {
                            let (a, b) = (c * rows + r, ((c + 1) % cols) * rows + r);
                            let l = rest(c, r).distance(rest((c + 1) % cols, r)) * sc;
                            let d = sim.p[b] - sim.p[a];
                            let len = d.length().max(1e-5);
                            // Zusammenschieben ist erlaubt (Falten), Dehnen nicht
                            let min = l * 0.55;
                            let want = if len > l {
                                l
                            } else if len < min {
                                min
                            } else {
                                continue;
                            };
                            let e = d * (1.0 - want / len) * 0.5;
                            sim.p[a] += e;
                            sim.p[b] -= e;
                        }
                    }
                    for c in 0..cols {
                        for r in 1..rows {
                            let p = &mut sim.p[c * rows + r];
                            for (a, b, rad) in &caps {
                                let ab = *b - *a;
                                let t = ((*p - *a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                                let q = *a + ab * t;
                                let d = *p - q;
                                let l = d.length();
                                if l < *rad {
                                    *p = q + d * (*rad / l.max(1e-4));
                                }
                            }
                            let t = at(c, r);
                            *p = t + (*p - t).clamp_length_max(reach[c * rows + r]);
                            let gy = ground(p.x, p.z).0 + 0.015 * u;
                            if p.y < gy {
                                p.y = gy;
                            }
                        }
                    }
                }
            }
            for c in 0..cols {
                for r in 0..s.rows {
                    let id = c * rows + r;
                    let d = sim.p[id + 1] - sim.p[id];
                    let (l, m) = if s.closed {
                        ((c + cols - 1) % cols, (c + 1) % cols)
                    } else {
                        (c.saturating_sub(1), (c + 1).min(cols - 1))
                    };
                    let side = sim.p[m * rows + r] - sim.p[l * rows + r];
                    let d0 = rest(c, r + 1) - rest(c, r);
                    let side0 = rest(m, r) - rest(l, r);
                    let q = Quat::from_mat3(&(basis(d, side) * basis(d0, side0).transpose()));
                    self.global[s.bones[c * s.rows + r]] = (q, sim.p[id]);
                }
            }
        }
    }
    pub fn bone_pos(&self, n: &str) -> Option<Vec3> {
        self.rig.bone(n).map(|b| self.global[b].1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_bone_reaches_target() {
        for t in [Vec3::new(0.3, -0.2, 0.1), Vec3::new(0.0, -0.45, 0.0), Vec3::new(0.1, 0.3, -0.2)] {
            let (e, w) = two_bone(Vec3::ZERO, t, 0.3, 0.28, Vec3::Z);
            assert!((e.length() - 0.3).abs() < 1e-3 && (w.distance(e) - 0.28).abs() < 1e-3);
            assert!(w.distance(t) < 0.012, "{w} {t}");
        }
        let (_, w) = two_bone(Vec3::ZERO, Vec3::new(3.0, 0.0, 0.0), 0.3, 0.28, Vec3::Z);
        assert!(w.length() <= 0.5801);
    }
    #[test]
    fn clips_inherit_and_report_errors() {
        let s = ClipSet::parse("[a]\nkey=[{t=0.0, two=1.0},{t=1.0, hips=[0,-0.2,0]}]\n[b]\nbase=\"a\"\nkey=[{t=0.5}]\nevent=[{t=0.1,name=\"x\"}]", "t").unwrap();
        assert_eq!(s.0["b"].sample(0.0).0.two, 1.0);
        assert!((s.0["a"].sample(0.5).0.hips.y + 0.1).abs() < 1e-5);
        let e = |t: &str| format!("{:#}", ClipSet::parse(t, "t.toml").err().unwrap());
        assert!(e("[a]\nkey=[{t=1.0},{t=0.5}]").contains("ascend"));
        assert!(e("[a]\nbase=\"z\"\nkey=[{t=0.0}]").contains("a → z"));
        assert!(e("[a]\nkey=[{t=0.0, hnd_r=[0,0,0]}]").contains("hnd_r"));
    }
}
