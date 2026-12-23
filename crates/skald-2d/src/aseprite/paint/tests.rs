use super::*;
use std::io::Write as _;

/// Eine kleine Datei zusammensetzen
struct Made(Vec<u8>);
fn b16(v: &[i16]) -> Vec<u8> {
    v.iter().flat_map(|v| v.to_le_bytes()).collect()
}
fn b32(v: &[i32]) -> Vec<u8> {
    v.iter().flat_map(|v| v.to_le_bytes()).collect()
}
fn text(t: &str) -> Vec<u8> {
    [b16(&[t.len() as i16]), t.into()].concat()
}
fn chunk(kind: i16, body: &[Vec<u8>]) -> Vec<u8> {
    let body = body.concat();
    [b32(&[body.len() as i32 + 6]), b16(&[kind]), body].concat()
}
fn layer(name: &str, flags: i16, kind: i16, level: i16, blend: i16, opacity: u8) -> Vec<u8> {
    chunk(0x2004, &[b16(&[flags, kind, level, 0, 0, blend]), vec![opacity, 0, 0, 0], text(name)])
}
fn cel(layer: i16, at: [i16; 2], kind: i16, body: Vec<u8>) -> Vec<u8> {
    chunk(0x2005, &[b16(&[layer, at[0], at[1]]), vec![255], b16(&[kind, 0]), vec![0; 5], body])
}
fn packed(w: i16, h: i16, px: &[u8]) -> Vec<u8> {
    let mut z = flate2::write::ZlibEncoder::new(b16(&[w, h]), flate2::Compression::default());
    z.write_all(px).unwrap();
    z.finish().unwrap()
}
impl Made {
    fn new(w: i16, h: i16, bits: i16, frames: &[(i16, Vec<Vec<u8>>)]) -> Self {
        let mut out = [b32(&[0]), vec![0xE0, 0xA5], b16(&[frames.len() as i16, w, h, bits]), b32(&[1])].concat();
        out.resize(128, 0);
        for (time, chunks) in frames {
            let all = chunks.concat();
            out.extend(b32(&[all.len() as i32 + 16]));
            out.extend(0xF1FAu16.to_le_bytes());
            out.extend(b16(&[chunks.len() as i16, *time, 0]));
            out.extend(b32(&[chunks.len() as i32]));
            out.extend(all);
        }
        Self(out)
    }
}
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

