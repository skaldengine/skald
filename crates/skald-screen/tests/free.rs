mod common;

use common::{Plain, wrongs};
use skald_screen::{Change, Frame, Screen, Size, arrange, change, read};
use toml::{Table, Value};

const TEXT: &str = r#"
[[block]]
name = "a"
kind = "row"
w = 1400
h = 500
pad = 10
gap = 20
align = "center"

[[block]]
name = "a/left"
kind = "column"
w = 260
gap = 8
align = "stretch"

[[block]]
name = "a/left/title"
kind = "text"
text = "A title of some words"

[[block]]
name = "a/left/go"
kind = "button"
text = "Go"

[[block]]
name = "a/mid"
kind = "column"
w = "grow"
h = "grow"
gap = 8
align = "center"

[[block]]
name = "a/mid/picture"
kind = "image"
image = "wood"

[[block]]
name = "a/mid/line"
kind = "rule"
w = "grow"

[[block]]
name = "a/mid/half"
kind = "text"
w = "50%"
text = "Words that need more than one line in this place"

[[block]]
name = "a/mid/rest"
kind = "fill"

[[block]]
name = "a/mid/foot"
kind = "text"
text = "Foot"

[[block]]
name = "a/grid"
kind = "grid"
w = 240
gap = 6

[[block]]
name = "a/grid/one"
kind = "button"
text = "One"

[[block]]
name = "a/grid/two"
kind = "text"
text = "Two"

[[block]]
name = "a/grid/three"
kind = "space"
h = 30

[[block]]
name = "a/word"
kind = "text"
text = "This text takes what is left and breaks"
"#;

fn laid(s: &Screen, size: Size) -> Frame {
    arrange(s, &Table::new(), Plain::look(), size).unwrap()
}
fn with(name: &str, all: Vec<(&str, Value)>) -> Screen {
    let set = |(key, value): (&str, Value)| Change::Set { block: name.into(), key: key.into(), value: Some(value) };
    let all: Vec<Change> = all.into_iter().map(set).collect();
    read("screens/a.toml", &change("screens/a.toml", TEXT, &all).unwrap()).unwrap()
}
fn tenth(v: f64) -> Value {
    ((v * 10.0).round() / 10.0).into()
}

#[test]
fn a_block_that_becomes_free_moves_nothing() {
    let plain = read("screens/a.toml", TEXT).unwrap();
    let wide = Size::new(1920, 1080);
    for size in [wide, Size { text: 130.0, ..Size::new(2560, 1080) }, Size { rtl: true, ..wide }] {
        let before = laid(&plain, size);
        for b in &plain.blocks[1..] {
            let [x, y, w, h] = before.rect(&b.name).unwrap();
            let k = size.text / 100.0;
            let left = if size.rtl { size.units() - x - w } else { x };
            let room = Value::Array(vec![tenth(w / k), tenth(h / k)]);
            let free = vec![("anchor", "top left".into()), ("x", tenth(left / k)), ("y", tenth(y / k)), ("room", room)];
            let after = laid(&with(&b.name, free), size);
            assert_eq!(before.blocks.len(), after.blocks.len());
            for (old, new) in before.blocks.iter().zip(&after.blocks) {
                let (was, is) = (old.rect.unwrap(), new.rect.unwrap());
                let far = was.iter().zip(is).map(|(a, b)| (a - b).abs());
                let far = far.fold(0.0, f64::max);
                assert!(far < 0.3, "{} free, {} moves: {:?} {:?} {size:?}", b.name, old.id, old.rect, new.rect);
            }
            assert!(after.find(&b.name).unwrap().free && !after.find("a").unwrap().free);
        }
    }
}
#[test]
fn a_free_block_keeps_its_distance_from_its_corner() {
    let free = |anchor: &str, x: i64, y: i64| {
        with("a/grid/three", vec![("w", 50.into()), ("anchor", anchor.into()), ("x", x.into()), ("y", y.into())])
    };
    let at = |s: &Screen, size| laid(s, size).rect("a/grid/three").unwrap().map(f64::round);
    let (small, wide) = (Size::new(1440, 1080), Size::new(3840, 1080));
    let corner = free("bottom right", -20, -40);
    assert_eq!(at(&corner, small), [1370.0, 1010.0, 50.0, 30.0]);
    assert_eq!(at(&corner, wide), [3770.0, 1010.0, 50.0, 30.0]);
    assert_eq!(at(&corner, Size { rtl: true, ..wide }), [20.0, 1010.0, 50.0, 30.0]);
    assert_eq!(at(&corner, Size { text: 200.0, ..wide }), [3700.0, 940.0, 100.0, 60.0]);
    let middle = free("center", 100, 0);
    assert_eq!(at(&middle, small), [795.0, 525.0, 50.0, 30.0]);
    assert_eq!(at(&middle, wide), [1995.0, 525.0, 50.0, 30.0]);
    assert!(wrongs(&laid(&corner, wide)).iter().all(|w| w.0 != "a/grid/three"));
}
#[test]
fn without_room_the_neighbours_close_the_gap() {
    let size = Size::new(1920, 1080);
    let plain = laid(&read("screens/a.toml", TEXT).unwrap(), size);
    let free = laid(&with("a/left/title", vec![("anchor", "top".into())]), size);
    let height = |f: &Frame, name: &str| f.rect(name).unwrap()[3];
    let less = height(&plain, "a/left") - height(&free, "a/left");
    assert!((less - height(&plain, "a/left/title") - 8.0).abs() < 0.1, "{less}");
    assert_eq!(free.rect("a/left/go").unwrap()[1], free.rect("a/left").unwrap()[1]);
}
#[test]
fn a_gap_that_closes_on_small_screens_leaves_the_neighbour_one_line() {
    let guide = include_str!("../../../docs/en/screens.md").replace("\r\n", "\n");
    let start = guide.find("[[block]]\nname = \"foot/start\"").unwrap();
    let own = guide[start..].split("```").next().unwrap();
    let row = "[[block]]\nname = \"foot\"\nkind = \"row\"\nw = 440\ngap = 14\n\n\
               [[block]]\nname = \"foot/back\"\nkind = \"button\"\nw = \"grow\"\ntext = \"Back to the garage\"\n\n";
    let narrow = own.lines().find(|l| l.starts_with("narrow")).unwrap();
    let rects = |own: &str, size: Size| {
        let f = laid(&read("screens/a.toml", &format!("{row}{own}")).unwrap(), size);
        ["foot/back", "foot/start"].map(|name| f.rect(name).unwrap())
    };
    let (wide, phone) = (Size::new(1920, 1080), Size::new(1080, 2400));
    let [back, start] = rects(own, phone);
    let [tight, _] = rects(&own.replace(narrow, ""), phone);
    assert!(back[2] > 420.0 && tight[2] < 220.0, "{back:?} {tight:?}");
    assert!(back[3] < tight[3] - 20.0, "{back:?} {tight:?}");
    assert!((start[2] - 213.0).abs() < 0.1 && start[3] < tight[3] - 20.0, "{start:?}");
    assert_eq!(rects(own, wide), rects(&own.replace(narrow, ""), wide));
}
#[test]
fn the_outermost_block_is_placed_by_the_screen() {
    let error = read("screens/a.toml", &TEXT.replacen("kind = \"row\"", "kind = \"row\"\nanchor = \"top\"", 1));
    assert!(error.unwrap_err().to_string().contains("its anchor belongs into [screen]"));
}
