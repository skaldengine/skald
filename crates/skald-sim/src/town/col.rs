//! Feste Spalten der drei Tabellen einer Stadt und was in ihnen steht.
use crate::table::{Column, OWN, Table, Type};

pub const PEOPLE: usize = 1;
pub const HOUSES: usize = 2;
pub const CARTS: usize = 3;

/// Für alle, die unterwegs sein können, an derselben Stelle: das Haus, in dem sie sind oder zu dem sie gehen
pub const PLACE: usize = OWN;
/// Schritt, in dem etwas geschieht
pub const UNTIL: usize = OWN + 1;
/// Kante plus eins. 0 = in einem Haus, [`DIRECT`] = ohne Straße quer hinüber
pub const EDGE: usize = OWN + 2;
pub const FROM: usize = OWN + 3;
pub const TO: usize = OWN + 4;
/// Schritt, in dem dieses Stück Weg begann
pub const SINCE: usize = OWN + 5;
pub const PREV: usize = OWN + 6;
pub const NEXT: usize = OWN + 7;
pub const DIRECT: u32 = u32::MAX;
/// Das Haus, aus dem dieser Weg kam
pub const OUT: usize = OWN + 8;
const TRAVEL: usize = OWN + 9;

/// Menschen
pub const HOME: usize = TRAVEL;
pub const JOB: usize = TRAVEL + 1;
pub const DOING: usize = TRAVEL + 2;
/// Bedürfnis, um das es geht, plus eins
pub const WHY: usize = TRAVEL + 3;
/// Bis zu diesem Schritt am Ziel bleiben
pub const STAY: usize = TRAVEL + 4;
/// Schritt der Ankunft, für den Lohn
pub const CAME: usize = TRAVEL + 5;
pub const MONEY: usize = TRAVEL + 6;
pub const MOOD: usize = TRAVEL + 7;
pub const SICK: usize = TRAVEL + 8;
pub const SICK_UNTIL: usize = TRAVEL + 9;
pub const IMMUNE: usize = TRAVEL + 10;
/// Tage ohne etwas, ohne das man stirbt
pub const STARVED: usize = TRAVEL + 11;
/// Zufällige Zahl fürs Leben: Aussehen, Straßenseite, Eigenheiten
pub const LUCK: usize = TRAVEL + 12;
pub const NEEDS: usize = TRAVEL + 13;

pub const AT_HOME: u32 = 0;
pub const WORKS: u32 = 1;
pub const SLEEPS: u32 = 2;
pub const VISITS: u32 = 3;
pub const SHOPS: u32 = 4;
pub const ILL: u32 = 5;
pub const LEARNS: u32 = 6;
pub const STROLLS: u32 = 7;
pub const FIGHTS: u32 = 8;
const DOINGS: [&str; 9] = ["home", "work", "sleep", "visit", "shop", "ill", "learn", "stroll", "fire"];

/// Häuser
pub const KIND: usize = OWN;
/// Stück Straße plus eins
pub const SEG: usize = OWN + 1;
pub const AT: usize = OWN + 2;
pub const CASH: usize = OWN + 3;
pub const SERVED: usize = OWN + 4;
pub const RESIDENTS: usize = OWN + 5;
pub const STAFF: usize = OWN + 6;
pub const PRESENT: usize = OWN + 7;
pub const VISITORS: usize = OWN + 8;
pub const BURNING: usize = OWN + 9;
pub const DAMAGE: usize = OWN + 10;
pub const VALUE: usize = OWN + 11;
/// Rezept plus eins
pub const RECIPE: usize = OWN + 12;
/// Anteil der möglichen Arbeit, der geschafft wird
pub const BUSY: usize = OWN + 13;
/// Tage, an denen kein Geld da war
pub const BROKE: usize = OWN + 14;
/// So viele Leute möchte das Haus beschäftigen
pub const WANTS: usize = OWN + 15;
pub const LOOK: usize = OWN + 16;
/// Bis zu diesem Schritt ist schon jemand einkaufen
pub const SHOPPER: usize = OWN + 17;
/// 1 = von selbst in einer Zone entstanden
pub const GROWN: usize = OWN + 18;
/// Leute auf dem Weg zu einem Besuch hierher
pub const COMING: usize = OWN + 19;
pub const STOCK: usize = OWN + 20;

