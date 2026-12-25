use super::{Val, nodes::Build};
use crate::gltf::Channel;
use image::RgbaImage;
use serde_json::{Value, json};

const FAR: usize = 32;

pub enum Source<'a> {
    None,
    Value(&'a Val),
    Picture(Tex),
    Tint(String),
}
#[derive(Clone)]
pub struct Tex {
    pub image: usize,
    pub from: usize,
    pub single: bool,
    scale: [f32; 4],
    bias: [f32; 4],
    place: Value,
}
impl Tex {
    pub fn factor(&self) -> [f64; 4] {
        self.scale.map(|s| (s as f64).clamp(0.0, 1e4))
    }
    pub fn channel(&self) -> Channel {
        let (by, up) = (self.scale[self.from], self.bias[self.from]);
        Channel { image: self.image, from: self.from, by: by.abs(), flip: by < 0.0 && up > 0.0 }
    }
    pub fn link(&self, texture: usize) -> Value {
        let mut j = self.place.clone();
        j["index"] = texture.into();
        j
    }
}
enum End<'a> {
    Value(Option<&'a Val>),
    Node(String, String),
}
impl<'a> Build<'a> {
    fn follow(&self, path: &str, name: &str) -> End<'a> {
        let (mut path, mut name) = (path.to_string(), name.to_string());
        for _ in 0..FAR {
            let Some(a) = self.all.get(&path).and_then(|p| p.props.get(&name)) else { break };
            let next = a.links.first().and_then(|l| l.rsplit_once('.'));
            let Some((to, out)) = next.filter(|n| self.all.contains_key(n.0)) else { return End::Value(a.now()) };
            (path, name) = (to.into(), out.into());
            if self.all.get(to).is_some_and(|s| s.kind == "Shader") {
                return End::Node(path, name);
            }
        }
        End::Value(None)
    }
    pub fn value(&self, path: &str, name: &str) -> Option<&'a Val> {
        match self.follow(path, name) {
            End::Value(v) => v,
            End::Node(..) => None,
        }
    }
    pub fn shader(&self, path: &str, name: &str) -> Option<String> {
        match self.follow(path, name) {
            End::Node(p, _) => Some(p),
            End::Value(_) => None,
        }
    }
    fn id(&self, path: &str) -> &'a str {
        self.all.get(path).and_then(|p| p.text("info:id")).unwrap_or_default()
    }
    pub fn source(&mut self, path: &str, name: &str, uvs: &[String]) -> Source<'a> {
        let (to, out) = match self.follow(path, name) {
            End::Value(Some(v)) => return Source::Value(v),
            End::Value(None) => return Source::None,
            End::Node(to, out) => (to, out),
        };
        let id = self.id(&to);
        if id.starts_with("UsdPrimvarReader") {
            return self.reads(&to).map_or(Source::None, Source::Tint);
        }
        if id != "UsdUVTexture" {
            return Source::None;
        }
        let file = self.value(&to, "inputs:file").and_then(|v| v.text()).unwrap_or_default();
        let Some(image) = Some(file).filter(|f| !f.is_empty()).and_then(|f| self.files.picture(&mut self.out, f))
        else {
            return Source::None;
        };
        let four = |n: &str, or: [f32; 4]| {
            let v = self.value(&to, n).and_then(|v| v.rows::<4>().first().copied());
            v.unwrap_or(or)
        };
        let from = ["outputs:r", "outputs:g", "outputs:b", "outputs:a"].iter().position(|n| *n == out);
        Source::Picture(Tex {
            image,
            from: from.unwrap_or(0),
            single: from.is_some(),
            scale: four("inputs:scale", [1.0; 4]),
            bias: four("inputs:bias", [0.0; 4]),
            place: self.spot(&to, uvs),
        })
    }
    fn reads(&self, path: &str) -> Option<String> {
        self.value(path, "inputs:varname")?.text().map(String::from)
    }
    fn spot(&self, tex: &str, uvs: &[String]) -> Value {
        let mut j = json!({"texCoord": 0});
        let (mut path, mut name) = (tex.to_string(), "inputs:st");
        for _ in 0..FAR {
            let End::Node(to, _) = self.follow(&path, name) else { break };
            let id = self.id(&to);
            if id.starts_with("UsdPrimvarReader") {
                let set = self.reads(&to).and_then(|n| uvs.iter().position(|u| *u == n));
                j["texCoord"] = set.unwrap_or(0).into();
                break;
            }
            if id != "UsdTransform2d" {
                break;
            }
            let two = |n: &str, or: [f32; 2]| {
                let v = self.value(&to, n).and_then(|v| v.rows::<2>().first().copied());
                v.unwrap_or(or)
            };
            let turn = self.value(&to, "inputs:rotation").and_then(|v| v.num()).unwrap_or(0.0).to_radians() as f32;
            let ([x, y], [sx, sy]) = (two("inputs:translation", [0.0; 2]), two("inputs:scale", [1.0; 2]));
            let at = [x - sy * turn.sin(), 1.0 - sy * turn.cos() - y];
            j["extensions"]["KHR_texture_transform"] = json!({"offset": at, "rotation": turn, "scale": [sx, sy]});
            (path, name) = (to, "inputs:in");
        }
        j
    }
    pub fn made(&mut self, img: RgbaImage) -> usize {
        self.out.doc.made.push(img.into());
        let i = self.out.doc.add("images", json!({"made": self.out.doc.made.len() - 1}));
        self.out.texture(i)
    }
    pub fn pixels(&self, texture: usize) -> RgbaImage {
        self.out.doc.image(texture).unwrap_or_else(|_| RgbaImage::from_pixel(1, 1, image::Rgba([255; 4])))
    }
}
