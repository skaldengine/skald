use super::*;
use std::time::Instant;

fn game(names: impl Iterator<Item = String>) -> String {
    names.map(|n| format!("{n} = '0'\n")).collect()
}

#[test]
fn a_list_made_to_take_forever_ends_with_a_sentence() {
    let (birds, holes) = (13, 12);
    let mut list = String::new();
    for bird in 0..birds {
        for hole in 0..holes {
            list += &format!("bird_{bird} 0.{hole}.0 hole_{hole}@{}\n", bird + 1);
        }
    }
    for hole in 0..holes {
        for bird in 0..birds {
            list += &format!("hole_{hole} {}.0.0\n", bird + 1);
        }
    }
    let c = case(&game((0..birds).map(|b| format!("bird_{b}"))), &list);
    let start = Instant::now();
    c.says(
        "the search for versions that go together was given up, there are too many ways to try. Ask for newer versions \
         in [packages] of game.toml, then fewer are left",
    );
    assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
}
#[test]
fn a_conflict_behind_many_free_choices_is_found_at_once() {
    let mut list = "zz_a 0.1.0 zz_c@1\nzz_b 0.1.0 zz_c@2\nzz_c 1.0.0\nzz_c 2.0.0\n".to_string();
    for i in 0..30 {
        for v in 0..20 {
            list += &format!("free_{i} 0.{v}.0\n");
        }
    }
    let names = (0..30).map(|i| format!("free_{i}")).chain(["zz_a".into(), "zz_b".into()]);
    case(&game(names), &list)
        .says("zz_b needs zz_c 2, but zz_a needs zz_c 1. Remove one of them or wait for a newer zz_a");
}
#[test]
fn a_chain_without_end_is_cut() {
    let list: String = (0..5000).map(|i| format!("p{i} 1.0.0 p{}@1\n", i + 1)).collect();
    case("p0 = '1'", &list).says("the packages of this game need more than 256 others, that cannot be right");
    let wide: String = (0..5000).map(|i| format!(" p{i}@1")).collect();
    case("a = '1'", &format!("a 1.0.0{wide}"))
        .says("the packages of this game need more than 256 others, that cannot be right");
    let list: String = (0..200).map(|i| format!("p{i} 1.0.0 p{}@1\n", (i + 1) % 200)).collect();
    assert_eq!(case("p0 = '1'", &list).choose().unwrap().lock.package.len(), 200);
}

struct Dice(u64);
impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % sides
    }
}
fn suits(c: &Case, have: &[Option<Version>]) -> bool {
    let name = |i: usize| format!("p{i}");
    let takes = |name: &str, wish: &Wish| {
        let i: usize = name[1..].parse().unwrap();
        have.get(i).copied().flatten().is_some_and(|v| wish.takes(v))
    };
    let asked = c.game.iter().all(|(n, a)| matches!(a, Asked::Listed { version, .. } if takes(n, version)));
    asked
        && have.iter().enumerate().filter_map(|(i, v)| Some((name(i), (*v)?))).all(|(n, v)| {
            let listed = c.lists["skald"].get(&n).unwrap();
            listed.versions.iter().find(|p| p.version == v).unwrap().needs.iter().all(|(n, w)| takes(n, w))
        })
}
fn any_way(c: &Case, have: &mut Vec<Option<Version>>, names: usize) -> bool {
    if have.len() == names {
        return suits(c, have);
    }
    let all = c.lists["skald"].get(&format!("p{}", have.len())).map(|l| l.versions.clone()).unwrap_or_default();
    std::iter::once(None).chain(all.iter().map(|v| Some(v.version))).any(|v| {
        have.push(v);
        let found = any_way(c, have, names);
        have.pop();
        found
    })
}
#[test]
fn the_search_finds_a_way_exactly_when_there_is_one() {
    let (mut dice, names) = (Dice(7), 5);
    let mut counts = [0, 0];
    for round in 0..600 {
        let mut list = String::new();
        for p in 0..names {
            for v in ["1.0.0", "1.1.0", "2.0.0"] {
                if dice.roll(5) == 0 {
                    continue;
                }
                list += &format!("p{p} {v}");
                for other in (0..names).filter(|o| *o != p) {
                    if dice.roll(5) < 2 {
                        list += &format!(" p{other}@{}", ["1", "1.1", "2"][dice.roll(3) as usize]);
                    }
                }
                list.push('\n');
            }
        }
        let wishes = ["1", "1.1", "2"].map(|w| format!("'{w}'"));
        let game = format!("p0 = {}\np1 = {}", wishes[dice.roll(3) as usize], wishes[dice.roll(3) as usize]);
        let c = case(&game, &list);
        let first = c.lists["skald"].get("p2").map(|p| p.versions[0].version);
        let c = match first {
            Some(version) if round % 2 == 0 => c.locked(&format!("p2 {version}")),
            _ => c,
        };
        let there = any_way(&c, &mut vec![], names as usize);
        counts[there as usize] += 1;
        match c.choose() {
            Ok(choice) => {
                let have: Vec<_> = (0..names).map(|p| Some(choice.lock.get(&format!("p{p}"))?.version)).collect();
                assert!(there && suits(&c, &have), "{game}\n{list}");
            }
            Err(e) => assert!(!there, "{e}\n{game}\n{list}"),
        }
    }
    assert!(counts[0] > 50 && counts[1] > 50, "{counts:?}");
}
