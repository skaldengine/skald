use super::*;
use crate::{Attach, Use};
use ash::vk;
use skald_draw::{Blend, Depth, Draw, Format, Plan, Slot, Step, Target};

const F16: vk::Format = vk::Format::R16G16B16A16_SFLOAT;

fn compute(entry: &'static str) -> Step {
    Step::compute("trial.slang", entry, [8, 8, 1])
}
fn on(image: Slot) -> Target {
    Target { image, clear: None }
}
fn short(lines: Vec<Line>) -> Vec<String> {
    let one = |l: Line| match l {
        Line::Barrier(b) => Some(if b.starts_with("Some") { "memory" } else { "images" }.to_string()),
        Line::Work(w) => Some(w),
        Line::Block(_) => None,
    };
    lines.into_iter().filter_map(one).collect()
}
fn tables(steps: impl FnOnce(&mut Plan, [Slot; 3]), jobs: &[Go]) -> Vec<String> {
    let mut p = Plan::new::<()>("trial");
    let slots = [p.buffer("a"), p.buffer("b"), p.buffer("c")];
    steps(&mut p, slots);
    let pass = p.done().unwrap();
    let tape = Tape::default();
    let made = [tape.buffer(64), tape.buffer(64), tape.buffer(64)];
    let buffers = [0, 1, 2].map(|i| Bind::from(&made[i]));
    let jobs: Vec<_> = jobs.iter().map(|g| (*g, ())).collect();
    tape.run(&pass, &Bound { buffers: &buffers, images: &[] }, &jobs);
    short(tape.end())
}
const ALL: Go = Go::Over([9, 8, 1]);

#[test]
fn a_step_waits_only_for_what_it_uses() {
    let steps = |p: &mut Plan, [a, b, c]: [Slot; 3]| {
        p.step(compute("one").writes(&[a]));
        p.step(compute("two").writes(&[b]));
        p.step(compute("three").reads(&[a, b]).writes(&[c]));
        p.step(compute("four").reads(&[a]));
    };
    let (one, two, three, four) =
        ("compute 0x1 [2, 1, 1]", "compute 0x2 [2, 1, 1]", "compute 0x3 [2, 1, 1]", "compute 0x4 [2, 1, 1]");
    assert_eq!(tables(steps, &[ALL; 4]), [one, two, "memory", three, four, "memory"]);
    assert_eq!(tables(steps, &[Go::Skip, Go::Skip, ALL, ALL]), [three, four, "memory"]);
    assert_eq!(tables(steps, &[Go::Skip; 4]), [""; 0]);
}
#[test]
fn nobody_writes_while_others_still_read_or_write() {
    let steps = |p: &mut Plan, [a, b, _]: [Slot; 3]| {
        p.step(compute("one").reads(&[a]).writes(&[b]));
        p.step(compute("two").writes(&[a]));
        p.step(compute("three").writes(&[a]));
    };
    let work = |n| format!("compute 0x{n} [2, 1, 1]");
    let memory = || "memory".to_string();
    assert_eq!(tables(steps, &[ALL; 3]), [work(1), memory(), work(2), memory(), work(3), memory()]);
}
#[test]
fn a_count_is_waited_for() {
    let steps = |p: &mut Plan, [a, ..]: [Slot; 3]| {
        p.step(compute("count").writes(&[a]));
        p.step(Step::compute_counted("trial.slang", "use", [8, 8, 1], a, 16));
    };
    let lines = tables(steps, &[ALL, Go::Counted]);
    assert_eq!(lines, ["compute 0x1 [2, 1, 1]", "memory", "compute 0x2 counted by 0x1 at 16"]);
}
#[test]
#[should_panic(expected = "The step 'one' of the pass 'trial' cannot be started with Draw")]
fn a_compute_step_does_not_draw() {
    tables(|p, _| p.step(compute("one")), &[Go::Draw { corners: 3, copies: 1 }]);
}
#[test]
#[should_panic(expected = "but was given (3, 0, 2, 0)")]
fn every_job_is_said() {
    tables(|p, _| p.step(compute("one")), &[ALL, ALL]);
}

