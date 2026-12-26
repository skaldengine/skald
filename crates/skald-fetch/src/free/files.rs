use super::{Asset, Haven, Kind, SIZES};
use crate::{
    fail::{Code, Fail, Result, clean},
    net::Net,
    unpack::safe,
};
use serde_json::{Map, Value};

const MOST: u64 = 500 << 20;
const ENDINGS: [&str; 6] = ["gltf", "bin", "jpg", "jpeg", "png", "hdr"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub md5: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub size: String,
    pub pieces: Vec<Piece>,
}

impl Offer {
    pub fn bytes(&self) -> u64 {
        self.pieces.iter().map(|p| p.size).sum()
    }
    pub fn has(&self, stem: &str) -> Option<&Piece> {
        self.pieces.iter().find(|p| p.name.rsplit_once('.').is_some_and(|(name, _)| name == stem))
    }
}

impl Haven<'_> {
    pub(super) fn online(&self) -> Result<&Net> {
        self.net.ok_or_else(|| Fail::new(Code::Missing, "this was never loaded, and loading is switched off"))
    }
    pub fn files(&self, asset: &Asset, wish: &str) -> Result<Offer> {
        let url = format!("{}/files/{}", self.api, asset.id);
        let page = self.online()?.page(&url, None, None)?;
        let odd = |why: &str| Fail::new(Code::Answer, format!("{} gives no files that Skald understands: {why}", url));
        let all: Map<String, Value> = serde_json::from_slice(&page.bytes).map_err(|e| odd(&clean(e)))?;
        let (size, found) = match asset.kind {
            Kind::Model => model(&all, wish, &asset.id),
            Kind::Surface => surface(&all, wish),
            Kind::Sky => sky(&all, wish),
        }
        .ok_or_else(|| odd("the usual ones are missing"))?;
        let pieces = found.into_iter().map(|(name, value)| self.piece(name, value)).collect::<Option<Vec<_>>>();
        let pieces = pieces.ok_or_else(|| odd("a name, an address or a checksum is not as it should be"))?;
        let offer = Offer { size, pieces };
        if offer.bytes() > MOST {
            let text = format!("{} has {} MB, Skald loads at most {} MB", asset.id, offer.bytes() >> 20, MOST >> 20);
            return Err(Fail::new(Code::Archive, text));
        }
        Ok(offer)
    }
    fn piece(&self, name: String, value: &Value) -> Option<Piece> {
        let text = |key: &str| value.get(key).and_then(Value::as_str).map(String::from);
        let (url, md5, size) = (text("url")?, text("md5")?.to_lowercase(), value.get("size")?.as_u64()?);
        let is_sum = md5.len() == 32 && md5.bytes().all(|b| b.is_ascii_hexdigit());
        let known = name.rsplit_once('.').is_some_and(|(_, end)| ENDINGS.contains(&end.to_lowercase().as_str()));
        let good = is_sum && known && safe(&name) && name.split('/').count() < 3 && size > 0 && self.knows(&url);
        good.then_some(Piece { name, url, size, md5 })
    }
}

type Found<'a> = Option<(String, Vec<(String, &'a Value)>)>;

fn at_size<'a>(sizes: &'a Value, wish: &str) -> Option<(String, &'a Value)> {
    let sizes = sizes.as_object()?;
    let number = |text: &str| text.trim_end_matches('k').parse::<u32>().ok();
    let wish = number(wish)?;
    let all = SIZES.iter().filter_map(|s| Some((number(s)?, s.to_string(), sizes.get(*s)?)));
    let (below, above): (Vec<_>, Vec<_>) = all.partition(|a| a.0 <= wish);
    below
        .into_iter()
        .max_by_key(|a| a.0)
        .or(above.into_iter().min_by_key(|a| a.0))
        .map(|(_, name, value)| (name, value))
}

fn model<'a>(all: &'a Map<String, Value>, wish: &str, id: &str) -> Found<'a> {
    let (size, at) = at_size(all.get("gltf")?, wish)?;
    let whole = at.get("gltf")?;
    let include = whole.get("include").and_then(Value::as_object).into_iter().flatten();
    let first = (format!("{id}.gltf"), whole);
    Some((size, std::iter::once(first).chain(include.map(|(name, value)| (name.clone(), value))).collect()))
}

fn surface<'a>(all: &'a Map<String, Value>, wish: &str) -> Found<'a> {
    let first_colour = || all.keys().find(|k| k.to_lowercase().starts_with("col") && k.as_str() != "colorchart");
    let colour = all.get_key_value("Diffuse").map(|(key, _)| key).or_else(first_colour)?;
    let mut out = vec![];
    let mut best = String::new();
    for (name, key) in [
        ("base", colour.as_str()),
        ("norm_dx", "nor_dx"),
        ("norm_gl", "nor_gl"),
        ("orm", "arm"),
        ("height", "Displacement"),
    ] {
        if name == "norm_gl" && out.iter().any(|(n, _): &(String, _)| n.starts_with("norm_dx")) {
            continue;
        }
        let Some((size, at)) = all.get(key).and_then(|sizes| at_size(sizes, wish)) else { continue };
        let Some((end, value)) = ["jpg", "png"].iter().find_map(|end| Some((end, at.get(*end)?))) else { continue };
        if name == "base" {
            best = size;
        }
        out.push((format!("{name}.{end}"), value));
    }
    (!best.is_empty()).then_some((best, out))
}

fn sky<'a>(all: &'a Map<String, Value>, wish: &str) -> Found<'a> {
    let (size, at) = at_size(all.get("hdri")?, wish)?;
    Some((size, vec![("sky.hdr".into(), at.get("hdr")?)]))
}
