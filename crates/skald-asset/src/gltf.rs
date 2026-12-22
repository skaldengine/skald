//! Kleiner Leser für glTF 2.0 (`.gltf` und `.glb`): JSON, Puffer, Zahlenfelder, Bilder und die Knoten der Szene.
//! Was daraus im Spiel wird, entscheidet `skald import`.
use anyhow::{Context, Result, bail, ensure};
use glam::{Mat4, Quat, Vec3};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub struct Doc {
    pub j: Value,
    buffers: Vec<Vec<u8>>,
    dir: PathBuf,
}
/// Knoten der Szene, Eltern stehen vor Kindern
pub struct Node {
    pub index: usize,
    pub name: String,
    /// Stelle in derselben Liste
    pub parent: Option<usize>,
    pub global: Mat4,
    pub mesh: Option<usize>,
    pub skin: Option<usize>,
}

/// Nötige Erweiterungen, mit denen der Import etwas anfangen kann
const KNOWN: [&str; 4] = ["KHR_mesh_quantization", "KHR_texture_transform", "KHR_lights_punctual", "KHR_materials_"];

pub fn index(v: &Value) -> Option<usize> {
    v.as_u64().map(|x| x as usize)
}
pub fn floats<const N: usize>(v: &Value, or: [f32; N]) -> [f32; N] {
    let mut o = or;
    if let Some(a) = v.as_array().filter(|a| a.len() >= N) {
        o.iter_mut().zip(a).for_each(|(o, x)| *o = x.as_f64().unwrap_or(*o as f64) as f32);
    }
    o
}
pub fn float(v: &Value, or: f32) -> f32 {
    v.as_f64().map_or(or, |x| x as f32)
}