#[test]
fn the_block_holds_addresses_values_and_numbers() {
    let mut p = Plan::new::<[u32; 2]>("trial");
    let table = p.buffer("table");
    let (shown, from, to) =
        (p.image("shown", Format::Rgba16F), p.image("from", Format::Rgba16F), p.image("to", Format::Rgba16F));
    p.step(compute("mix").reads(&[table, from]).writes(&[to]));
    p.step(Step::raster(&[on(shown)], None, &[Draw::new("show", "trial.slang", ["vs", "fs"])]).reads(&[to]));
    let pass = p.done().unwrap();
    let tape = Tape::default();
    let all = [0; 3].map(|_| tape.image(F16, [16, 16]));
    let bound = Bound { buffers: &[Bind::At(7 << 40)], images: &all.each_ref() };
    tape.run(&pass, &bound, &[(ALL, [5, 6]), (Go::Draw { corners: 3, copies: 1 }, [8, 9])]);
    let blocks: Vec<Vec<u32>> = tape
        .end()
        .into_iter()
        .filter_map(|l| if let Line::Block(b) = l { Some(b) } else { None })
        .map(|b| b.chunks(4).map(|w| u32::from_ne_bytes(w.try_into().unwrap())).collect())
        .collect();
    let at = |i: usize| u32::from_ne_bytes((7u64 << 40).to_ne_bytes()[i * 4..][..4].try_into().unwrap());
    assert_eq!(blocks[0], [at(0), at(1), 5, 6, all[1].tex, all[2].rw[0]]);
    assert_eq!(blocks[1], [at(0), at(1), 8, 9, all[1].tex, all[2].tex]);
}

