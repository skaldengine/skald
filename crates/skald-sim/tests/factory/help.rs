//! Eine Fabrik aus Text, Zeit, Bücher und Erklärungen.
use skald_sim::{Deed, Done, Flat, Sim, SimDesc, share::Wish};

pub fn sim(text: &str) -> Sim {
    Sim::new(SimDesc::read(&[("works.toml".into(), text.into())], &[]).unwrap(), &Flat, 1).unwrap()
}
pub fn seconds(s: &mut Sim, n: f32) {
    (0..(n / s.stage.tick) as u32).for_each(|_| s.step());
}
/// Nichts geht verloren und nichts entsteht aus dem Nichts
pub fn books(s: &Sim) {
    for (good, have, should) in s.factory.as_ref().unwrap().balance(&s.stage) {
        assert_eq!(have, should, "{good}");
    }
}
/// Verkaufte Stücke dieser Ware
pub fn sold(s: &Sim, good: &str) -> u64 {
    let f = s.factory.as_ref().unwrap();
    f.books.sold[f.list.good(good).unwrap()]
}
pub fn explain(s: &Sim, table: usize) -> Vec<String> {
    let f = s.factory.as_ref().unwrap();
    s.stage.tables[table].each().map(|r| f.explain(&s.stage, table, r)).collect()
}
pub fn wish(s: &mut Sim, w: Wish) -> Result<Done, String> {
    s.obey(Deed::Wish(w)).map_err(|e| format!("{e:#}"))
}
/// Quelle, etwas dazwischen, Laden. Alles auf einer Zeile, eine Ware „a“ und eine „b“
pub fn line(parts: &str) -> String {
    format!(
        r#"
[time]
tick = 0.125
[ground]
area = [-20, -20, 20, 20]
[goods.a]
[goods.b]
[recipe.a]
makes = {{ a = 1 }}
seconds = 1
[recipe.b]
makes = {{ b = 1 }}
seconds = 1
[part.belt]
is = "belt"
speed = 2
[part.arm]
is = "arm"
seconds = 0.5
[part.maker]
recipes = ["a", "b"]
open = true
[part.box]
is = "store"
holds = 10
[part.shop]
is = "store"
sells = {{ a = 1, b = 1 }}
open = true
{parts}"#
    )
}