/// Karren
pub const OWNER: usize = TRAVEL;
pub const TASK: usize = TRAVEL + 1;
pub const SELLER: usize = TRAVEL + 2;
pub const BUYER: usize = TRAVEL + 3;
/// Ware plus eins
pub const GOOD: usize = TRAVEL + 4;
pub const AMOUNT: usize = TRAVEL + 5;
pub const IDLE: u32 = 0;
pub const FETCH: u32 = 1;
pub const LOAD: u32 = 2;
pub const BRING: u32 = 3;
pub const UNLOAD: u32 = 4;
pub const BACK: u32 = 5;
const TASKS: [&str; 6] = ["idle", "fetch", "load", "bring", "unload", "back"];

fn add(t: &mut Table, name: &str, kind: Type) {
    t.add(Column::new(name, kind).fixed());
}
fn choice(all: &[&str]) -> Type {
    Type::Choice(all.iter().map(|s| s.to_string()).collect())
}
fn travel(t: &mut Table) {
    add(t, "place", Type::Ref(HOUSES));
    add(t, "until", Type::Whole);
    add(t, "edge", Type::Whole);
    add(t, "from", Type::Number);
    add(t, "to", Type::Number);
    ["since", "prev", "next"].iter().for_each(|n| add(t, n, Type::Whole));
    add(t, "out", Type::Ref(HOUSES));
}
pub fn people(sick: &[String], needs: &[String]) -> Table {
    let mut t = Table::new("people");
    travel(&mut t);
    add(&mut t, "home", Type::Ref(HOUSES));
    add(&mut t, "job", Type::Ref(HOUSES));
    add(&mut t, "doing", choice(&DOINGS));
    ["why", "stay", "came"].iter().for_each(|n| add(&mut t, n, Type::Whole));
    t.add(Column::new("money", Type::Number).fixed());
    t.add(Column::new("mood", Type::Number).starts(0.7));
    let mut all = vec!["healthy"];
    all.extend(sick.iter().map(|s| &s[..]));
    add(&mut t, "sick", choice(&all));
    ["sick_until", "immune_until"].iter().for_each(|n| add(&mut t, n, Type::Whole));
    add(&mut t, "starved", Type::Number);
    add(&mut t, "luck", Type::Whole);
    for n in needs {
        t.add(Column::new(n, Type::Number).starts(0.8));
    }
    t
}
pub fn houses(kinds: &[String], goods: &[String]) -> Table {
    let mut t = Table::new("buildings");
    add(&mut t, "kind", choice(&kinds.iter().map(|k| &k[..]).collect::<Vec<_>>()));
    add(&mut t, "street", Type::Whole);
    ["street_at", "cash"].iter().for_each(|n| add(&mut t, n, Type::Number));
    t.add(Column::new("served", Type::Number).starts(1.0).fixed());
    ["residents", "staff", "present", "visitors"].iter().for_each(|n| add(&mut t, n, Type::Whole));
    ["burning", "damage", "value"].iter().for_each(|n| add(&mut t, n, Type::Number));
    add(&mut t, "recipe", Type::Whole);
    add(&mut t, "busy", Type::Number);
    ["broke", "wanted", "look", "shopper", "grown", "coming"].iter().for_each(|n| add(&mut t, n, Type::Whole));
    for part in ["stock", "coming", "held"] {
        goods.iter().for_each(|g| add(&mut t, &format!("{part}_{g}"), Type::Number));
    }
    t
}
pub fn carts() -> Table {
    let mut t = Table::new("carts");
    travel(&mut t);
    add(&mut t, "owner", Type::Ref(HOUSES));
    add(&mut t, "task", choice(&TASKS));
    ["seller", "buyer"].iter().for_each(|n| add(&mut t, n, Type::Ref(HOUSES)));
    add(&mut t, "good", Type::Whole);
    add(&mut t, "amount", Type::Number);
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_stand_where_the_numbers_say() {
        let p = people(&["fever".into()], &["food".into()]);
        for (c, n) in [
            (PLACE, "place"),
            (NEXT, "next"),
            (OUT, "out"),
            (HOME, "home"),
            (MONEY, "money"),
            (LUCK, "luck"),
            (NEEDS, "food"),
        ] {
            assert_eq!(p.col(n), Some(c));
        }
        let h = houses(&["mill".into()], &["grain".into(), "flour".into()]);
        for (c, n) in [(KIND, "kind"), (SERVED, "served"), (DAMAGE, "damage"), (RECIPE, "recipe"), (GROWN, "grown")] {
            assert_eq!(h.col(n), Some(c));
        }
        assert_eq!((h.col("stock_grain"), h.col("held_flour")), (Some(STOCK), Some(STOCK + 5)));
        let c = carts();
        assert_eq!((c.col("owner"), c.col("amount")), (Some(OWNER), Some(AMOUNT)));
    }
}
