use super::*;
use crate::tiles::open;
use anyhow::bail;

fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = std::io::Cursor::new(vec![]);
    image::RgbaImage::new(w, h).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}
const WORLD: &str = r#"{"worldLayout":"Free","defs":{
    "layers":[{"uid":1,"intGridValues":[{"value":1,"identifier":"Wall"},{"value":2,"identifier":null}]}],
    "tilesets":[{"uid":7,"identifier":"Cave","relPath":"../tiles/cave.png","pxWid":32,"tileGridSize":16,
        "spacing":0,"padding":0,"enumTags":[{"enumValueId":"One_way","tileIds":[1]}]}]},
    "levels":[
    {"identifier":"A","worldX":0,"worldY":0,"pxWid":32,"pxHei":32,"layerInstances":[
        {"__identifier":"Things","__gridSize":16,"entityInstances":[
            {"__identifier":"Coin","__pivot":[0,0],"px":[16,0],"width":16,"height":16},
            {"__identifier":"Note","__pivot":[0,0],"px":[0,0],"width":16,"height":16}]},
        {"__identifier":"Rock","__gridSize":16,"__cWid":2,"layerDefUid":1,"__tilesetDefUid":7,
         "intGridCsv":[0,0,1,2],"autoLayerTiles":[
            {"px":[0,16],"src":[0,0],"f":0},{"px":[0,16],"src":[16,0],"f":1}]}]},
    {"identifier":"B","worldX":32,"worldY":16,"pxWid":16,"pxHei":32,"layerInstances":null,"externalRelPath":"w/B.ldtkl"}]}"#;
const B: &str = r#"{"identifier":"B","layerInstances":[
    {"__identifier":"Things","__gridSize":16,"entityInstances":[]},
    {"__identifier":"Rock","__gridSize":16,"__cWid":1,"layerDefUid":1,"__tilesetDefUid":7,
     "intGridCsv":[1,0],"autoLayerTiles":[]}]}"#;
fn read(n: &str) -> Result<Vec<u8>> {
    match n {
        "maps/w.ldtk" => Ok(WORLD.into()),
        "maps/w/B.ldtkl" => Ok(B.into()),
        "tiles/cave.png" => Ok(png(32, 16)),
        o => bail!("{o}"),
    }
}

#[test]
fn all_levels_become_one_map() {
    let things = [("note".to_string(), String::new())].into();
    let d = MapDesc { file: "maps/w.ldtk".into(), things, ..Default::default() };
    d.check().unwrap();
    let t = open(&d, 16.0, &read).unwrap();
    let names: Vec<_> = t.layers.iter().map(|l| (l.layer.as_str(), l.map.hidden, l.map.count())).collect();
    assert_eq!(names, [("", true, 3), ("rock", false, 1), ("rock", false, 1)]);
    let m = &t.layers[0].map;
    assert_eq!((m.w, m.h), (3, 3));
    // Level A liegt oben links, B rechts eine Reihe tiefer
    assert_eq!([m.name_at(0, 1), m.name_at(1, 1), m.name_at(2, 1)], [Some("wall"), Some("2"), Some("wall")]);
    assert_eq!([m.solid(0, 1).is_some(), m.solid(1, 1).is_some()], [true, false]);
    let top = &t.layers[2].map;
    assert_eq!((top.at(0, 1), top.solid(0, 1)), (Cell { tile: 2, turn: 1 }, Some((Shape::Full, true))));
    // Der Zettel hat kein Prefab und bleibt weg
    assert_eq!((t.things.len(), t.things[0].class.as_str(), t.things[0].pos), (1, "coin", Vec2::new(1.5, 2.0)));
    assert_eq!(classes("maps/w.ldtk", &read).unwrap(), ["coin", "note"]);
}
#[test]
fn a_map_can_be_coarser_than_the_scene() {
    let d = MapDesc { file: "maps/w.ldtk".into(), texels: Some(16.0), ..Default::default() };
    d.check().unwrap();
    let t = open(&d, 96.0, &read).unwrap();
    assert_eq!((t.layers[0].map.tile, t.things[0].pos), (1.0, Vec2::new(1.5, 2.0)));
    let own = MapDesc { rows: "#".into(), tiles: "cave".into(), texels: Some(16.0), ..Default::default() };
    assert!(own.check().unwrap_err().to_string().contains("tiles/cave.toml"));
}
#[test]
fn a_single_level_and_its_own_walls() {
    let d = MapDesc { file: "maps/w.ldtk#A".into(), solid: vec!["2".into()], ..Default::default() };
    let t = open(&d, 16.0, &read).unwrap();
    let m = &t.layers[0].map;
    assert_eq!((m.w, m.h, m.solid(0, 0), m.solid(1, 0)), (2, 2, None, Some((Shape::Full, false))));
    let wrong = MapDesc { file: "maps/w.ldtk#C".into(), ..Default::default() };
    assert!(format!("{:#}", open(&wrong, 16.0, &read).unwrap_err()).contains("there is no level 'C', only A, B"));
}
