//! Materialien aus Godot als die von glTF. Beide meinen fast dasselbe, nur stehen Rauheit und Metall in Godot meistens
//! in eigenen Bildern, und jedes Bild darf seinen Kanal wählen.
use super::{
    Project,
    file::{File, Of},
    text::{Part, Value},
};
use crate::{gltf::Channel, project::linear};
use serde_json::{Value as Json, json};
use std::rc::Rc;

/// Was unter dem Material steht, mit den Vorgaben von Godot
struct Keys<'a>(&'a Part);
impl Keys<'_> {
    fn number(&self, names: &[&str], or: f32) -> f32 {
        names.iter().find_map(|n| self.0.body.get(*n)?.number()).unwrap_or(or)
    }
    fn on(&self, names: &[&str]) -> bool {
        names.iter().any(|n| self.0.body.get(*n) == Some(&Value::Flag(true)))
    }
    /// Farbe als Lichtmenge, mit Deckkraft
    fn color(&self, name: &str, or: [f32; 4]) -> [f32; 4] {
        let [r, g, b, a] = self.0.body.get(name).and_then(Value::numbers).unwrap_or(or);
        [linear(r), linear(g), linear(b), a.clamp(0.0, 1.0)]
    }
}

impl Project {
    /// Nummer des Materials hinter einem Verweis
    pub fn look(&mut self, f: &Rc<File>, v: &Value) -> Option<usize> {
        let Of { file, part, key } = self.of(f, v)?;
        if let Some(i) = self.looks.get(&key) {
            return *i;
        }
        let p = &file.parts[part];
        let kind = file.kind(part);
        let new = match kind {
            "StandardMaterial3D" | "ORMMaterial3D" | "SpatialMaterial" => {
                let m = self.material(&file, p, kind);
                Some(self.stage.doc.add("materials", m))
            }
            _ => {
                let what = "Materials with a shader of their own arrive grey. Write them again, see skald docs shaders";
                self.stage.lose(what, file.called(part));
                None
            }
        };
        self.looks.insert(key, new);
        new
    }
    fn material(&mut self, f: &Rc<File>, p: &Part, kind: &str) -> Json {
        let k = Keys(p);
        let name = p.body.get("resource_name").and_then(Value::text).filter(|n| !n.is_empty());
        let name = name.map_or_else(|| f.name_of(p), String::from);
        let way = json!({"KHR_texture_transform": {
            "scale": k.0.body.get("uv1_scale").and_then(Value::numbers::<3>).map_or([1.0, 1.0], |v| [v[0], v[1]]),
            "offset": k.0.body.get("uv1_offset").and_then(Value::numbers::<3>).map_or([0.0, 0.0], |v| [v[0], v[1]]),
        }});
        let link = |t: usize| json!({"index": t, "extensions": way});
        if k.on(&["uv1_triplanar"]) {
            let what = "These materials are laid on from three sides (triplanar). Set uv = false in materials.toml";
            self.stage.lose(what, name.clone());
        }
        let mut pbr = json!({"baseColorFactor": k.color("albedo_color", [1.0; 4]),
            "roughnessFactor": k.number(&["roughness"], 1.0), "metallicFactor": k.number(&["metallic"], 0.0)});
        let mut m = json!({"name": name});
        if let Some(t) = self.picture(f, p, "albedo_texture") {
            pbr["baseColorTexture"] = link(self.whole(t));
        }
        // 4 heißt grau: In so einem Bild sind Rot, Grün und Blau gleich, die Deckkraft wäre überall voll
        let channel = |n: &str| Some(k.number(&[n], 0.0) as usize).filter(|c| *c < 4).unwrap_or(0);
        let one = |image: Option<usize>, from: usize| Some(Channel { image: image?, from, by: 1.0, flip: false });
        if kind == "ORMMaterial3D" {
            if let Some(t) = self.picture(f, p, "orm_texture") {
                let t = self.whole(t);
                (pbr["metallicRoughnessTexture"], m["occlusionTexture"]) = (link(t), link(t));
                // Die Zahlen daneben gelten bei dieser Art nicht
                (pbr["roughnessFactor"], pbr["metallicFactor"]) = (json!(1.0), json!(1.0));
            }
        } else {
            let rough = one(self.picture(f, p, "roughness_texture"), channel("roughness_texture_channel"));
            let metal = one(self.picture(f, p, "metallic_texture"), channel("metallic_texture_channel"));
            if rough.is_some() || metal.is_some() {
                pbr["metallicRoughnessTexture"] = link(self.stage.doc.add_mix([None, rough, metal]));
            }
            if k.on(&["ao_enabled"]) {
                let shade = one(self.picture(f, p, "ao_texture"), channel("ao_texture_channel"));
                if shade.is_some() {
                    m["occlusionTexture"] = link(self.stage.doc.add_mix([shade, None, None]));
                }
            }
        }
        m["pbrMetallicRoughness"] = pbr;
        if k.on(&["normal_enabled"])
            && let Some(t) = self.picture(f, p, "normal_texture")
        {
            m["normalTexture"] = link(self.whole(t));
            m["normalTexture"]["scale"] = json!(k.number(&["normal_scale"], 1.0));
        }
        if k.on(&["emission_enabled"]) {
            let [r, g, b, _] = k.color("emission", [0.0, 0.0, 0.0, 1.0]);
            m["emissiveFactor"] = json!([r, g, b]);
            if let Some(t) = self.picture(f, p, "emission_texture") {
                m["emissiveTexture"] = link(self.whole(t));
                // Godot zählt Farbe und Bild zusammen, glTF nimmt sie mal. Meistens ist die Farbe dann schwarz
                if r.max(g).max(b) < 1e-3 {
                    m["emissiveFactor"] = json!([1.0, 1.0, 1.0]);
                }
            }
            let power = k.number(&["emission_energy_multiplier", "emission_energy"], 1.0);
            m["extensions"]["KHR_materials_emissive_strength"] = json!({"emissiveStrength": power});
        }
        // Aus, gemischt, ab einem Wert, gestreut, gemischt mit Tiefe
        let clear = k.number(&["transparency"], 0.0) as i32;
        if matches!(clear, 2 | 3) || k.on(&["params_use_alpha_scissor"]) {
            m["alphaMode"] = json!("MASK");
            m["alphaCutoff"] = json!(k.number(&["alpha_scissor_threshold", "params_alpha_scissor_threshold"], 0.5));
        } else if clear != 0 || k.on(&["flags_transparent"]) {
            m["alphaMode"] = json!("BLEND");
        }
        if k.number(&["cull_mode", "params_cull_mode"], 0.0) == 2.0 {
            m["doubleSided"] = json!(true);
        }
        if k.0.body.get("shading_mode").and_then(Value::number) == Some(0.0) || k.on(&["flags_unshaded"]) {
            m["extensions"]["KHR_materials_unlit"] = json!({});
        }
        if k.on(&["clearcoat_enabled"]) {
            m["extensions"]["KHR_materials_clearcoat"] = json!({"clearcoatFactor": k.number(&["clearcoat"], 1.0),
                "clearcoatRoughnessFactor": k.number(&["clearcoat_roughness"], 0.5)});
        }
        m
    }
    /// Ein Bild ganz, wie es ist, als Textur
    fn whole(&mut self, image: usize) -> usize {
        self.stage.texture(image)
    }
    /// Nummer des Bilds, das unter `key` steht
    fn picture(&mut self, f: &Rc<File>, p: &Part, key: &str) -> Option<usize> {
        let (outside, id) = p.body.get(key)?.link()?;
        if !outside {
            let what = "Pictures that Godot computes itself (noise, gradients) are left out. Save them as PNG";
            self.stage.lose(what, f.name_of(p));
            return None;
        }
        let way = f.ext.get(&id)?.clone()?;
        self.stage.picture(&way)
    }
}
