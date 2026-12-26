use crate::frame::flat::targets::{Cells, GLOW, Want};
use skald_draw::Format;
use skald_wgpu::{Card, Image, raw, wgpu::TextureUsages};

pub struct Targets {
    pub want: Want,
    pub scene: Image,
    pub behind: Option<Image>,
    pub light: [Image; 3],
    pub mask: Image,
    pub cells: Cells,
    pub raw: Image,
    pub emit: Image,
    pub levels: Vec<Image>,
    pub steps: [Image; 2],
    pub around: [Image; 3],
    pub bloom: Vec<Image>,
    pub bloom_up: Vec<Image>,
    pub ldr: Image,
}
impl Targets {
    pub fn new(card: &Card, want: Want) -> Self {
        let (drawn, written) = (TextureUsages::RENDER_ATTACHMENT, TextureUsages::STORAGE_BINDING);
        let wide = |name, size, usage| card.image(name, raw(Format::Rgba16F), size, 1, usage);
        let (size, small, cells) = (want.size, want.light(), Cells::new(want.size));
        let bloom = |n| {
            let step = |i: u32| wide("flat bloom", size.map(|s| (s >> (i + 1)).max(1)), written);
            (0..n).map(step).collect()
        };
        let emit = card.image("flat glow", raw(Format::Rgba16F), cells.size, cells.mips, written);
        Self {
            want,
            scene: card.image("flat scene", raw(card.scene), size, 1, drawn),
            behind: None,
            light: ["flat front", "flat side", "flat up"].map(|n| wide(n, small, drawn)),
            mask: card.image("flat mask", raw(Format::R8), small, 1, drawn),
            raw: wide("flat glow", cells.size, drawn),
            levels: (0..cells.mips).map(|n| emit.level(n)).collect(),
            emit,
            steps: [0; 2].map(|_| wide("flat rays", cells.wide, written)),
            around: [0; 3].map(|_| wide("flat glow light", cells.size, written)),
            cells,
            bloom: bloom(GLOW),
            bloom_up: bloom(GLOW - 1),
            ldr: card.image("picture", raw(Format::Rgba8), want.out, 1, drawn | written),
        }
    }
    pub fn need_behind(&mut self, card: &Card) {
        let make = || card.image("flat behind", raw(card.scene), self.want.size, 1, TextureUsages::empty());
        self.behind.get_or_insert_with(make);
    }
}
