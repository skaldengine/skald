//! Messwerte von Autos aus Dateien, ohne neu zu bauen: `cargo run --example sheet -- presets/gt.toml …`
use skald_drive::{CarDesc, measure::sheet};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let more = args.iter().any(|a| a == "-v");
    for f in args.iter().filter(|a| *a != "-v") {
        let text = std::fs::read_to_string(f).unwrap();
        let tyres: toml::Table = std::fs::read_to_string("presets/tyres.toml").unwrap().parse().unwrap();
        let own = |n: &str| {
            let mut t = tyres.get(n)?.as_table()?.clone();
            t.insert("like".into(), "road".into());
            Some(t)
        };
        let (d, t) = CarDesc::parse(&text, &own).unwrap();
        let start = std::time::Instant::now();
        let (s, trace) = sheet(d, &t);
        println!("{f}\n{}  ({:.2} s)", toml::to_string(&s).unwrap().replace('\n', "  "), start.elapsed().as_secs_f32());
        if more {
            trace.run.iter().step_by(5).for_each(|r| println!("{:6.2} {:6.1} {:6.0} {}", r[0], r[1], r[2], r[3]));
            trace.turn.iter().for_each(|r| println!("{:6.3} {:6.2}", r[0], r[1]));
        }
    }
}