impl Doc {
    pub fn open(path: &Path) -> Result<Self> {
        let b = std::fs::read(path).with_context(|| format!("could not read {}", path.display()))?;
        Self::parse(&b, path.parent().unwrap_or(Path::new("."))).with_context(|| path.display().to_string())
    }
    pub fn parse(b: &[u8], dir: &Path) -> Result<Self> {
        let (json, mut bin) = if b.starts_with(b"glTF") { chunks(b)? } else { (b, None) };
        let j: Value = serde_json::from_slice(json).context("neither .glb nor .gltf (the JSON cannot be read)")?;
        ensure!(j["asset"]["version"].as_str().is_some_and(|v| v.starts_with("2.")), "only glTF 2.0 is supported");
        let mut d = Self { j, buffers: vec![], dir: dir.into() };
        let need: Vec<&str> = d
            .list("extensionsRequired")
            .iter()
            .filter_map(Value::as_str)
            .filter(|e| !KNOWN.iter().any(|k| e.starts_with(k)))
            .collect();
        ensure!(
            need.is_empty(),
            "the file requires {}, which the import does not support. Export it without compression",
            need.join(", ")
        );
        for i in 0..d.list("buffers").len() {
            let x = &d.j["buffers"][i];
            let v = match x["uri"].as_str() {
                Some(u) => d.uri(u)?,
                None => bin.take().filter(|_| i == 0).with_context(|| format!("buffer {i} has no data"))?.to_vec(),
            };
            ensure!(v.len() >= index(&x["byteLength"]).unwrap_or(0), "buffer {i} is too short");
            d.buffers.push(v);
        }
        Ok(d)
    }
    pub fn list(&self, k: &str) -> &[Value] {
        self.j[k].as_array().map_or(&[], |a| a)
    }
    fn at(&self, k: &str, i: usize) -> Result<&Value> {
        self.list(k).get(i).with_context(|| format!("{k}[{i}] does not exist"))
    }
    fn uri(&self, u: &str) -> Result<Vec<u8>> {
        if let Some(d) = u.strip_prefix("data:") {
            return base64(d.split_once(";base64,").context("embedded data is not base64")?.1);
        }
        ensure!(!u.contains("://"), "'{u}' is a web address. Save the file next to the model");
        // %20 und Verwandte
        let (b, mut o, mut i) = (u.as_bytes(), vec![], 0);
        while i < b.len() {
            let hex =
                (b[i] == b'%').then(|| u.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
            o.push(hex.unwrap_or(b[i]));
            i += if hex.is_some() { 3 } else { 1 };
        }
        let p = self.dir.join(String::from_utf8(o)?);
        std::fs::read(&p).with_context(|| format!("{} is missing", p.display()))
    }
    /// Bytes eines Pufferabschnitts und sein Zeilenabstand
    fn view(&self, i: usize) -> Result<(&[u8], Option<usize>)> {
        let v = self.at("bufferViews", i)?;
        let b = self
            .buffers
            .get(index(&v["buffer"]).context("a bufferView has no buffer")?)
            .context("a buffer is missing")?;
        let (at, n) = (index(&v["byteOffset"]).unwrap_or(0), index(&v["byteLength"]).unwrap_or(0));
        Ok((
            b.get(at..at.saturating_add(n)).with_context(|| format!("bufferView {i} lies outside the data"))?,
            index(&v["byteStride"]),
        ))
    }
    /// Zahlenfeld als (Werte je Eintrag, Werte). Normalisierte Ganzzahlen werden zu 0..1 oder −1..1.
    pub fn read(&self, i: usize) -> Result<(usize, Vec<f64>)> {
        let a = self.at("accessors", i)?;
        let n = match a["type"].as_str().unwrap_or("") {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            t => bail!("accessor {i}: type '{t}' is not supported"),
        };
        let count = index(&a["count"]).unwrap_or(0);
        let norm = a["normalized"].as_bool().unwrap_or(false);
        let kind = index(&a["componentType"]).unwrap_or(0);
        let get = |view: &Value, off: &Value, kind: usize, norm: bool, count: usize, n: usize| -> Result<Vec<f64>> {
            let size = match kind {
                5120 | 5121 => 1,
                5122 | 5123 => 2,
                5125 | 5126 => 4,
                k => bail!("accessor {i}: component type {k} is not supported"),
            };
            let (b, stride) = self.view(index(view).context("a bufferView is missing")?)?;
            let (off, step) = (index(off).unwrap_or(0), stride.unwrap_or(size * n));
            let end = count.saturating_sub(1).saturating_mul(step).saturating_add(off).saturating_add(size * n);
            ensure!(count == 0 || end <= b.len(), "accessor {i} lies outside the data");
            let one = |b: &[u8]| -> f64 {
                let v = match kind {
                    5120 => b[0] as i8 as f64,
                    5121 => b[0] as f64,
                    5122 => i16::from_le_bytes([b[0], b[1]]) as f64,
                    5123 => u16::from_le_bytes([b[0], b[1]]) as f64,
                    5125 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                    _ => f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                };
                match kind {
                    5120 if norm => (v / 127.0).max(-1.0),
                    5121 if norm => v / 255.0,
                    5122 if norm => (v / 32767.0).max(-1.0),
                    5123 if norm => v / 65535.0,
                    _ => v,
                }
            };
            Ok((0..count * n).map(|k| one(&b[off + k / n * step + k % n * size..])).collect())
        };
        let mut v = if a["bufferView"].is_null() {
            ensure!(count < 1 << 26, "accessor {i} is too large");
            vec![0.0; count * n]
        } else {
            get(&a["bufferView"], &a["byteOffset"], kind, norm, count, n)?
        };
        let s = &a["sparse"];
        if let Some(m) = index(&s["count"]) {
            let (x, y) = (&s["indices"], &s["values"]);
            let at = get(&x["bufferView"], &x["byteOffset"], index(&x["componentType"]).unwrap_or(0), false, m, 1)?;
            let new = get(&y["bufferView"], &y["byteOffset"], kind, norm, m, n)?;
            for (at, new) in at.iter().zip(new.chunks_exact(n)) {
                v.get_mut(*at as usize * n..(*at as usize + 1) * n)
                    .with_context(|| format!("accessor {i}: a sparse value lies outside"))?
                    .copy_from_slice(new);
            }
        }
        Ok((n, v))
    }
    /// Zahlenfeld mit fester Breite
    pub fn vecs<const N: usize>(&self, i: usize) -> Result<Vec<[f32; N]>> {
        let (n, v) = self.read(i)?;
        ensure!(n == N, "accessor {i}: {n} values per entry instead of {N}");
        Ok(v.chunks_exact(N).map(|c| std::array::from_fn(|k| c[k] as f32)).collect())
    }
    /// Bild hinter einer Textur
    pub fn image(&self, texture: usize) -> Result<image::RgbaImage> {
        let t = self.at("textures", texture)?;
        let i = index(&t["source"])
            .with_context(|| format!("Texture {texture} exists only as WebP or KTX2. Export it as PNG or JPEG"))?;
        let x = self.at("images", i)?;
        let b = match x["uri"].as_str() {
            Some(u) => self.uri(u)?,
            None => self.view(index(&x["bufferView"]).with_context(|| format!("image {i} has no data"))?)?.0.to_vec(),
        };
        Ok(image::load_from_memory(&b).with_context(|| format!("image {i} is neither PNG nor JPEG"))?.into_rgba8())
    }
    /// Alle Knoten der Szene mit ihrer Lage in der Welt
    pub fn nodes(&self) -> Vec<Node> {
        let all = self.list("nodes");
        let kids = |v: &Value| -> Vec<usize> { v.as_array().map_or(vec![], |a| a.iter().filter_map(index).collect()) };
        let scene = &self.j["scenes"][index(&self.j["scene"]).unwrap_or(0)];
        let roots = if scene.is_null() {
            let c: Vec<usize> = all.iter().flat_map(|n| kids(&n["children"])).collect();
            (0..all.len()).filter(|i| !c.contains(i)).collect()
        } else {
            kids(&scene["nodes"])
        };
        let mut seen = vec![false; all.len()];
        let mut todo: Vec<(usize, Option<usize>)> = roots.iter().rev().map(|r| (*r, None)).collect();
        let mut out: Vec<Node> = vec![];
        while let Some((i, parent)) = todo.pop() {
            // Kreise und doppelte Eltern sind verboten, sollen aber nicht hängen bleiben
            if seen.get(i).copied().unwrap_or(true) {
                continue;
            }
            seen[i] = true;
            let n = &all[i];
            let local = if n["matrix"].is_array() {
                Mat4::from_cols_array(&floats(&n["matrix"], Mat4::IDENTITY.to_cols_array()))
            } else {
                let r = Quat::from_array(floats(&n["rotation"], [0.0, 0.0, 0.0, 1.0]));
                Mat4::from_scale_rotation_translation(
                    floats(&n["scale"], [1.0; 3]).into(),
                    if r.length() > 1e-6 { r.normalize() } else { Quat::IDENTITY },
                    floats::<3>(&n["translation"], [0.0; 3]).into(),
                )
            };
            let global = parent.map_or(Mat4::IDENTITY, |p: usize| out[p].global) * local;
            todo.extend(kids(&n["children"]).iter().rev().map(|c| (*c, Some(out.len()))));
            out.push(Node {
                index: i,
                name: n["name"].as_str().unwrap_or("").into(),
                parent,
                global,
                mesh: index(&n["mesh"]),
                skin: index(&n["skin"]),
            });
        }
        out
    }
}

/// `.glb`: Kopf, dann Blöcke aus Länge, Art und Daten
fn chunks(b: &[u8]) -> Result<(&[u8], Option<&[u8]>)> {
    let u = |at: usize| {
        b.get(at..at + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).context("the file is incomplete")
    };
    ensure!(u(4)? == 2, "only glTF 2.0 is supported");
    let (mut at, mut json, mut bin) = (12, None, None);
    while at + 8 <= b.len() {
        let (n, kind) = (u(at)? as usize, u(at + 4)?);
        let d = b.get(at + 8..at + 8 + n).context("the file is incomplete")?;
        match kind {
            0x4E4F_534A if json.is_none() => json = Some(d),
            0x004E_4942 if bin.is_none() => bin = Some(d),
            _ => {}
        }
        at += 8 + n.next_multiple_of(4);
    }
    Ok((json.context("the file contains no JSON")?, bin))
}
fn base64(s: &str) -> Result<Vec<u8>> {
    let (mut o, mut acc, mut bits) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => bail!("embedded data is damaged"),
        };
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            o.push((acc >> bits) as u8);
        }
    }
    Ok(o)
}

