use super::{clouds, far, fog, lamps, lists, near, plan, rain, shade, sky, smooth, stars, water};
use crate::{
    frame::{
        portraits::drawn::{draw, shrink},
        shade::wood,
        sieve::{Q_CUT, Q_LEAVING, Q_NODES, Q_PAGES, Q_PORTRAIT, Q_RETRY, Q_ROWS, Q_SOLID, Q_TRIS, QUEUE},
    },
    gpu_layout::read::{Cell, Code},
};
use anyhow::Result;
use plan::Values;
use skald_draw::{Go, Pass};
use skald_gpu::{Bind, Bound, Buffer, Image, Line, Tape, vk};
use std::collections::HashSet;

const VALUES: Values =
    Values { phase: 7, level: 7, pyramid_size: [64, 32], pyramid_mips: 7, first_row: 7, most_rows: 7, far_px: 7.0 };
const FRAME: u64 = 1 << 40;

pub fn text(file: &str) -> Result<String> {
    Ok(std::fs::read_to_string(format!("{}/../../shaders/{file}", env!("CARGO_MANIFEST_DIR")))?)
}
pub fn whole(file: &str, seen: &mut HashSet<String>) -> Result<String> {
    if !seen.insert(file.into()) {
        return Ok(String::new());
    }
    let mut all = text(file)?;
    let named: Vec<String> = all.lines().filter_map(|l| l.trim().strip_prefix("#include ")).map(String::from).collect();
    for n in named {
        all += &whole(n.trim_matches('"'), seen)?;
    }
    Ok(all)
}
pub fn number(text: &str, name: &str) -> u32 {
    let head = format!("static const uint {name} = ");
    let (rule, _) = text.split_once(&head).and_then(|t| t.1.split_once(';')).unwrap_or_else(|| panic!("no {name}"));
    let one = |w: &str| w.parse().unwrap_or_else(|_| number(text, w));
    let product = |part: &str| {
        let words: Vec<&str> = part.split_whitespace().collect();
        words[1..].chunks(2).fold(one(words[0]), |n, w| match w[0] {
            "*" => n * one(w[1]),
            "/" => n / one(w[1]),
            "<<" => n << one(w[1]),
            other => panic!("{name} is reckoned with {other}"),
        })
    };
    rule.split(" + ").map(product).sum()
}

#[test]
fn both_sides_divide_the_memory_alike() {
    let t = text("raster_lists.slang").unwrap();
    let all = [
        ("NODES", lists::NODES),
        ("CLUSTERS", lists::CLUSTERS),
        ("SOLID", lists::SOLID),
        ("FEW", lists::FEW),
        ("Q_FEW", lists::Q_FEW as u32),
        ("PAGES", lists::PAGES),
        ("ANSWERS", lists::ANSWERS),
        ("COUNTERS", lists::COUNTERS),
        ("AT_ANSWERS", lists::AT_ANSWERS),
    ];
    for (name, n) in all {
        assert_eq!(number(&t, name), n, "{name}");
    }
    let slots = text("raster_far_slots.slang").unwrap();
    assert_eq!(number(&text("raster_wood.slang").unwrap(), "WOOD"), wood::WOOD);
    assert_eq!([number(&slots, "AT_FAR"), number(&slots, "FAR")], [lists::CLUSTERS + lists::FEW, lists::FAR]);
}
#[test]
fn the_shaders_read_the_blocks_as_they_are_written() {
    let (rust, slang) = (Code::read("src", "rs"), Code::read("../../shaders", "slang"));
    let choosing = || rust.cells("frame/raster/plan.rs", "Values");
    let all = [
        (plan::first().unwrap(), "raster_lists.slang", choosing()),
        (plan::second().unwrap(), "raster_lists.slang", choosing()),
        (shade::pass().unwrap(), "raster_pixels.slang", rust.cells("frame/raster/shade.rs", "ShadeValues")),
        (smooth::pass().unwrap(), "raster_smooth.slang", rust.cells("frame/raster/smooth.rs", "SmoothValues")),
        (lamps::pass().unwrap(), "raster_lamp_grid.slang", rust.cells("frame/raster/lamps.rs", "GridValues")),
        (sky::pass().unwrap(), "raster_sky.slang", rust.cells("frame/raster/sky.rs", "SkyValues")),
        (clouds::pass().unwrap(), "raster_clouds.slang", rust.cells("frame/raster/clouds.rs", "CloudValues")),
        (near::pass().unwrap(), "raster_near.slang", rust.cells("frame/raster/near.rs", "NearValues")),
        (fog::pass().unwrap(), "raster_fog.slang", rust.cells("frame/raster/fog.rs", "FogValues")),
        (water::pass().unwrap(), "raster_water.slang", rust.cells("frame/raster/water/mod.rs", "WaterValues")),
        (water::tile().unwrap(), "raster_waves.slang", rust.cells("frame/raster/water/mod.rs", "WaveValues")),
        (stars::pass().unwrap(), "stars.slang", vec![]),
        (far::pass().unwrap(), "raster_far_draw.slang", vec![]),
        (wood::pass().unwrap(), "raster_wood.slang", vec![]),
        (draw().unwrap(), "raster_shadow_lists.slang", rust.cells("frame/shade/plan.rs", "ShadowValues")),
        (shrink().unwrap(), "raster_far_shrink.slang", rust.cells("frame/portraits/drawn.rs", "ShrinkValues")),
        (rain::pass().unwrap(), "raster_rain.slang", rust.cells("frame/raster/rain.rs", "RainValues")),
    ];
    all.iter().for_each(|(pass, file, values)| fits(pass, slang.cells(file, "Push"), values));
}
pub fn fits(pass: &Pass, read: Vec<Cell>, values: &[Cell]) {
    let many = |n: usize, size, name: &str| vec![Cell { name: name.into(), size, float: false }; n];
    let mut block = many(pass.buffers.len(), 8, "address");
    block.extend_from_slice(values);
    block.extend(many(pass.numbers().len(), 4, "image"));
    assert_eq!(block.len(), read.len(), "{}", pass.name);
    for (a, b) in block.iter().zip(&read) {
        assert_eq!((a.size, a.float), (b.size, b.float), "'{}' does not fit '{}'", a.name, b.name);
    }
}
#[test]
fn the_shaders_have_the_groups_of_the_description() {
    let light = [
        lamps::pass(),
        shade::pass(),
        smooth::pass(),
        sky::pass(),
        clouds::pass(),
        fog::pass(),
        near::pass(),
        water::tile(),
    ];
    let trees = [far::pass(), draw(), shrink(), wood::pass()];
    for pass in [plan::first(), plan::second()].into_iter().chain(light).chain(trees) {
        pass.unwrap().agrees_with(|file| whole(file, &mut HashSet::new())).unwrap();
    }
}
#[test]
fn what_is_counted_becomes_what_is_shown() {
    let mut c = [0; lists::COUNTERS as usize];
    let set = [(Q_SOLID, 100), (Q_SOLID + 1, 20), (Q_CUT, 3), (Q_CUT + 1, 4), (Q_TRIS, 9000), (Q_LEAVING, 5)];
    let set = set.into_iter().chain([(lists::Q_FEW, 30), (lists::Q_FEW + 1, 2), (Q_ROWS, 700), (Q_PORTRAIT, 90)]);
    for (q, n) in set {
        c[q as usize] = n;
    }
    let seen = lists::counts(&c);
    assert_eq!((seen.clusters, seen.tris, seen.leaving, seen.copies, seen.cards), (159, 9000, 5, 700, 90));
    assert!(seen.load < 0.01);
    c[Q_NODES as usize + 3] = lists::NODES * 2;
    assert_eq!(lists::counts(&c).load, 2.0);
}

