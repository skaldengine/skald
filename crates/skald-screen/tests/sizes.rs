mod common;

use common::{CASES, Plain, case, screens, wrongs};
use skald_screen::{Size, Wrong, arrange, read};
use toml::Table;

#[test]
fn everything_fits_on_ten_screens_with_large_text_and_mirrored() {
    for c in &CASES {
        let (screen, values) = (c.read(), c.values());
        for (name, size) in screens() {
            for (text, rtl) in [(100.0, false), (150.0, false), (150.0, true)] {
                let frame = arrange(&screen, &values, Plain::look(), Size { text, rtl, ..size }).unwrap();
                let bad: Vec<String> = frame.troubles().iter().map(|t| t.to_string()).collect();
                assert!(bad.is_empty(), "{} on a {name} with text of {text} %: {bad:?}", c.name);
            }
        }
    }
}
#[test]
fn anchors_and_shares_follow_the_screen() {
    let c = case("hud");
    for (name, size) in screens() {
        let f = arrange(&c.read(), &c.values(), Plain::look(), size).unwrap();
        let [x, y, w, h] = f.rect("hud").unwrap();
        let near = |a: f64, b: f64| assert!((a - b).abs() < 0.01, "{name}: {a} instead of {b}");
        near(x, 40.0);
        near(x + w, size.units() - 40.0);
        near(y + h, 1040.0);
        let ammo = f.rect("hud/ammo").unwrap();
        near(ammo[0] + ammo[2], size.units() - 40.0);
    }
}
#[test]
fn narrow_values_count_for_small_screens_and_large_text() {
    let c = case("chest");
    let foot = |size| {
        let f = arrange(&c.read(), &c.values(), Plain::look(), size).unwrap();
        f.find("chest/foot").unwrap().kind.clone()
    };
    assert_eq!(foot(Size::new(1920, 1080)), "row");
    assert_eq!(foot(Size { text: 200.0, ..Size::new(1920, 1080) }), "column");
    assert_eq!(foot(Size::new(1080, 2400)), "column");
}
#[test]
fn what_does_not_fit_is_named() {
    let text = "[[block]]\nname = \"box\"\nkind = \"column\"\nw = 600\nh = 60\n
[[block]]\nname = \"box/word\"\nkind = \"text\"\nwrap = false\nw = 100\ntext = \"Much too long for this place\"\n
[[block]]\nname = \"box/high\"\nkind = \"space\"\nh = 200\n";
    let s = read("screens/x.toml", text).unwrap();
    let f = arrange(&s, &Table::new(), Plain::look(), Size::new(1080, 2400)).unwrap();
    let bad = wrongs(&f);
    for (id, what) in [("box", Wrong::Outside), ("box/word", Wrong::Cut), ("box/high", Wrong::Sticks)] {
        assert!(bad.contains(&(id.into(), what)), "{id} {what:?} in {bad:?}");
    }
}