/// Punkt oder Richtung einer Knotenlage
pub fn place(m: &Mat4) -> Vec3 {
    m.w_axis.truncate()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    pub fn glb(j: Value, bin: &[u8]) -> Vec<u8> {
        let mut j = serde_json::to_vec(&j).unwrap();
        j.resize(j.len().next_multiple_of(4), b' ');
        let mut b = b"glTF\x02\0\0\0".to_vec();
        b.extend((28 + j.len() as u32 + bin.len() as u32).to_le_bytes());
        for (k, d) in [(0x4E4F_534Au32, &j[..]), (0x004E_4942, bin)] {
            b.extend((d.len() as u32).to_le_bytes());
            b.extend(k.to_le_bytes());
            b.extend(d);
        }
        b
    }
    fn doc(j: Value, bin: &[u8]) -> Result<Doc> {
        Doc::parse(&glb(j, bin), Path::new("."))
    }

    #[test]
    fn fields_strides_and_sparse_values() {
        let bin: Vec<u8> =
            [0u8, 255, 9, 9, 128, 64, 9, 9].into_iter().chain([1, 0, 0, 0]).chain([51, 102, 0, 0]).collect();
        let d = doc(
            json!({"asset": {"version": "2.0"}, "buffers": [{"byteLength": 16}],
                "bufferViews": [{"buffer": 0, "byteLength": 8, "byteStride": 4}, {"buffer": 0, "byteOffset": 8, "byteLength": 4}, {"buffer": 0, "byteOffset": 12, "byteLength": 2}],
                "accessors": [
                    {"bufferView": 0, "componentType": 5121, "normalized": true, "count": 2, "type": "VEC2"},
                    {"bufferView": 0, "componentType": 5121, "normalized": true, "count": 2, "type": "VEC2",
                     "sparse": {"count": 1, "indices": {"bufferView": 1, "componentType": 5123}, "values": {"bufferView": 2}}},
                    {"bufferView": 0, "componentType": 5121, "count": 9, "type": "VEC2"},
                    {"componentType": 5126, "count": 2, "type": "SCALAR"}]}),
            &bin,
        )
        .unwrap();
        assert_eq!(d.vecs::<2>(0).unwrap(), [[0.0, 1.0], [128.0 / 255.0, 64.0 / 255.0]]);
        assert_eq!(d.vecs::<2>(1).unwrap(), [[0.0, 1.0], [0.2, 0.4]]);
        assert!(d.read(2).is_err(), "too long");
        assert_eq!(d.read(3).unwrap(), (1, vec![0.0; 2]));
        assert!(d.vecs::<3>(0).is_err());
        assert!(d.read(7).is_err());
    }
    #[test]
    fn nodes_inherit_and_survive_loops() {
        let d = doc(
            json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [1]}], "nodes": [
                {"name": "kind", "translation": [0, 1, 0], "children": [1]},
                {"name": "wurzel", "scale": [2, 2, 2], "translation": [5, 0, 0], "children": [0]},
                {"name": "fremd"}]}),
            &[],
        )
        .unwrap();
        let n = d.nodes();
        assert_eq!(n.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["wurzel", "kind"]);
        assert_eq!((n[1].parent, place(&n[1].global)), (Some(0), Vec3::new(5.0, 2.0, 0.0)));
    }
    #[test]
    fn broken_files_report_errors() {
        assert_eq!(base64("SGFs bG8=").unwrap(), b"Hallo");
        let ok = glb(json!({"asset": {"version": "2.0"}, "buffers": [{"byteLength": 8}]}), &[0; 8]);
        assert!(Doc::parse(&ok, Path::new(".")).is_ok());
        for n in 0..ok.len() {
            assert!(Doc::parse(&ok[..n], Path::new(".")).is_err(), "{n} bytes");
        }
        let e = doc(json!({"asset": {"version": "2.0"}, "extensionsRequired": ["KHR_draco_mesh_compression"]}), &[])
            .err()
            .unwrap();
        assert!(e.to_string().contains("KHR_draco"));
        assert!(doc(json!({"asset": {"version": "1.0"}}), &[]).is_err());
    }
}
