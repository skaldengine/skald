//! Netze, die mit Draco gepackt sind (KHR_draco_mesh_compression): Aus jedem werden gewöhnliche Zahlenfelder.
use super::{Doc, index};
use anyhow::{Context, Result, anyhow, ensure};
use draco_core::{DataType, DecodeLimits, MeshDecoder};
use serde_json::Value;

const NAME: &str = "KHR_draco_mesh_compression";
/// Punkte und Dreiecke je Netz. Wenige Bytes können viele Millionen behaupten
const MOST: u64 = 50_000_000;

impl Doc {
    pub(super) fn undraco(&mut self) -> Result<()> {
        for m in 0..self.list("meshes").len() {
            for p in 0..self.j["meshes"][m]["primitives"].as_array().map_or(0, Vec::len) {
                let part = &self.j["meshes"][m]["primitives"][p];
                let packed = part["extensions"][NAME].clone();
                // Liegt das Netz daneben auch ungepackt, ist das genauer
                let plain = index(&part["attributes"]["POSITION"]).and_then(|i| self.list("accessors").get(i));
                if packed.is_object() && plain.is_none_or(|a| a["bufferView"].is_null()) {
                    self.unpack(m, p, &packed).with_context(|| format!("mesh {m}"))?;
                }
            }
        }
        Ok(())
    }
    fn unpack(&mut self, m: usize, p: usize, packed: &Value) -> Result<()> {
        let (data, _) = self.view(index(&packed["bufferView"]).context("its Draco data is missing")?)?;
        let most = DecodeLimits::default().with_max_points(MOST).with_max_faces(MOST);
        let mesh = MeshDecoder::new()
            .decode_bytes(data, most)
            .map_err(|e| anyhow!("its Draco data cannot be unpacked ({e}). Export it without compression"))?;
        let part = &self.j["meshes"][m]["primitives"][p];
        ensure!(part["attributes"].is_object(), "it has no attributes");
        let mut fields = vec![];
        for (name, id) in packed["attributes"].as_object().into_iter().flatten() {
            let a = index(id)
                .and_then(|id| mesh.attribute_by_unique_id(id as u32))
                .with_context(|| format!("its Draco data has no {name}"))?;
            let old = index(&part["attributes"][name]).and_then(|i| self.list("accessors").get(i));
            let whole = match a.data_type() {
                _ if old.is_none_or(|o| o["normalized"].as_bool() != Some(true)) => 1.0,
                DataType::Int8 => 127.0,
                DataType::Uint8 => 255.0,
                DataType::Int16 => 32767.0,
                DataType::Uint16 => 65535.0,
                _ => 1.0,
            };
            let width = (a.num_components() as usize).clamp(1, 4);
            let v: Vec<f32> = a.read_f32s(mesh.num_points(), width).iter().map(|x| x / whole).collect();
            fields.push((name, width, v));
        }
        let corners: Vec<u32> = mesh.faces().iter().flatten().map(|p| p.0).collect();
        for (name, width, v) in fields {
            let i = self.add_floats(width, &v);
            self.j["meshes"][m]["primitives"][p]["attributes"][name] = i.into();
        }
        let i = self.add_numbers(1, &corners);
        let part = &mut self.j["meshes"][m]["primitives"][p];
        part["indices"] = i.into();
        // Draco liefert immer einzelne Dreiecke, auch wenn vorher Streifen da standen
        part["mode"] = 4.into();
        Ok(())
    }
}
