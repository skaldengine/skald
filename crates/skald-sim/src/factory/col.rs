use crate::table::{Column, OWN, Table, Type};

pub const BELTS: usize = 1;
pub const ARMS: usize = 2;
pub const MACHINES: usize = 3;
pub const LINKS: usize = 4;
pub const WAGONS: usize = 5;
pub const NAMES: [&str; 5] = ["belts", "arms", "machines", "links", "wagons"];

pub const KIND: usize = OWN;
pub const CELL: usize = OWN + 1;
pub const TURN: usize = OWN + 2;
pub const ONLY: usize = OWN + 3;
const REST: usize = OWN + 4;

pub const LOAD: usize = REST;
pub const MOVED: usize = REST + 1;
pub const FROM: usize = REST + 2;
pub const PAIR: usize = REST + 3;
pub const PASSED: usize = REST + 4;
pub const FLOW: usize = REST + 5;

pub const STATE: usize = REST;
pub const HAND: usize = REST + 1;
pub const SINCE: usize = REST + 2;
pub const UNTIL: usize = REST + 3;
pub const GAVE: usize = REST + 4;
pub const REACHES: u32 = 0;
pub const CARRIES: u32 = 1;
pub const HOLDS: u32 = 2;
pub const RETURNS: u32 = 3;
const REACHING: [&str; 4] = ["waits", "carries", "holds", "returns"];

pub const RECIPE: usize = REST + 1;
pub const WORK: usize = REST + 2;
pub const BUSY: usize = REST + 3;
pub const LACK: usize = REST + 4;
pub const FULL: usize = REST + 5;
pub const MISSING: usize = REST + 6;
pub const MADE: usize = REST + 7;
pub const POWERED: usize = REST + 8;
pub const STOCK: usize = REST + 9;
pub const IDLE: u32 = 0;
pub const WORKS: u32 = 1;
pub const WAITS: u32 = 2;
pub const CRAMMED: u32 = 3;
pub const DARK: u32 = 4;
pub const EMPTY: u32 = 5;
const WORKING: [&str; 6] = ["idle", "works", "waits", "full", "dark", "empty"];

pub const JOINS: usize = REST;
pub const NET: usize = REST + 1;
pub const GOOD: usize = REST + 2;
pub const AMOUNT: usize = REST + 3;

pub const TASK: usize = REST;
pub const TO: usize = REST + 1;
pub const CAME: usize = REST + 4;
pub const WAS: usize = REST + 5;
pub const WAS_BACK: usize = REST + 6;
pub const LEAVES: usize = REST + 7;
pub const ROAMS: u32 = 0;
pub const FETCHES: u32 = 1;
pub const LOADS: u32 = 2;
pub const BRINGS: u32 = 3;
pub const UNLOADS: u32 = 4;
const TASKS: [&str; 5] = ["roams", "fetches", "loads", "brings", "unloads"];

pub fn seen(table: usize) -> &'static [usize] {
    match table {
        BELTS => &[LOAD, MOVED],
        ARMS => &[STATE, HAND, SINCE, UNTIL],
        MACHINES => &[STATE, RECIPE],
        LINKS => &[],
        _ => &[TASK, CAME, WAS, WAS_BACK],
    }
}
fn choice(all: &[&str]) -> Type {
    Type::Choice(all.iter().map(|s| s.to_string()).collect())
}
fn table(name: &str, kinds: &[String], own: &[(&str, Type)]) -> Table {
    let mut t = Table::new(name);
    let common = [
        ("kind", Type::Choice(kinds.to_vec().into())),
        ("cell", Type::Whole),
        ("turn", Type::Whole),
        ("only", Type::Whole),
    ];
    for (n, k) in common.iter().chain(own) {
        t.add(Column::new(n, k.clone()).fixed());
    }
    t
}
pub fn tables(kinds: &[String], recipes: &[String], goods: &[String]) -> [Table; 5] {
    use Type::{Number, Whole};
    let w = |n: &'static str| (n, Whole);
    let belts = [w("load"), w("moved"), w("from"), w("pair"), w("passed"), ("flow", Number)];
    let arms = [("state", choice(&REACHING)), w("hand"), w("since"), w("until"), w("gave")];
    let none = std::iter::once("none".to_string()).chain(recipes.iter().cloned());
    let machines = [
        ("state", choice(&WORKING)),
        ("recipe", Type::Choice(none.collect())),
        ("work", Number),
        ("busy", Number),
        ("lack", Number),
        ("full", Number),
        w("missing"),
        w("made"),
        ("powered", Number),
    ];
    let mut machines = table(NAMES[2], kinds, &machines);
    machines.cols[WORK].first = -1.0;
    for g in goods {
        machines.add(Column::new(&format!("stock_{g}"), Whole).fixed());
    }
    let links = [w("joins"), w("net"), w("good"), w("amount")];
    let wagons =
        [("task", choice(&TASKS)), w("to"), w("good"), w("amount"), w("came"), w("was"), w("was_back"), w("leaves")];
    [
        table(NAMES[0], kinds, &belts),
        table(NAMES[1], kinds, &arms),
        machines,
        table(NAMES[3], kinds, &links),
        table(NAMES[4], kinds, &wagons),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_and_names_agree() {
        let own = |s: &str| vec![s.to_string()];
        let all = tables(&own("belt"), &own("smelt"), &own("ore"));
        let name = |t: usize, c: usize| all[t - 1].cols[c].name.clone();
        assert!((1..6).all(|t| all[t - 1].name == NAMES[t - 1] && name(t, KIND) == "kind" && name(t, ONLY) == "only"));
        assert_eq!([LOAD, PAIR, FLOW].map(|c| name(BELTS, c)), ["load", "pair", "flow"]);
        assert_eq!([STATE, HAND, UNTIL, GAVE].map(|c| name(ARMS, c)), ["state", "hand", "until", "gave"]);
        assert_eq!([STATE, RECIPE, WORK, MISSING].map(|c| name(MACHINES, c)), ["state", "recipe", "work", "missing"]);
        assert_eq!([POWERED, STOCK].map(|c| name(MACHINES, c)), ["powered", "stock_ore"]);
        assert_eq!([JOINS, GOOD, AMOUNT].map(|c| name(LINKS, c)), ["joins", "good", "amount"]);
        assert_eq!(
            [TASK, GOOD, AMOUNT, CAME, LEAVES].map(|c| name(WAGONS, c)),
            ["task", "good", "amount", "came", "leaves"]
        );
    }
}
