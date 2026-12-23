//! Gepackte Pufferabschnitte (EXT_meshopt_compression, KHR_meshopt_compression): Jeder wird zu einem eigenen Puffer,
//! danach liest sich die Datei wie jede andere.
use super::{Doc, index};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

const NAMES: [&str; 2] = ["EXT_meshopt_compression", "KHR_meshopt_compression"];
/// So viele Bytes darf ein Abschnitt ausgepackt haben, und alle zusammen
const MOST: usize = 1 << 31;
const ALL: usize = 1 << 32;

fn squeezed(v: &Value) -> Option<&Value> {
    NAMES.iter().map(|n| &v["extensions"][*n]).find(|x| x.is_object())
}
/// Ein Puffer, dessen Inhalt es nur gepackt gibt
pub(super) fn hollow(buffer: &Value) -> bool {
    squeezed(buffer).is_some_and(|x| x["fallback"].as_bool() == Some(true))
}

impl Doc {
    pub(super) fn unsqueeze(&mut self) -> Result<()> {
        let mut all = 0;
        for i in 0..self.list("bufferViews").len() {
            let Some(x) = squeezed(&self.j["bufferViews"][i]) else { continue };
            let (data, stride) = self.loosen(x).with_context(|| format!("bufferView {i}"))?;
            all += data.len();
            ensure!(all <= ALL, "its compressed data has more than 4 GB when unpacked. Split the file");
            let v = &mut self.j["bufferViews"][i];
            v["buffer"] = self.buffers.len().into();
            v["byteOffset"] = 0.into();
            v["byteLength"] = data.len().into();
            if let Some(s) = stride {
                v["byteStride"] = s.into();
            }
            self.buffers.push(data.into());
        }
        Ok(())
    }
    /// Die ausgepackten Bytes und, bei Punkten, ihr Abstand
    fn loosen(&self, x: &Value) -> Result<(Vec<u8>, Option<usize>)> {
        let data = self.bytes(x)?;
        let of = |k: &str| index(&x[k]).unwrap_or(0);
        let (count, stride) = (of("count"), of("byteStride"));
        let total = count.checked_mul(stride).filter(|t| *t <= MOST).context("it claims to be larger than 2 GB")?;
        let mode = x["mode"].as_str().unwrap_or_default();
        if total == 0 {
            return Ok((vec![], None));
        }
        Ok(match (mode, stride) {
            ("ATTRIBUTES", _) => {
                ensure!(stride <= 256 && stride % 4 == 0, "{stride} bytes per entry cannot be unpacked");
                (points(data, count, stride, x["filter"].as_str().unwrap_or("NONE"))?, Some(stride))
            }
            ("TRIANGLES", 2 | 4) => {
                ensure!(count % 3 == 0, "{count} corners do not make triangles");
                // Kleine Nummern passen auch in große
                let o = meshopt::decode_index_buffer::<u32>(data, count);
                (corners(o.ok().context("its compressed data is damaged")?, stride), None)
            }
            ("INDICES", 2 | 4) => {
                let o = meshopt::decode_index_sequence::<u32>(data, count);
                (corners(o.ok().context("its compressed data is damaged")?, stride), None)
            }
            _ => bail!("the compression mode '{mode}' with {stride} bytes per entry is not supported"),
        })
    }
}
fn corners(v: Vec<u32>, stride: usize) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes().into_iter().take(stride)).collect()
}
/// Punkte auspacken und danach den Filter zurückrechnen, der sie klein gemacht hat
fn points(data: &[u8], count: usize, stride: usize, filter: &str) -> Result<Vec<u8>> {
    let mut o = vec![0u32; count * stride / 4];
    // SAFETY: `o` fasst genau count * stride Bytes, stride ist ein Vielfaches von 4 bis 256, `data` wird nur gelesen.
    // Den Inhalt prüft meshopt selbst, der Entpacker ist für fremde Daten gemacht
    let ok = unsafe {
        meshopt::ffi::meshopt_decodeVertexBuffer(o.as_mut_ptr().cast(), count, stride, data.as_ptr(), data.len())
    };
    ensure!(ok == 0, "its compressed data is damaged");
    match (filter, stride) {
        ("NONE", _) => {}
        ("OCTAHEDRAL", 4) => meshopt::decode_filter_oct(bytemuck::cast_slice_mut::<u32, [i8; 4]>(&mut o)),
        ("OCTAHEDRAL", 8) => meshopt::decode_filter_oct(bytemuck::cast_slice_mut::<u32, [i16; 4]>(&mut o)),
        ("QUATERNION", 8) => meshopt::decode_filter_quat(bytemuck::cast_slice_mut::<u32, [i16; 4]>(&mut o)),
        ("EXPONENTIAL", _) => meshopt::decode_filter_exp(bytemuck::cast_slice_mut::<u32, [u32; 1]>(&mut o)),
        ("COLOR", 4) => meshopt::decode_filter_color(bytemuck::cast_slice_mut::<u32, [u8; 4]>(&mut o)),
        ("COLOR", 8) => meshopt::decode_filter_color(bytemuck::cast_slice_mut::<u32, [u16; 4]>(&mut o)),
        _ => bail!("the filter '{filter}' with {stride} bytes per entry is not supported"),
    }
    Ok(bytemuck::cast_slice::<u32, u8>(&o).to_vec())
}
