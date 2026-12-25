use super::*;
use crate::{
    frame::pipes::{F16, overlay},
    gpu_layout::read::{Cell, Code},
};
use skald_gpu::{Attach, Bind, Hand, Image, Kind, Line, PipeDesc, Tape, Use, pipe_descs, vk};

const SCENE: [u64; 4] = [1 << 40, 2 << 40, 3 << 40, 4 << 40];

struct Stage {
    tape: Tape,
    depth: Buffer,
    mask: Image,
    light: [Image; 3],
}
impl Stage {
    fn new() -> Self {
        let tape = Tape::default();
        Self {
            depth: tape.buffer(16),
            mask: tape.image(vk::Format::R8_UNORM, [160, 90]),
            light: [0; 3].map(|_| tape.image(F16, [160, 90])),
            tape,
        }
    }
    fn described(&self, pass: &Pass, lamps: u32, edges: u32, corners: u32) {
        let [scene, glims, walls, solid] = SCENE.map(Bind::from);
        let [a, b, c] = &self.light;
        let bound =
            Bound { buffers: &[scene, glims, walls, solid, (&self.depth).into()], images: &[&self.mask, a, b, c] };
        self.tape.run(pass, &bound, &jobs(lamps, edges, corners));
    }
    fn by_hand(&self, lamps: u32, edges: u32, corners: u32) {
        let t = &self.tape;
        let mut push: Vec<u8> = SCENE.iter().flat_map(|a| a.to_ne_bytes()).collect();
        push.extend(self.depth.addr.to_ne_bytes());
        push.extend([lamps, edges].iter().flat_map(|v| v.to_ne_bytes()));
        if lamps > 0 {
            t.compute(Tape::pipe(0), &push, [(lamps * RAYS).div_ceil(64), 1, 1]);
            t.barrier();
        }
        if lamps > 0 && edges > 0 {
            t.compute(Tape::pipe(1), &push, [edges.div_ceil(32), lamps, 1]);
            t.barrier();
        }
        let zero = Some([0.0; 4]);
        t.render(&[Attach { img: &self.mask, clear: zero }], None, |t| {
            if corners > 0 {
                t.bind(Tape::pipe(2), &push);
                t.draw(corners, 1);
            }
        });
        t.using(&self.mask, Use::Sampled);
        let [a, b, c] = &self.light;
        t.render(&[a, b, c].map(|img| Attach { img, clear: zero }), None, |t| {
            if lamps > 0 {
                t.bind(Tape::pipe(3), &push);
                t.draw(6, lamps);
            }
        });
        for i in [a, b, c] {
            t.using(i, Use::Sampled);
        }
    }
}

#[test]
fn the_description_gives_the_same_commands_and_barriers_as_before() {
    let pass = pass().unwrap();
    for (lamps, edges, corners) in [(0, 0, 0), (0, 5, 6), (1, 0, 3), (3, 0, 0), (2, 1, 0), (7, 33, 12), (256, 900, 600)]
    {
        let (new, old) = (Stage::new(), Stage::new());
        for _ in 0..2 {
            new.described(&pass, lamps, edges, corners);
            new.tape.barrier();
            old.by_hand(lamps, edges, corners);
            old.tape.barrier();
        }
        let (mut new, mut old) = (new.tape.end(), old.tape.end());
        let mask = 2u32.to_ne_bytes();
        for line in &mut new {
            if let Line::Block(b) = line {
                assert_eq!(b.split_off(b.len() - 4), mask, "the number of the mask is new and comes last");
            }
        }
        assert_eq!(new, old, "{lamps} lamps, {edges} edges, {corners} corners");
        old.retain(|l| matches!(l, Line::Barrier(_)));
        assert!(old.len() >= 4);
    }
}
#[test]
fn the_pipelines_are_the_same_as_before() {
    let file = "flat_light.slang";
    let mut lamp = overlay("flat lamp", file, ["lamp_vs", "lamp_fs"], F16);
    if let Kind::Graphics { colors, blend, .. } = &mut lamp.kind {
        (*colors, *blend) = (vec![F16; 3], skald_gpu::Blend::Add);
    }
    let old = [
        PipeDesc::compute(file, "clear"),
        PipeDesc::compute(file, "cast"),
        overlay("flat solid", file, ["solid_vs", "solid_fs"], vk::Format::R8_UNORM),
        lamp,
    ];
    assert_eq!(pipe_descs(&pass().unwrap()), old);
}
#[test]
fn the_shader_reads_the_block_as_it_is_written() {
    let pass = pass().unwrap();
    let (rust, slang) = (Code::read("src", "rs"), Code::read("../../shaders", "slang"));
    let many = |n: usize, size, name: &str| vec![Cell { name: name.into(), size, float: false }; n];
    let mut block = many(pass.buffers.len(), 8, "address");
    block.extend(rust.cells("frame/flat/light.rs", "LightValues"));
    block.extend(many(pass.numbers().len(), 4, "image"));
    let read = slang.cells("flat_light.slang", "Push");
    assert!(read.len() >= pass.buffers.len() && read.len() <= block.len());
    for (a, b) in block.iter().zip(&read) {
        assert_eq!((a.size, a.float), (b.size, b.float), "'{}' does not fit '{}'", a.name, b.name);
    }
}
#[test]
fn the_shader_has_the_groups_of_the_description() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shaders/");
    let text = |file: &str| Ok(std::fs::read_to_string(format!("{folder}{file}"))?);
    pass().unwrap().agrees_with(text).unwrap();
}
