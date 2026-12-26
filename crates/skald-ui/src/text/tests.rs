use super::*;

fn bare() -> Kit {
    let old = Font::parse(include_str!("../../../../assets/font.json")).unwrap();
    let desc = toml::from_str("[style.gold]\ncolor = [1, 0.8, 0.2, 1]\n[style.klein]\nsize = 11").unwrap();
    Kit { desc: KitDesc::on_standard(desc), ..Kit::bare(old) }
}
#[test]
fn wraps_and_balances() {
    let k = bare();
    let s = k.style("").unwrap();
    let t = "Three nights I have walked, and the wood is running out again.";
    let one = k.layout(t, &s, Flow::default());
    assert_eq!(one.lines.len(), 1);
    let max = one.w * 0.7;
    let full = k.layout(t, &s, Flow { max, ..Default::default() });
    let even = k.layout(t, &s, Flow { max, even: true, ..Default::default() });
    assert_eq!((full.lines.len(), even.lines.len()), (2, 2));
    assert!(full.lines.iter().all(|w| *w <= max));
    assert!((even.lines[0] - even.lines[1]).abs() < (full.lines[0] - full.lines[1]).abs());
    assert_eq!(one.count, t.len() as u32);
}
#[test]
fn a_text_with_spacing_fits_into_its_own_width() {
    let k = bare();
    for style in ["title", "heading", "button", "caption"] {
        let s = k.style(style).unwrap();
        let one = k.layout("Buy bread for 2", &s, Flow::default());
        let again = k.layout("Buy bread for 2", &s, Flow { max: one.w + 0.5, ..Default::default() });
        assert_eq!((again.lines.len(), again.h), (1, one.h), "{style}");
        let less = k.layout("Buy bread for 2", &s, Flow { max: one.w - 1.0, ..Default::default() });
        assert_eq!(less.lines.len(), 2, "{style}");
        assert!(less.lines.iter().all(|w| *w <= one.w - 1.0), "{style}");
    }
}
#[test]
fn styles_change_inside_the_text() {
    let k = bare();
    let l = k.layout("a <gold>b</gold> <klein>c</>", &k.style("").unwrap(), Flow::default());
    let of = |n: u32| &l.styles[l.glyphs.iter().find(|g| g.nth == n).unwrap().style as usize];
    assert_eq!((of(0).color[2], of(2).color[2]), (1.0, 0.2));
    assert_eq!(of(4).size, 11.0);
    assert!(k.style("silber").unwrap_err().to_string().contains(", klein"));
}
#[test]
fn what_fits_on_no_sheet_stays_empty() {
    let desc = toml::from_str("[icon]\ntall = 'M0 0 L24 0 L24 900 L0 900 Z'\nflag = 'M0 0 L24 0 L24 24 Z'").unwrap();
    let k = Kit { desc: KitDesc::on_standard(desc), ..bare() };
    let key = |n: &str| (atlas::ICONS, k.icon(n).unwrap());
    let mut a = k.atlas.lock().unwrap();
    a.need(&k, [key("tall"), key("flag")].into_iter());
    assert!(a.get(key("tall")).is_none() && a.get(key("flag")).is_some());
}
#[test]
fn what_was_drawn_ahead_is_set_only_once() {
    let desc = toml::from_str("[icon]\nflag = 'M0 0 L24 0 L24 24 Z'").unwrap();
    let k = Kit { desc: KitDesc::on_standard(desc), ..bare() };
    let key = (atlas::ICONS, k.icon("flag").unwrap());
    let todo = k.atlas.lock().unwrap().missing([key, key].into_iter());
    assert_eq!(todo, [key]);
    let (first, late) = (k.draw_ahead(&todo), k.draw_ahead(&todo));
    let mut a = k.atlas.lock().unwrap();
    assert!(a.set(&k, first) && a.missing([key].into_iter()).is_empty());
    let uv = a.get(key).unwrap().uv;
    assert!(a.set(&k, late));
    assert_eq!(a.get(key).unwrap().uv, uv);
}
#[test]
fn nobody_can_type_a_placeholder() {
    let k = bare();
    let l = k.layout("a\u{fffc}b <icon:star>\u{fffc}", &k.style("").unwrap(), Flow::default());
    assert_eq!((l.glyphs.iter().filter(|g| g.is_object()).count(), l.objects.len()), (1, 1));
}
#[test]
fn words_too_long_break_in_the_middle() {
    let k = bare();
    let l = k.layout("AAAAAAAAAAAAAAAAAAAA", &k.style("").unwrap(), Flow { max: 100.0, ..Default::default() });
    assert!(l.lines.len() > 1 && l.lines.iter().all(|w| *w <= 100.01), "{:?}", l.lines);
}
