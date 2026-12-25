use super::{Bind, Bound, block::Block, hand::Hand, pipes::vk_format};
use crate::{Attach, Buffer, Image, Use};
use ash::vk;
use bytemuck::NoUninit;
use skald_draw::{Counted, Depth, Does, Draw, Go, Pass, Slot, Step, TARGETS, Target};

pub(super) fn out<H: Hand, V: NoUninit>(
    hand: &H,
    pass: &Pass,
    pipe: impl Fn(usize) -> vk::Pipeline,
    bound: &Bound,
    jobs: &[(Go, V)],
) {
    fits(pass, bound, jobs);
    let mut open = Open::default();
    let mut at = 0;
    for step in &pass.steps {
        let first = at;
        at += step.jobs();
        let mine = &jobs[first..at];
        if mine.iter().all(|j| j.0 == Go::Skip) {
            continue;
        }
        open.before(hand, step);
        ready(hand, step, bound);
        match &step.does {
            Does::Compute { group, counted, .. } => {
                let (go, values) = &mine[0];
                let block = Block::new(pass, step, bound, bytemuck::bytes_of(values));
                match (go, counted) {
                    (Go::Over(points), None) => {
                        let groups = [0, 1, 2].map(|i| points[i].div_ceil(group[i]));
                        hand.compute(pipe(first), block.bytes(), groups);
                    }
                    (Go::Counted, Some(c)) => {
                        hand.compute_counted(pipe(first), block.bytes(), count(bound, c), c.offset)
                    }
                    _ => wrong(pass, step.name(), *go),
                }
            }
            Does::Raster { targets, depth, draws } => {
                on(hand, bound, targets, depth, |hand| {
                    for (k, (draw, (go, values))) in draws.iter().zip(mine).enumerate() {
                        let block = || Block::new(pass, step, bound, bytemuck::bytes_of(values));
                        one(hand, pass, draw, *go, pipe(first + k), block, bound);
                    }
                });
            }
        }
    }
    open.end(hand);
    for &i in pass.changes() {
        hand.using(bound.images[i], read_as(bound.images[i]));
    }
}

fn on<H: Hand>(hand: &H, bound: &Bound, targets: &[Target], depth: &Option<Depth>, draws: impl FnOnce(&H)) {
    let behind = depth.map(|d| Attach { img: image(bound, d.image), clear: d.clear.map(|z| [z, 0.0, 0.0, 0.0]) });
    let Some(last) = targets.last() else { return hand.render(&[], behind, draws) };
    let colors: [Attach; TARGETS] = std::array::from_fn(|i| {
        let t = targets.get(i).unwrap_or(last);
        Attach { img: image(bound, t.image), clear: t.clear }
    });
    hand.render(&colors[..targets.len()], behind, draws);
}

fn one<H: Hand>(
    hand: &H,
    pass: &Pass,
    draw: &Draw,
    go: Go,
    pipe: vk::Pipeline,
    block: impl FnOnce() -> Block,
    bound: &Bound,
) {
    match (go, &draw.counted) {
        (Go::Skip, _) => {}
        (Go::Draw { corners, copies }, None) => {
            if corners > 0 && copies > 0 {
                hand.bind(pipe, block().bytes());
                hand.draw(corners, copies);
            }
        }
        (Go::Counted, Some(c)) => {
            hand.bind(pipe, block().bytes());
            hand.draw_counted(count(bound, c), c.offset);
        }
        _ => wrong(pass, draw.name, go),
    }
}

fn ready<H: Hand>(hand: &H, step: &Step, bound: &Bound) {
    for slot in &step.reads {
        if let Slot::Image(i) = slot {
            hand.using(bound.images[*i], read_as(bound.images[*i]));
        }
    }
    for slot in &step.writes {
        if let Slot::Image(i) = slot {
            hand.using(bound.images[*i], Use::Storage);
        }
    }
}

fn read_as(img: &Image) -> Use {
    if img.aspect == vk::ImageAspectFlags::DEPTH { Use::DepthRead } else { Use::Sampled }
}

fn image<'a>(bound: &Bound<'a>, slot: Slot) -> &'a Image {
    match slot {
        Slot::Image(i) => bound.images[i],
        Slot::Buffer(i) => unreachable!("buffer {i} is not an image"),
    }
}

fn count<'a>(bound: &Bound<'a>, c: &Counted) -> &'a Buffer {
    let Slot::Buffer(i) = c.buffer else { unreachable!("an image counts nothing") };
    match bound.buffers[i] {
        Bind::Whole(b) => b,
        Bind::At(_) => panic!("Buffer {i} holds the count of a step. Bind it as a whole buffer, not as an address."),
    }
}

fn fits<V>(pass: &Pass, bound: &Bound, jobs: &[(Go, V)]) {
    let given = (bound.buffers.len(), bound.images.len(), jobs.len(), size_of::<V>());
    let wanted = (pass.buffers.len(), pass.images.len(), pass.jobs(), pass.values);
    assert!(
        given == wanted,
        "The pass '{}' takes {wanted:?} buffers, images, jobs and bytes of values, but was given {given:?}.",
        pass.name
    );
    for (img, (name, format)) in bound.images.iter().zip(&pass.images) {
        let same = img.format == vk_format(*format);
        assert!(same, "The image '{name}' of the pass '{}' is {format:?}, not {:?}.", pass.name, img.format);
    }
}

fn wrong(pass: &Pass, step: &str, go: Go) -> ! {
    panic!("The step '{step}' of the pass '{}' cannot be started with {go:?}.", pass.name)
}

#[derive(Default)]
struct Open {
    written: u32,
    read: u32,
}
impl Open {
    fn before<H: Hand>(&mut self, hand: &H, step: &Step) {
        let bits = |all: &[Slot]| all.iter().fold(0, |bits, s| bits | bit(*s));
        let writes = bits(&step.writes);
        let reads = step.counted().fold(bits(&step.reads), |bits, c| bits | bit(c.buffer));
        let draws = matches!(step.does, Does::Raster { .. });
        let waits = self.written & (reads | writes) | self.read & writes;
        if waits != 0 || draws && self.written != 0 {
            hand.barrier();
            *self = Self::default();
        }
        self.written |= writes;
        self.read |= reads;
    }
    fn end<H: Hand>(&self, hand: &H) {
        if self.written != 0 {
            hand.barrier();
        }
    }
}

fn bit(slot: Slot) -> u32 {
    if let Slot::Buffer(i) = slot { 1 << i } else { 0 }
}
