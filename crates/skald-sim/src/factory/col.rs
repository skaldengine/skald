//! Feste Spalten der fünf Tabellen einer Fabrik. Alles, was man sieht, steht in ihnen: So zeichnet auch ein Gast, der
//! nur zuhört.
use crate::table::{Column, OWN, Table, Type};

pub const BELTS: usize = 1;
pub const ARMS: usize = 2;
pub const MACHINES: usize = 3;
/// Masten, Rohre, Schienen: alles, was nur verbindet
pub const LINKS: usize = 4;
pub const WAGONS: usize = 5;
pub const NAMES: [&str; 5] = ["belts", "arms", "machines", "links", "wagons"];

/// In allen Tabellen
pub const KIND: usize = OWN;
/// Feld: das mit den kleinsten Werten, wenn es mehrere sind
pub const CELL: usize = OWN + 1;
/// Vierteldrehungen nach links, 0 schaut nach −z
pub const TURN: usize = OWN + 2;
/// Nur diese Ware, plus eins
pub const ONLY: usize = OWN + 3;
const REST: usize = OWN + 4;

/// Bänder: vier Plätze zu je acht Bit, der erste hinten. Ware plus eins
pub const LOAD: usize = REST;
/// Je Platz zwei Bit, woher die Ware kam, siehe [`super::belts`]. Darüber, wer zuletzt an der Reihe war
pub const MOVED: usize = REST + 1;
/// Woher es Waren bekommt: 1 von hinten, 2 von links, 4 von rechts
pub const FROM: usize = REST + 2;
/// Wohin es geht: Tunnel und Weichen, siehe [`super::ways`]
pub const PAIR: usize = REST + 3;
/// So vieles ging seit der letzten Zählung hinaus
pub const PASSED: usize = REST + 4;
/// Stück je Minute
pub const FLOW: usize = REST + 5;

/// Greifer
pub const STATE: usize = REST;
/// Ware plus eins
pub const HAND: usize = REST + 1;
pub const SINCE: usize = REST + 2;
pub const UNTIL: usize = REST + 3;
pub const GAVE: usize = REST + 4;
pub const REACHES: u32 = 0;
pub const CARRIES: u32 = 1;
pub const HOLDS: u32 = 2;
pub const RETURNS: u32 = 3;
const REACHING: [&str; 4] = ["waits", "carries", "holds", "returns"];

/// Maschinen: STATE wie beim Greifer an derselben Stelle
pub const RECIPE: usize = REST + 1;
/// Sekunden im Rezept, unter null = noch nicht angefangen
pub const WORK: usize = REST + 2;
/// Anteile der letzten Minute: Arbeit, Warten auf Zutaten, Warten auf Platz
pub const BUSY: usize = REST + 3;
pub const LACK: usize = REST + 4;
pub const FULL: usize = REST + 5;
/// Ware, auf die es wartet, plus eins
pub const MISSING: usize = REST + 6;
/// Maschine: fertige Läufe. Lager: Stücke zusammen
pub const MADE: usize = REST + 7;
/// Anteil des Stroms, den es braucht und bekommt
pub const POWERED: usize = REST + 8;
/// Je Ware eine Spalte
pub const STOCK: usize = REST + 9;
/// Kein Rezept gewählt, oder ein Lager
pub const IDLE: u32 = 0;
pub const WORKS: u32 = 1;
/// Zutaten fehlen
pub const WAITS: u32 = 2;
/// Kein Platz für das, was es macht
pub const CRAMMED: u32 = 3;
/// Kein Strom
pub const DARK: u32 = 4;
/// Im Boden ist nichts mehr
pub const EMPTY: u32 = 5;
const WORKING: [&str; 6] = ["idle", "works", "waits", "full", "dark", "empty"];

/// Verbindungen: vier Bit, zu welchen Nachbarn, von vorn nach links gezählt
pub const JOINS: usize = REST;
/// Netz plus eins
pub const NET: usize = REST + 1;
/// Ware plus eins
pub const GOOD: usize = REST + 2;
pub const AMOUNT: usize = REST + 3;

/// Wagen: GOOD und AMOUNT wie bei den Rohren
pub const TASK: usize = REST;
/// Haltestelle plus eins
pub const TO: usize = REST + 1;
/// Schritt, in dem er auf dieses Feld kam, und wo er davor stand
pub const CAME: usize = REST + 4;
pub const WAS: usize = REST + 5;
/// Von welcher Seite er auf jenes davor kam
pub const WAS_BACK: usize = REST + 6;
/// Beim Laden: Schritt, in dem es weitergeht
pub const LEAVES: usize = REST + 7;
pub const ROAMS: u32 = 0;
pub const FETCHES: u32 = 1;
pub const LOADS: u32 = 2;
pub const BRINGS: u32 = 3;
pub const UNLOADS: u32 = 4;
const TASKS: [&str; 5] = ["roams", "fetches", "loads", "brings", "unloads"];

/// Was an einem Teil vor allem anderen zu sehen ist, für Gäste, die nur zuhören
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
/// Die fünf Tabellen, in der Reihenfolge ihrer Nummern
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
