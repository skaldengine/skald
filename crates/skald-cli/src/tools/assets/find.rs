use super::{book::Book, sheet, source::Desk};
use anyhow::Result;
use skald_edit::{
    Value,
    actions::{Answer, Args},
    json,
};
use skald_fetch::free::{Asset, Catalog, Kind, LICENCE, NAME};

const SHOWN: f64 = 20.0;
const MOST: f64 = 200.0;
const ON_SHEET: usize = 24;

fn kind_of(word: &str) -> Option<Kind> {
    [Kind::Model, Kind::Surface, Kind::Sky].into_iter().find(|k| k.word() == word)
}
fn about(asset: &Asset) -> Value {
    let mut out = json!({"name": asset.id, "title": asset.title, "kind": asset.kind, "by": asset.by});
    if asset.triangles > 0 {
        out["triangles"] = json!(asset.triangles);
    }
    if !asset.metres.is_empty() && asset.kind != Kind::Sky {
        out["metres"] = asset.metres.iter().map(|m| json!((f64::from(*m) * 100.0).round() / 100.0)).collect();
    }
    if !asset.about.is_empty() {
        out["about"] = json!(asset.about);
    }
    out
}
pub fn warned(catalog: &Catalog) -> Vec<String> {
    let old = catalog.old.as_ref();
    old.map(|why| format!("{why}. The list that was loaded last is used instead")).into_iter().collect()
}
pub fn search(desk: &mut Desk, args: &Args) -> Result<Answer> {
    let words = match args.get("text") {
        Some(Value::Array(all)) => all.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "),
        text => text.and_then(Value::as_str).unwrap_or_default().to_string(),
    };
    let catalog = desk.source.all()?;
    let hits = catalog.search(&words, args.text("kind").and_then(kind_of));
    let limit = args.number("limit").unwrap_or(SHOWN).clamp(1.0, MOST) as usize;
    let shown = &hits[..hits.len().min(limit)];
    let book = Book::read(&desk.game)?;
    let mut found: Vec<Value> = shown.iter().map(|a| about(a)).collect();
    for (hit, asset) in found.iter_mut().zip(shown) {
        if let Some((name, _)) = book.of(asset.kind).iter().find(|(_, e)| e.id == asset.id) {
            hit["in_game"] = json!(name);
        }
    }
    if args.yes("small") {
        for (hit, picture) in found.iter_mut().zip(desk.source.pictures(shown)) {
            if picture.is_file() {
                hit["picture"] = json!(picture);
            }
        }
    }
    let mut answer = Answer::with("found", found.into());
    answer.warnings = warned(&catalog);
    answer.more.insert("from".into(), json!(format!("{NAME}, {LICENCE}")));
    if hits.len() > shown.len() {
        answer.more.insert("more".into(), json!(hits.len() - shown.len()));
    }
    if hits.is_empty() {
        answer.warnings.push("nothing has all of these words. Try fewer or other ones, in English".into());
    } else if args.yes("picture") {
        let on = &shown[..shown.len().min(ON_SHEET)];
        let across = sheet::draw(&desk.source.pictures(on), &desk.sheet)?;
        let rows: Vec<Vec<&str>> = on.chunks(across).map(|r| r.iter().map(|a| a.id.as_str()).collect()).collect();
        answer.more.insert("images".into(), json!([desk.sheet]));
        answer.more.insert("rows".into(), json!(rows));
    }
    Ok(answer)
}
pub fn list(desk: &mut Desk, _: &Args) -> Result<Answer> {
    let book = Book::read(&desk.game)?;
    let mut out = vec![];
    for kind in [Kind::Model, Kind::Surface, Kind::Sky] {
        for (name, entry) in book.of(kind) {
            let mut one = json!(entry);
            one["name"] = json!(name);
            one["kind"] = json!(kind);
            out.push(one);
        }
    }
    Ok(Answer::with("assets", out.into()))
}
