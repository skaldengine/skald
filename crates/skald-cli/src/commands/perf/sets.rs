use crate::session::Session;
use serde_json::{Value, json};
use skald_render::TexSet;

const MOST: usize = 30;

type One<'a> = (&'a String, &'a TexSet, u32);

fn list<'a>(all: impl Iterator<Item = One<'a>>, of: Option<&str>) -> Value {
    let mut all: Vec<_> = all.filter(|s| of.is_none_or(|t| s.0.contains(t))).collect();
    all.sort_by(|a, b| b.1.bytes.cmp(&a.1.bytes).then(a.0.cmp(b.0)));
    let row = |(name, s, wanted): &One| {
        let mb = (s.bytes as f64 / 1048576.0 * 10.0).round() / 10.0;
        json!({ "set": name, "loaded": s.px, "file": s.full, "wanted": wanted, "mb": mb })
    };
    all.iter().take(MOST).map(row).collect()
}
pub fn sets(s: &Session, of: Option<&str>) -> Value {
    list(s.e.r.res.sets.iter().map(|(n, t)| (n, t, s.e.stock.wanted(n))), of)
}

#[test]
fn a_texture_set_says_how_fine_it_is_loaded() {
    let set = |px, full, bytes| TexSet { px, full, bytes, ..Default::default() };
    let all = [("moss".to_string(), set(512, 2048, 1 << 20)), ("peaks".to_string(), set(8192, 8192, 64 << 20))];
    let of = |t| list(all.iter().map(|(n, s)| (n, s, 1024)), t);
    let peaks = json!({ "set": "peaks", "loaded": 8192, "file": 8192, "wanted": 1024, "mb": 64.0 });
    assert_eq!((of(None).as_array().unwrap().len(), &of(None)[0]), (2, &peaks));
    assert_eq!(of(Some("pea")), json!([peaks]));
    assert_eq!(of(Some("mo"))[0]["loaded"], 512);
    assert_eq!(of(Some("sand")), json!([]));
}
