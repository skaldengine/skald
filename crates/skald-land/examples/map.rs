//! Ein Land ohne die Engine ansehen: `cargo run --release -p skald-land --example map -- lands/tal.toml out.png [x z
//! size] [slope|moist|light|ground|plants]`
use skald_land::{
    Flora, Land, LandDesc, Sources,
    tools::{MapDesc, Show, describe, map},
};
use std::{path::Path, time::Instant};

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let file = Path::new(&a[0]);
    let mut files = vec![(a[0].clone(), std::fs::read_to_string(file)?)];
    if let Ok(dir) = std::fs::read_dir(file.with_extension("")) {
        let mut more: Vec<_> = dir.flatten().map(|e| e.path()).collect();
        more.sort();
        for p in more {
            files.push((p.display().to_string(), std::fs::read_to_string(&p)?));
        }
    }
    let t = Instant::now();
    let desc = LandDesc::parse(&files)?;
    let root = file.parent().unwrap_or(Path::new("."));
    let read = |n: &str| Ok(std::fs::read(root.join(n))?);
    let mut land = Land::new(desc, &Sources { read: &read, keep: None })?;
    println!("land {:.2} s", t.elapsed().as_secs_f32());
    let t = Instant::now();
    let flora = Flora::new(&land, |n| Ok(std::fs::read_to_string(root.join(format!("../biomes/{n}.toml")))?));
    let flora = flora.map_err(|e| println!("no plants: {e:#}")).ok();
    if let Some(f) = &flora {
        land.plant(f);
    }
    println!("plants {:.2} s", t.elapsed().as_secs_f32());
    let n = |k: usize| a.get(k).and_then(|v| v.parse::<f32>().ok());
    let show = match a.last().map(String::as_str) {
        Some("slope") => Show::Slope,
        Some("moist") => Show::Moist,
        Some("light") => Show::Light,
        Some("ground") => Show::Ground,
        Some("plants") => Show::Plants,
        _ => Show::Map,
    };
    let d = MapDesc {
        at: glam::Vec2::new(n(2).unwrap_or(0.0), n(3).unwrap_or(0.0)),
        size: n(4).unwrap_or(land.desc.size),
        pixels: 1200,
        show,
    };
    let t = Instant::now();
    map(&land, flora.as_ref(), &d).save(&a[1])?;
    println!("map {:.2} s", t.elapsed().as_secs_f32());
    let t = Instant::now();
    let k = skald_land::tile::Key::at(d.at, 0, land.desc.cell);
    for _ in 0..8 {
        std::hint::black_box(land.tile(k, false));
    }
    println!("tile {:.2} ms", t.elapsed().as_secs_f32() * 125.0);
    // Was eine Stelle kostet
    let spots: Vec<_> = (0..20000).map(|k| d.at + glam::Vec2::new((k % 141) as f32, (k / 141) as f32) * 0.1).collect();
    let time = |what: &str, f: &dyn Fn(glam::Vec2) -> f32| {
        let t = Instant::now();
        let sum: f32 = spots.iter().map(|p| f(*p)).sum();
        println!("{what} {:.2} us ({sum:.0})", t.elapsed().as_secs_f32() * 50.0);
    };
    time("height", &|p| land.height(p, 0.25, skald_land::Use::Draw));
    time("facts", &|p| land.quick(p).slope);
    let facts = land.quick(d.at);
    time("paint", &|p| land.paint(p, &facts, 0.25)[0]);
    time("canopy", &|p| land.canopy(p));
    time("water", &|p| land.water(p).unwrap_or(0.0));
    println!("{:#?}", describe(&land, flora.as_ref()));
    Ok(())
}