#[test]
fn layers_groups_links_and_tags() {
    let tag = [b16(&[0, 1]), vec![0], b16(&[1]), vec![0; 10], text("run")].concat();
    let slice = [b32(&[1, 2, 0]), text("feet"), b32(&[0, 1, 1, 2, 2, 1, 2])].concat();
    let first = vec![
        layer("body", 1, 0, 0, 0, 255),
        layer("hidden", 0, 1, 0, 0, 255),
        layer("inside", 1, 0, 1, 0, 255),
        layer("Glow", 0, 0, 0, 0, 255),
        chunk(0x2018, &[b16(&[1]), vec![0; 8], tag]),
        chunk(0x2022, &[slice]),
        cel(0, [1, 1], 2, packed(1, 2, &[RED, BLUE].concat())),
        cel(2, [0, 0], 0, [b16(&[1, 1]), BLUE.to_vec()].concat()),
        cel(3, [3, 0], 0, [b16(&[1, 1]), BLUE.to_vec()].concat()),
    ];
    let m = Made::new(4, 4, 32, &[(80, first), (40, vec![cel(0, [1, 1], 1, b16(&[0]))])]);
    let p = open(&m.0, true).unwrap();
    let [Some(color), None, Some(glow)] = &p.papers else { panic!("wrong pictures") };
    assert_eq!([color.at(1, 1), color.at(1, 2), color.at(0, 0)], [RED, BLUE, [0; 4]]);
    assert_eq!([glow.at(3, 0), color.at(3, 0)], [BLUE, [0; 4]]);
    // Das zweite Bild ist mit dem ersten verbunden und auf einen Streifen beschnitten
    assert_eq!(color.at(4 + 1, 1), RED);
    assert_eq!((p.ase.cells[1], p.ase.shift[1]), ([5, 1, 1, 2], [1.0, 1.0]));
    let c = &p.ase.clips[0];
    assert_eq!((c.name.as_str(), c.once, c.frames.clone()), ("run", true, vec![(0, 0.08), (1, 0.04)]));
    assert_eq!((p.foot, p.nine), (Some([2.0, 3.0]), None));
}
#[test]
fn numbers_of_a_palette_and_half_opacity() {
    let palette = chunk(0x2019, &[b32(&[2, 0, 1]), vec![0; 8], b16(&[0]), RED.into(), b16(&[0]), BLUE.into()]);
    let first = vec![
        palette,
        layer("Background", 1 | 8, 0, 0, 0, 255),
        layer("top", 1, 0, 0, 0, 128),
        cel(0, [0, 0], 0, [b16(&[2, 1]), vec![0, 1]].concat()),
        cel(1, [0, 0], 0, [b16(&[2, 1]), vec![1, 0]].concat()),
    ];
    let p = still(&Made::new(2, 1, 8, &[(100, first)]).0).unwrap().unwrap();
    let c = p[0].as_ref().unwrap();
    // Oben ist die Nummer 0 durchsichtig, auf dem Hintergrund nicht
    assert_eq!([c.at(0, 0), c.at(1, 0)], [[127, 0, 128, 255], BLUE]);
    assert!(still(b"\x89PNG....").is_none() && open(&[0, 0, 0, 0, 0xE0, 0xA5, 1], true).is_err());
}
#[test]
fn a_sheet_out_of_one_file() {
    let tag = [b16(&[0, 1]), vec![0], b16(&[0]), vec![0; 10], text("idle")].concat();
    let first = vec![
        layer("body", 1, 0, 0, 0, 255),
        chunk(0x2018, &[b16(&[1]), vec![0; 8], tag]),
        cel(0, [0, 0], 0, [b16(&[1, 1]), RED.to_vec()].concat()),
    ];
    let m = Made::new(4, 6, 32, &[(80, first), (80, vec![])]);
    let text = "[clip.idle]\nevents = { 1 = 'blink' }";
    let read = |n: &str| match n {
        "sprites/a.toml" => Ok(text.into()),
        "sprites/a.aseprite" => Ok(m.0.clone()),
        o => anyhow::bail!("{o}"),
    };
    let s = crate::Sheet::load("a", |n| read(n).is_ok(), read).unwrap();
    assert_eq!((s.size, s.foot, s.atlas.cells.len()), ([4.0, 6.0], [2.0, 6.0], 2));
    assert_eq!((s.clips[0].frames.len(), s.clips[0].events.clone()), (2, vec![(1, "blink".to_string())]));
    assert_eq!(s.files, ["sprites/a.toml", "sprites/a.aseprite"]);
}
#[test]
fn each_layer_on_top_is_a_part() {
    let all = vec![
        layer("leg", 1, 0, 0, 0, 255),
        layer("arm", 0, 1, 0, 0, 255),
        layer("skin", 1, 0, 1, 0, 255),
        layer("glow", 0, 0, 1, 0, 255),
        cel(0, [1, 1], 2, packed(1, 2, &[RED, BLUE].concat())),
        cel(2, [2, 0], 0, [b16(&[1, 1]), RED.to_vec()].concat()),
        cel(3, [2, 0], 0, [b16(&[1, 1]), BLUE.to_vec()].concat()),
    ];
    let p = crate::aseprite::pieces(&Made::new(4, 4, 32, &[(80, all)]).0).unwrap();
    let got: Vec<_> = p.ase.pieces.iter().map(|p| (p.name.as_str(), p.rect, p.at, p.hidden)).collect();
    assert_eq!(got, [("leg", [1, 1, 1, 2], [1.0, 1.0], false), ("arm", [6, 0, 1, 1], [2.0, 0.0], true)]);
    assert_eq!(p.papers[2].as_ref().unwrap().at(6, 0), BLUE);
}