#[test]
fn images_change_state_as_if_done_by_hand() {
    let mut p = Plan::new::<()>("trial");
    let (from, to) = (p.image("from", Format::Rgba16F), p.image("to", Format::Rgba16F));
    let (shown, depth) = (p.image("shown", Format::Rgba16F), p.image("depth", Format::Depth32F));
    p.step(compute("mix").reads(&[from]).writes(&[to]));
    let behind = Depth { image: depth, clear: Some(0.0), writes: true };
    let draw = Draw::new("show", "trial.slang", ["vs", "fs"]);
    p.step(Step::raster(&[on(shown)], Some(behind), &[draw.clone(), draw]).reads(&[to]));
    p.step(compute("measure").reads(&[depth]));
    let pass = p.done().unwrap();
    let made = |t: &Tape| [F16, F16, F16, vk::Format::D32_SFLOAT].map(|f| t.image(f, [16, 16]));

    let tape = Tape::default();
    let all = made(&tape);
    let (three, none) = (Go::Draw { corners: 3, copies: 1 }, Go::Draw { corners: 0, copies: 1 });
    let bound = Bound { buffers: &[], images: &all.each_ref() };
    tape.run(&pass, &bound, &[(ALL, ()), (three, ()), (none, ()), (ALL, ())]);

    let hand = Tape::default();
    let [from, to, shown, depth] = made(&hand);
    hand.using(&from, Use::Sampled);
    hand.using(&to, Use::Storage);
    let block = |sampled: bool| [from.tex, if sampled { to.tex } else { to.rw[0] }, depth.tex].map(u32::to_ne_bytes);
    hand.compute(Tape::pipe(0), block(false).as_flattened(), [2, 1, 1]);
    hand.using(&to, Use::Sampled);
    let behind = Attach { img: &depth, clear: Some([0.0; 4]) };
    hand.render(&[Attach { img: &shown, clear: None }], Some(behind), |h| {
        h.bind(Tape::pipe(1), block(true).as_flattened());
        h.draw(3, 1);
    });
    hand.using(&depth, Use::DepthRead);
    hand.compute(Tape::pipe(3), block(true).as_flattened(), [2, 1, 1]);
    hand.using(&shown, Use::Sampled);
    assert_eq!(tape.end(), hand.end());
}
#[test]
fn pipelines_follow_from_the_description() {
    let mut p = Plan::new::<()>("trial");
    let (ids, depth) = (p.image("ids", Format::Rg32U), p.image("depth", Format::Depth32F));
    let behind = Depth { image: depth, clear: None, writes: false };
    let draw = Draw::new("things", "trial.slang", ["vs", "fs"]).one_sided();
    p.step(compute("sort"));
    p.step(Step::raster(&[on(ids)], Some(behind), &[draw]));
    let glow = p.image("glow", Format::Rgba16F);
    p.step(Step::raster(&[on(glow)], None, &[Draw::new("glow", "trial.slang", ["vs", "add"]).blend(Blend::Add)]));
    let all = pipe_descs(&p.done().unwrap());
    assert_eq!(all[0], crate::PipeDesc::compute("trial.slang", "sort"));
    let kind = |colors, blend, depth: Option<vk::Format>, cull| crate::Kind::Graphics {
        colors,
        blend,
        depth,
        depth_write: depth.is_none(),
        depth_test: vk::CompareOp::GREATER_OR_EQUAL,
        cull,
    };
    let d32 = Some(vk::Format::D32_SFLOAT);
    let ids = kind(vec![vk::Format::R32G32_UINT], crate::Blend::Off, d32, vk::CullModeFlags::BACK);
    assert_eq!((all[1].name, &all[1].kind), ("things", &ids));
    let glow = kind(vec![F16], crate::Blend::Add, None, vk::CullModeFlags::NONE);
    assert_eq!((all[2].entries[1].0, &all[2].kind), ("add", &glow));
}
#[test]
fn the_example_of_the_docs_runs() {
    let mut p = Plan::new::<[f32; 2]>("things");
    let (things, seen) = (p.buffer("things"), p.buffer("seen"));
    let (ids, depth) = (p.image("ids", Format::Rg32U), p.image("depth", Format::Depth32F));
    let color = p.image("color", Format::Rgba16F);
    let behind = Depth { image: depth, clear: Some(0.0), writes: true };
    let draw = Draw::new("things", "raster_draw.slang", ["draw_vs", "draw_fs"]).counted(seen, 0);
    p.step(Step::compute("raster_choose.slang", "choose", [64, 1, 1]).reads(&[things]).writes(&[seen]));
    let ground = Target { image: ids, clear: Some([0.0; 4]) };
    p.step(Step::raster(&[ground], Some(behind), &[draw]).reads(&[things, seen]));
    p.step(Step::compute("raster_shade.slang", "shade", [8, 8, 1]).reads(&[things, ids, depth]).writes(&[color]));
    let pass = p.done().unwrap();
    let t = Tape::default();
    let tables = [t.buffer(64), t.buffer(64)];
    let images = [vk::Format::R32G32_UINT, vk::Format::D32_SFLOAT, F16].map(|f| t.image(f, [1280, 720]));
    let bound = Bound { buffers: &[(&tables[0]).into(), (&tables[1]).into()], images: &images.each_ref() };
    let jobs = [Go::Over([1000, 1, 1]), Go::Counted, Go::Over([1280, 720, 1])];
    t.run(&pass, &bound, &jobs.map(|go| (go, [0.5f32, 2.0])));
    let clear = "clear Some([0.0, 0.0, 0.0, 0.0])";
    let render = format!("render 0x3 {clear} depth 0x4 {clear}");
    let draw = ["bind 0x2", "draw counted by 0x2 at 0", "end"];
    let [first, last] = ["compute 0x1 [16, 1, 1]", "compute 0x3 [160, 90, 1]"];
    let expected = [&[first, "memory", &render][..], &draw, &["images", last, "images"]].concat();
    assert_eq!(short(t.end()), expected);
}
