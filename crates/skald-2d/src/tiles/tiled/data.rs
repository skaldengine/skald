use super::Read;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use serde_json::Value;
use std::io::Read as _;

pub(in crate::tiles) fn json(b: &[u8]) -> Result<Value> {
    serde_json::from_slice(b).context("this is not JSON. Save maps in Tiled as .tmj")
}
pub(in crate::tiles) fn int(v: &Value) -> u32 {
    v.as_u64().unwrap_or(0) as u32
}
pub(in crate::tiles) fn sint(v: &Value) -> i32 {
    v.as_i64().unwrap_or(0) as i32
}
pub(in crate::tiles) fn num(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}
pub(in crate::tiles) fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}
pub(in crate::tiles) fn join(file: &str, n: &str) -> String {
    let mut p: Vec<&str> = file.split('/').collect();
    p.pop();
    for part in n.split(['/', '\\']) {
        match part {
            ".." => drop(p.pop()),
            "." => {}
            o => p.push(o),
        }
    }
    p.join("/")
}
pub(super) fn property<'a>(v: &'a Value, n: &str) -> Option<&'a Value> {
    list(&v["properties"]).find(|p| p["name"].as_str() == Some(n)).map(|p| &p["value"])
}
pub(super) fn class(v: &Value) -> &str {
    let word = |k: &str| v[k].as_str().filter(|c| !c.is_empty());
    word("class").or(word("type")).unwrap_or_default()
}
pub(super) fn objects(file: &str, l: &Value, read: Read) -> Result<Vec<Value>> {
    let mut out = vec![];
    for o in list(&l["objects"]) {
        let mut o = o.clone();
        if let Some(n) = o["template"].as_str().map(|n| join(file, n)) {
            ensure!(!n.ends_with(".tx"), "save the template '{n}' as .tj, the JSON format");
            let t = json(&read(&n)?).with_context(|| n.clone())?;
            if let (Some(own), Some(all)) = (o.as_object_mut(), t["object"].as_object()) {
                for (k, v) in all {
                    own.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
        }
        out.push(o);
    }
    Ok(out)
}
pub(super) fn cells(l: &Value, packed: &str) -> Result<Vec<u32>> {
    if let Some(a) = l["data"].as_array() {
        return Ok(a.iter().map(int).collect());
    }
    let t = l["data"].as_str().context("there is no data")?;
    let raw = base64::engine::general_purpose::STANDARD.decode(t.trim()).context("the data is damaged")?;
    let mut out = vec![];
    match packed {
        "" => out = raw,
        "zlib" => drop(flate2::read::ZlibDecoder::new(&raw[..]).read_to_end(&mut out)?),
        "gzip" => drop(flate2::read::GzDecoder::new(&raw[..]).read_to_end(&mut out)?),
        o => bail!("compression '{o}' cannot be read, choose CSV or zlib in the properties of the map"),
    }
    Ok(out.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
}
pub(super) type Piece = ([i32; 4], Vec<u32>);
pub(super) fn pieces(l: &Value) -> Result<Vec<Piece>> {
    let packed = l["compression"].as_str().unwrap_or_default();
    let one = |v: &Value| -> Result<Piece> {
        let r = ["x", "y", "width", "height"].map(|k| sint(&v[k]));
        let ids = cells(v, packed)?;
        ensure!(r[2] >= 0 && r[3] >= 0 && ids.len() == (r[2] * r[3]) as usize, "the number of tiles is wrong");
        Ok((r, ids))
    };
    match l["chunks"].as_array() {
        Some(c) => c.iter().map(one).collect(),
        None => Ok(vec![one(l)?]),
    }
}
