//! Was an den Dingen hängt: Netze mit ihren Materialien, Lampen, Kameras, Körper. Und was es in Skald anders gibt.
use super::{
    Project,
    nodes::Spots,
    world::World,
    yaml::{Thing, id, number, numbers, on},
};
use crate::{
    gltf::index,
    project::{linear, shapes, short},
};
use glam::{Mat4, Quat, Vec3};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    f32::consts::{FRAC_PI_2, PI},
};

/// Candela je Einheit der Stärke, wie bei Godot
const CANDELA: f32 = 80.0;

impl Project {
    pub fn fill(&mut self, w: &World, s: &Spots) {
        let go = |t: &Thing| w.real(id(&t.j["m_GameObject"]));
        // Netz und Material hängen in Unity getrennt am selben Ding
        let nets: HashMap<i64, &Value> = w.all(33).map(|t| (go(t), &t.j["m_Mesh"])).collect();
        let far = coarse(w);
        for t in w.all(23).chain(w.all(137)) {
            let seen = on(&t.j["m_Enabled"], true) && !far.contains(&t.id);
            if !t.j["part"].is_null() {
                if let Some(n) = s.part(w, t) {
                    self.dressed(n, t, seen);
                }
                continue;
            }
            let Some(node) = s.things.get(&go(t)).filter(|_| seen) else { continue };
            if t.class == 137 && t.j["m_Bones"].as_array().is_some_and(|b| !b.is_empty()) {
                let what = "Figures taken apart in the scene (unpacked) are left out. Import their model by itself";
                self.stage.lose(what, named(w, go(t)));
                continue;
            }
            let net = if t.class == 137 { Some(&t.j["m_Mesh"]) } else { nets.get(&go(t)).copied() };
            let Some((mesh, by)) = net.and_then(|v| self.mesh(v)) else { continue };
            let look = self.wear(t);
            let mesh = self.stage.dress(mesh, look);
            let mut node = *node;
            if !by.abs_diff_eq(Mat4::IDENTITY, 1e-6) {
                let own = self.stage.node(&named(w, go(t)), by);
                self.stage.hang(own, node);
                node = own;
            }
            *self.stage.at(node, "mesh") = mesh.into();
        }
        let physical = |t: &&Thing| ["m_PointlightHDType", "m_EnableSpotReflector"].iter().any(|k| !t.j[*k].is_null());
        let physical: HashSet<i64> = w.all(114).filter(physical).map(go).collect();
        for t in w.all(108).filter(|t| on(&t.j["m_Enabled"], true)) {
            if let Some(n) = s.things.get(&go(t)) {
                self.light(t, *n, &named(w, go(t)), if physical.contains(&go(t)) { 1.0 } else { CANDELA });
            }
        }
        for t in w.all(20).filter(|t| on(&t.j["m_Enabled"], true)) {
            let Some(n) = s.things.get(&go(t)) else { continue };
            if on(&t.j["orthographic"], false) {
                self.stage.lose("Cameras without perspective are left out", named(w, go(t)));
                continue;
            }
            let own = self.ahead(*n, &named(w, go(t)));
            self.stage.camera(own, number(&t.j["field of view"]).unwrap_or(60.0));
        }
        // Wer läuft, stünde sonst als Säule im Weg
        let walks: HashSet<i64> = w.all(143).map(go).collect();
        for class in [65, 135, 136] {
            for t in w.all(class).filter(|t| on(&t.j["m_Enabled"], true) && !walks.contains(&go(t))) {
                if on(&t.j["m_IsTrigger"], false) {
                    let what = "Areas that notice who enters (triggers) are left out. Use parts.trigger, see skald docs \
                                building-blocks";
                    self.stage.lose(what, named(w, go(t)));
                } else if let Some(n) = s.things.get(&go(t)) {
                    self.body(t, *n);
                }
            }
        }
        self.others(w);
    }
    /// Ein Teil eines Modells, dem die Szene andere Materialien gibt oder das sie ausblendet
    fn dressed(&mut self, node: usize, t: &Thing, seen: bool) {
        let mesh = index(self.stage.at(node, "mesh"));
        if !seen {
            *self.stage.at(node, "mesh") = Value::Null;
        } else if let (Some(m), true) = (mesh, t.j["m_Materials"].is_array()) {
            let look = self.wear(t);
            *self.stage.at(node, "mesh") = self.stage.dress(m, look).into();
        }
    }
    fn wear(&mut self, t: &Thing) -> Vec<Option<usize>> {
        let all = t.j["m_Materials"].as_array().map_or(&[][..], |a| a);
        all.iter().map(|v| self.look(v)).collect()
    }
    /// Ein Knoten darunter, der nach −z schaut wie Lampen und Kameras in glTF. In Unity schauen sie nach +z
    fn ahead(&mut self, node: usize, name: &str) -> usize {
        let own = self.stage.node(name, Mat4::from_rotation_y(PI));
        self.stage.hang(own, node);
        own
    }
    fn light(&mut self, t: &Thing, node: usize, name: &str, unit: f32) {
        let power = number(&t.j["m_Intensity"]).unwrap_or(1.0) * unit;
        let kind = match number(&t.j["m_Type"]).unwrap_or(2.0) as i32 {
            0 => "spot",
            1 => "directional",
            2 => "point",
            _ => return self.stage.lose("Lamps with an area are left out. Set a [[light]] with a size there", name),
        };
        if power <= 0.0 {
            return;
        }
        let [r, g, b] = numbers(&t.j["m_Color"], ["r", "g", "b"], [1.0; 3]).map(linear);
        let mut l = json!({"type": kind, "color": [r, g, b], "intensity": power});
        if kind != "directional" {
            l["range"] = json!(number(&t.j["m_Range"]).unwrap_or(10.0));
        }
        if kind == "spot" {
            // Unity nennt den ganzen Winkel
            let half = |k: &str, or: f32| (number(&t.j[k]).unwrap_or(or) * 0.5).clamp(0.5, 89.0).to_radians();
            let wide = half("m_SpotAngle", 30.0);
            let inner = half("m_InnerSpotAngle", 0.0).min(wide * 0.95);
            l["spot"] = json!({"innerConeAngle": inner, "outerConeAngle": wide});
        }
        let own = self.ahead(node, name);
        self.stage.lamp(own, l);
    }
    /// Ein Körper zum Dagegenstoßen. Skald erkennt ihn am Namen
    fn body(&mut self, t: &Thing, node: usize) {
        let n = |k: &str, or: f32| number(&t.j[k]).unwrap_or(or);
        let (shape, turn) = match t.class {
            65 => (shapes::cube(numbers(&t.j["m_Size"], ["x", "y", "z"], [1.0; 3]).into()), Quat::IDENTITY),
            135 => (shapes::ball(n("m_Radius", 0.5), 2.0 * n("m_Radius", 0.5)), Quat::IDENTITY),
            _ => {
                // Entlang x, y oder z
                let turn = match n("m_Direction", 1.0) as i32 {
                    0 => Quat::from_rotation_z(FRAC_PI_2),
                    2 => Quat::from_rotation_x(FRAC_PI_2),
                    _ => Quat::IDENTITY,
                };
                (shapes::capsule(n("m_Radius", 0.5), n("m_Height", 2.0)), turn)
            }
        };
        let [x, y, z] = numbers(&t.j["m_Center"], ["x", "y", "z"], [0.0; 3]);
        let mesh = self.stage.shape("body", &shape, None);
        let at = Mat4::from_rotation_translation(turn, Vec3::new(-x, y, z));
        let own = self.stage.node("Body-colonly", at);
        self.stage.hang(own, node);
        *self.stage.at(own, "mesh") = mesh.into();
        self.bodies.push(node);
    }
    /// Was es in Skald anders gibt
    fn others(&mut self, w: &World) {
        for t in w.all(114) {
            let way = self.way(&t.j["m_Script"]);
            // Was nicht in `Assets` liegt, gehört zu Unity und seinen Paketen
            if let Some(p) = way.filter(|p| p.extension().is_some_and(|e| e == "cs")) {
                self.stage
                    .lose("Scripts are left out. Write what they do in Luau, see skald docs scripting", short(&p));
            }
        }
        for (class, what) in [
            (54, "Things that fall stand still. Give them a mass, see skald docs scene-format"),
            (82, "Sounds are left out. Set them again, see skald docs sound"),
            (95, "Animator Controllers are left out, the animations inside a model come along. See skald docs motion"),
            (111, "Animations made in Unity are left out, those inside a model come along. See skald docs cutscenes"),
            (120, "Lines are left out. Describe them again, see skald docs effects"),
            (198, "Particles are left out. Describe them again, see skald docs effects"),
            (212, "Sprites are left out. For flat games see skald docs 2d"),
            (218, "Terrains are left out. Make the landscape again, see skald docs land"),
            (223, "User interfaces are left out. Write them again, see skald docs ui"),
        ] {
            for t in w.all(class) {
                self.stage.lose(what, named(w, w.real(id(&t.j["m_GameObject"]))));
            }
        }
    }
}
fn named(w: &World, go: i64) -> String {
    let name = w.things.get(&go).and_then(|g| g.j["m_Name"].as_str());
    name.filter(|n| !n.is_empty()).unwrap_or("a thing without a name").into()
}
/// Gröbere Fassungen für die Ferne (LODGroup). Skald macht seine eigenen
fn coarse(w: &World) -> HashSet<i64> {
    let (mut fine, mut far) = (HashSet::new(), HashSet::new());
    for t in w.all(205) {
        for (k, l) in t.j["m_LODs"].as_array().into_iter().flatten().enumerate() {
            let all = l["renderers"].as_array().into_iter().flatten().map(|r| w.real(id(&r["renderer"])));
            if k == 0 { fine.extend(all) } else { far.extend(all) }
        }
    }
    far.retain(|r| !fine.contains(r));
    far
}
