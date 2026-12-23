//! Baut kleine .glb-Dateien im Speicher.
use serde_json::{Value, json};

/// Baut eine .glb: Zahlenfelder und Bilder landen hintereinander im Datenblock
#[derive(Default)]
pub struct Glb {
    bin: Vec<u8>,
    views: Vec<Value>,
    fields: Vec<Value>,
    images: Vec<Value>,
}
impl Glb {
    pub fn view(&mut self, b: &[u8]) -> usize {
        self.views.push(json!({"buffer": 0, "byteOffset": self.bin.len(), "byteLength": b.len()}));
        self.bin.extend(b);
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        self.views.len() - 1
    }
    pub fn floats(&mut self, kind: &str, n: usize, v: &[f32]) -> usize {
        let view = self.view(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>());
        self.fields.push(json!({"bufferView": view, "componentType": 5126, "count": v.len() / n, "type": kind}));
        self.fields.len() - 1
    }
    pub fn bytes(&mut self, kind: &str, n: usize, v: &[u8]) -> usize {
        let view = self.view(v);
        self.fields.push(json!({"bufferView": view, "componentType": 5121, "count": v.len() / n, "type": kind}));
        self.fields.len() - 1
    }
    pub fn image(&mut self, px: [u8; 3]) {
        self.picture(|_| [px[0], px[1], px[2], 255]);
    }
    /// 20 × 20 Bildpunkte, von links nach rechts verschieden
    pub fn picture(&mut self, px: impl Fn(u32) -> [u8; 4]) {
        let mut b = std::io::Cursor::new(vec![]);
        let img = image::RgbaImage::from_fn(20, 20, |x, _| image::Rgba(px(x)));
        img.write_to(&mut b, image::ImageFormat::Png).unwrap();
        let view = self.view(&b.into_inner());
        self.images.push(json!({"bufferView": view, "mimeType": "image/png"}));
    }
    pub fn build(self, mut j: Value) -> Vec<u8> {
        j["asset"] = json!({"version": "2.0"});
        j["buffers"] = json!([{"byteLength": self.bin.len()}]);
        j["textures"] = (0..self.images.len()).map(|i| json!({"source": i})).collect();
        (j["bufferViews"], j["accessors"], j["images"]) = (self.views.into(), self.fields.into(), self.images.into());
        let mut j = serde_json::to_vec(&j).unwrap();
        j.resize(j.len().next_multiple_of(4), b' ');
        let mut b = b"glTF\x02\0\0\0".to_vec();
        b.extend((28 + j.len() as u32 + self.bin.len() as u32).to_le_bytes());
        for (k, d) in [(0x4E4F_534Au32, j), (0x004E_4942, self.bin)] {
            b.extend((d.len() as u32).to_le_bytes());
            b.extend(k.to_le_bytes());
            b.extend(d);
        }
        b
    }
}