struct Stage {
    tape: Tape,
    buffers: [Buffer; 3],
    images: [Image; 3],
}
impl Stage {
    fn new() -> Self {
        let tape = Tape::default();
        let size = [128, 64];
        Self {
            buffers: [0; 3].map(|_| tape.buffer(1 << 20)),
            images: [vk::Format::R32_UINT, vk::Format::D32_SFLOAT, vk::Format::R32_SFLOAT].map(|f| tape.image(f, size)),
            tape,
        }
    }
    fn run(&self, pass: &Pass, jobs: &[(Go, Values)]) -> Vec<String> {
        let ([work, visible, orders], [ids, depth, pyramid]) = (&self.buffers, &self.images);
        let buffers =
            [Bind::from(FRAME), work.into(), visible.into(), orders.into(), FRAME.into(), FRAME.into(), FRAME.into()];
        self.tape.run(pass, &Bound { buffers: &buffers, images: &[ids, depth, pyramid] }, jobs);
        let work = |l: Line| if let Line::Work(w) = l { Some(w) } else { None };
        self.tape.end().into_iter().filter_map(work).collect()
    }
}
#[test]
fn a_tree_is_followed_as_far_as_it_reaches() {
    let (first, second) = (plan::first().unwrap(), plan::second().unwrap());
    let runs = |depth: u32, blocks: u32| {
        let s = Stage::new();
        let a = s.run(&first, &plan::first_jobs(100, blocks, depth, false, VALUES)).len();
        (a, s.run(&second, &plan::second_jobs(depth, VALUES)).len())
    };
    let (none, three) = (runs(0, 0), runs(3, 0));
    assert_eq!((three.0 - none.0, three.1 - none.1), (6, 6));
    assert_eq!(runs(40, 0), runs(7, 0));
    assert_eq!((runs(3, 5).0 - three.0, runs(3, 5).1), (1, three.1), "grass is chosen in one step");
}
#[test]
fn every_counted_step_has_an_order_of_its_own() {
    for (pass, jobs) in [
        (plan::first().unwrap(), plan::first_jobs(1, 1, 7, false, VALUES)),
        (plan::second().unwrap(), plan::second_jobs(7, VALUES)),
    ] {
        let mut ready = HashSet::new();
        let mut at = 0;
        for step in &pass.steps {
            for c in step.counted() {
                let q = c.offset / QUEUE;
                assert!(ready.contains(&q), "{}: nobody made the order {q}", step.name());
            }
            if step.name() == "make_order" {
                let Go::Over(points) = jobs[at].0 else { panic!("make_order is told how many") };
                let level = jobs[at].1.level as u64;
                let few = |q: u64| if level == Q_SOLID && q >= Q_RETRY { q - Q_RETRY + lists::Q_FEW } else { q };
                ready.extend((0..points[0]).map(|k| few(level + k as u64)));
            }
            at += step.jobs();
        }
        assert!(!pass.name.ends_with("second") || ready.contains(&Q_PAGES));
    }
}
