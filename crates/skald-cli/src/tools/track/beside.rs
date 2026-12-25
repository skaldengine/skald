use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};
use serde_json::{Value, json};
use skald_core::assets::Assets;

#[derive(clap::Args)]
pub struct Args {
    #[arg(help = "File in tracks/")]
    name: String,
    #[arg(long, help = "First and last place in metres along the road, counted as in [[wall]]")]
    from: f32,
    #[arg(long)]
    to: Option<f32>,
    #[arg(long, default_value_t = 10.0, help = "Distance between two things in metres")]
    every: f32,
    #[arg(long, default_value = "left", help = "left or right")]
    side: Side,
    #[arg(long, default_value_t = 4.0, help = "Metres from the edge of the road")]
    gap: f32,
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true, help = "Metres above the ground there")]
    raise: f32,
    #[arg(long, default_value = "road", help = "Where the front of the things looks")]
    face: Face,
}
#[derive(clap::ValueEnum, Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
}
#[derive(clap::ValueEnum, Clone, Copy)]
enum Face {
    #[value(help = "Across, at the road")]
    Road,
    #[value(help = "At the drivers who come along")]
    Drivers,
    #[value(help = "The way they drive")]
    Along,
}
pub fn run(a: &Assets, o: &Args) -> Result<Value> {
    ensure!(o.every >= 0.2, "--every has to be at least 0.2 m");
    let t = a.track(&o.name)?;
    let r = &t.road;
    let map = r.desc.height.as_deref().map(|h| a.height_map(h)).transpose()?;
    let ground = map.as_ref().or(a.height.as_ref());
    let (i, sign) = if o.side == Side::Left { (0, -1.0) } else { (1, 1.0) };
    let to = o.to.unwrap_or(o.from);
    let end = if to < o.from && r.desc.closed { to + r.len } else { to };
    let spot = |s: f32| -> (Vec3, Vec2) {
        let c = r.at(r.wrap(s));
        let mut p = r.point(r.wrap(s), sign * (c.half + o.gap));
        if o.gap > c.out[i] {
            p.y = r.carve(p.x, p.z, ground.map_or(p.y, |h| h.at(p.x, p.z)));
        }
        let look = match o.face {
            Face::Road => c.right() * -sign,
            Face::Drivers => -c.t,
            Face::Along => c.t,
        };
        (p + Vec3::Y * o.raise, look)
    };
    let (mut rows, mut s, mut last) = (vec![], o.from, None::<Vec3>);
    while s <= end + 0.01 {
        let (p, look) = spot(s);
        if last.is_none_or(|q| q.distance(p) >= o.every) {
            let yaw = (-look.x).atan2(-look.y).to_degrees();
            rows.push(format!("{:.2} {:.2} {:.2} {:.1}", p.x, p.y, p.z, yaw));
            last = Some(p);
        }
        s += 0.05;
    }
    Ok(json!({"track": o.name, "count": rows.len(), "columns": "x y z yaw", "rows": rows.join("\n")}))
}
