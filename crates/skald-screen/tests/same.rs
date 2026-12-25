mod common;

use common::{CASES, Case, Plain, case, shape};
use skald_screen::{Size, Stage};

const MODULE: &str = "skald/ui/screen";
const KEYS: [&str; 13] = [
    "menu_down",
    "menu_down",
    "menu_right",
    "menu_ok",
    "menu_more",
    "menu_reset",
    "menu_down",
    "menu_ok",
    "menu_up",
    "menu_next",
    "menu_prev",
    "menu_down",
    "menu_back",
];

fn stage(c: &Case, by_hand: bool, size: Size) -> Stage {
    let s = Stage::new(Plain::look(), size).unwrap();
    s.add(&c.read()).unwrap();
    s.run(&c.script(by_hand, MODULE)).unwrap_or_else(|e| panic!("{}: {e}", c.name));
    s
}
fn sizes() -> [Size; 5] {
    [
        Size::new(1920, 1080),
        Size::new(1440, 1080),
        Size::new(5120, 1440),
        Size { text: 125.0, ..Size::new(1920, 1080) },
        Size { rtl: true, ..Size::new(2560, 1440) },
    ]
}

#[test]
fn a_file_and_the_same_in_luau_look_and_behave_alike() {
    for c in &CASES {
        for size in sizes() {
            let (file, hand) = (stage(c, false, size), stage(c, true, size));
            let equal = |after: &str| {
                let (a, b) = (file.frame().unwrap(), hand.frame().unwrap());
                assert_eq!(shape(&a), shape(&b), "{} {size:?} after {after}", c.name);
                assert_eq!(a.drawn, b.drawn, "{} {size:?} after {after}", c.name);
                assert_eq!(file.calls(), hand.calls(), "{} {size:?} after {after}", c.name);
                a.blocks.len()
            };
            assert!(equal("opening") > 3);
            for (i, k) in KEYS.iter().enumerate() {
                file.press(k).unwrap();
                hand.press(k).unwrap();
                equal(&format!("{k}, key {}", i + 1));
            }
        }
    }
}
#[test]
fn a_controller_reaches_everything_in_the_order_of_the_places() {
    let c = case("stall");
    let s = Stage::new(Plain::look(), Size::new(1920, 1080)).unwrap();
    s.show(&c.read(), &c.values()).unwrap();
    let chosen = || s.frame().unwrap().chosen().map(String::from);
    assert_eq!(chosen().as_deref(), Some("stall/buy"));
    s.press("menu_ok").unwrap();
    assert_eq!(s.calls().iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["buy"]);
    let mut values = c.values();
    values.insert("poor".into(), true.into());
    values.insert("coins".into(), 1.into());
    s.values(&values).unwrap();
    assert_eq!(chosen().as_deref(), Some("stall/leave"));
    let frame = s.frame().unwrap();
    assert_eq!(frame.find("stall/purse/coins").unwrap().text.as_deref(), Some("Coins: 1"));
    assert!(frame.find("stall/buy").unwrap().disabled);
    s.press("menu_ok").unwrap();
    assert!(s.frame().unwrap().blocks.is_empty());
}
#[test]
fn a_row_of_a_list_gives_its_entry_to_the_function() {
    let c = case("chest");
    let s = Stage::new(Plain::look(), Size::new(1920, 1080)).unwrap();
    s.show(&c.read(), &c.values()).unwrap();
    let down = || s.press("menu_down").unwrap();
    down();
    assert_eq!(s.frame().unwrap().chosen(), Some("chest/things/all/thing:lamp"));
    s.press("menu_ok").unwrap();
    let calls = s.calls();
    assert_eq!((calls[0].name.as_str(), calls[0].args[0]["title"].as_str()), ("take", Some("Oil lamp")));
    assert_eq!(calls[0].args[1], 3);
    (0..3).for_each(|_| down());
    let f = s.frame().unwrap();
    assert_eq!(f.chosen(), Some("chest/things/all/thing:coat"));
    let (row, window) = (f.rect("chest/things/all/thing:coat").unwrap(), f.rect("chest/things").unwrap());
    assert!(row[1] >= window[1] && row[1] + row[3] <= window[1] + window[3] + 1.0, "{row:?} in {window:?}");
}
