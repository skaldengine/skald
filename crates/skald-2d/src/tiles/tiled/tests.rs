use super::*;
use crate::tiles::{Shape, solids};

fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = std::io::Cursor::new(vec![]);
    image::RgbaImage::new(w, h).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}
/// Karte aus einem Stück Text, der Satz `a` liegt daneben
fn load(map: &str, set: &str) -> Tiled {
    let read = |n: &str| match n {
        "maps/m.tmj" => Ok(map.as_bytes().to_vec()),
        "tiles/a.tsj" => Ok(set.as_bytes().to_vec()),
        "maps/coin.tj" => Ok(br#"{"type":"template","object":{"class":"coin","width":16,"height":16}}"#.to_vec()),
        "tiles/a.png" => Ok(png(32, 16)),
        "tiles/tree.png" => Ok(png(20, 40)),
        o => bail!("{o}"),
    };
    let t = Tiled::load("maps/m.tmj", Vec2::ZERO, 16.0, &read).unwrap();
    let mut have: Vec<String> = t.things.iter().map(|t| t.class.clone()).collect();
    have.sort();
    have.dedup();
    assert_eq!(Tiled::classes("maps/m.tmj", &read).unwrap(), have);
    t
}
const SET: &str = r#"{"name":"a","image":"a.png","tilewidth":16,"tileheight":16,"tiles":[
    {"id":0,"properties":[{"name":"solid","value":true}]},{"id":1,"properties":[{"name":"solid","value":"/"}]}]}"#;

#[test]
fn a_small_map_with_an_object() {
    let map = r#"{"orientation":"orthogonal","infinite":false,"width":2,"height":2,"tilewidth":16,"tileheight":16,
        "tilesets":[{"firstgid":1,"source":"../tiles/a.tsj"}],"layers":[
        {"type":"tilelayer","name":"main","width":2,"height":2,"data":[0,2147483650,1,1]},
        {"type":"objectgroup","name":"o","objects":[{"class":"coin","name":"c","x":16,"y":0,"width":16,"height":16}]}]}"#;
    let t = load(map, SET);
    let m = &t.layers[0].map;
    assert_eq!(m.solid(0, 0), Some((Shape::Full, false)));
    // Gespiegelt aufgestellt: Die Schräge fällt nach rechts
    assert_eq!(m.solid(1, 1), Some((Shape::Slope(1.0, 0.0), false)));
    assert_eq!((solids(m).len(), t.things[0].pos), (2, Vec2::new(1.5, 1.0)));
    assert_eq!(t.files, ["maps/m.tmj", "tiles/a.tsj", "tiles/a.png"]);
}
#[test]
fn a_map_without_borders_groups_and_templates() {
    let map = r#"{"orientation":"orthogonal","infinite":true,"width":2,"height":2,"tilewidth":16,"tileheight":16,
        "tilesets":[{"firstgid":1,"source":"../tiles/a.tsj"}],"layers":[
        {"type":"group","offsety":-16,"layers":[{"type":"tilelayer","name":"main","chunks":[
            {"x":-2,"y":0,"width":2,"height":1,"data":[1,0]},{"x":0,"y":1,"width":1,"height":1,"data":[1]}]}]},
        {"type":"objectgroup","name":"o","objects":[{"template":"coin.tj","x":0,"y":0}]}]}"#;
    let t = load(map, SET);
    let m = &t.layers[0].map;
    // Von Spalte -2 bis 0 und Reihe 0 bis 1
    assert_eq!((m.w, m.h, m.pos), (3, 2, Vec2::new(0.0, 1.0)));
    assert_eq!([m.at(0, 1).tile, m.at(1, 1).tile, m.at(2, 0).tile], [1, 0, 1]);
    assert_eq!(t.things[0].pos, Vec2::new(2.5, 1.0));
}
#[test]
fn single_pictures_on_rhombs() {
    let map = r#"{"orientation":"isometric","width":2,"height":2,"tilewidth":16,"tileheight":8,
        "tilesets":[{"firstgid":1,"source":"../tiles/a.tsj"}],"layers":[
        {"type":"tilelayer","name":"main","width":2,"height":2,"data":[4,0,0,0]},
        {"type":"objectgroup","name":"o","objects":[{"class":"coin","x":8,"y":8}]}]}"#;
    let set = r#"{"name":"a","tilewidth":20,"tileheight":40,"tiles":[{"id":3,"image":"tree.png",
        "objectgroup":{"objects":[{"x":4,"y":30,"width":6,"height":6}]}}]}"#;
    let t = load(map, set);
    let m = &t.layers[0].map;
    // Die hinterste Zelle liegt oben in der Mitte, das Objekt an ihrer unteren Ecke
    assert_eq!((m.at(0, 1).tile, m.middle(0, 1)), (4, Vec2::new(1.0, 0.75)));
    assert_eq!((m.solid(0, 1), t.things[0].pos), (Some((Shape::Full, false)), Vec2::new(1.0, 0.5)));
    // 20 Punkte breit auf 16: Tiled stellt das Bild links an, 40 hoch
    assert_eq!(m.look, [Vec2::new(0.625, 1.25), Vec2::new(0.125, 1.0)]);
    assert_eq!(m.set.size, [20, 40]);
}
#[test]
fn a_picture_that_got_smaller_is_an_error() {
    let map = r#"{"orientation":"orthogonal","width":1,"height":1,"tilewidth":16,"tileheight":16,
        "tilesets":[{"firstgid":1,"source":"../tiles/a.tsj"}],"layers":[
        {"type":"tilelayer","name":"main","width":1,"height":1,"data":[3]}]}"#;
    let read = |n: &str| match n {
        "maps/m.tmj" => Ok(map.as_bytes().to_vec()),
        "tiles/a.tsj" => Ok(SET.as_bytes().to_vec()),
        "tiles/a.png" => Ok(png(32, 16)),
        o => bail!("{o}"),
    };
    let e = Tiled::load("maps/m.tmj", Vec2::ZERO, 16.0, &read).unwrap_err();
    assert!(format!("{e:#}").contains("layer 'main': the map uses picture 2 of the tile set 'a'"), "{e:#}");
}
