use crate::vk::Format;

#[derive(Clone, Copy, PartialEq)]
pub enum Shaders {
    Editor,
    Bare,
    OnlyCorners,
    OnlyColors,
    Compute,
    NothingAhead,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Store {
    Dangling,
    Empty,
    Nothing,
}
#[derive(Clone, Copy)]
pub struct Way {
    pub name: &'static str,
    pub shaders: Shaders,
    pub sorted: bool,
    pub numbers: bool,
    pub older: bool,
    pub store: Store,
    pub slow: bool,
    pub pass: bool,
    pub small_table: bool,
    pub small_device: bool,
    pub fixed: bool,
    pub blend: bool,
    pub depth: bool,
    pub format: Format,
}
const NIGHTLY: Way = Way {
    name: "editor ui, like the nightly of 25 December",
    shaders: Shaders::Editor,
    sorted: false,
    numbers: false,
    older: false,
    store: Store::Dangling,
    slow: false,
    pass: false,
    small_table: false,
    small_device: false,
    fixed: false,
    blend: true,
    depth: true,
    format: Format::R8G8B8A8_UNORM,
};
const BARE: Way = Way { shaders: Shaders::Bare, store: Store::Empty, ..NIGHTLY };

pub const FIRST: [Way; 6] = [
    Way {
        name: "bare triangle, small device, nothing else",
        store: Store::Nothing,
        small_device: true,
        small_table: true,
        blend: false,
        depth: false,
        ..BARE
    },
    Way { name: "bare triangle, everything around it like Skald", ..BARE },
    Way { name: "bare compute shader", shaders: Shaders::Compute, ..BARE },
    NIGHTLY,
    Way { name: "editor ui, types in order", sorted: true, ..NIGHTLY },
    Way { name: "editor ui, types in order, like Skald now", sorted: true, store: Store::Empty, ..NIGHTLY },
];
pub const ALONE: usize = 1;
pub const OLD: usize = 3;
pub const NEW: usize = 5;

pub const EACH: [Way; 15] = [
    Way { name: "corner shader alone", shaders: Shaders::OnlyCorners, ..NIGHTLY },
    Way { name: "a corner shader without types named ahead", shaders: Shaders::NothingAhead, ..NIGHTLY },
    Way { name: "color shader alone", shaders: Shaders::OnlyColors, ..NIGHTLY },
    Way { name: "addresses computed as numbers", numbers: true, ..NIGHTLY },
    Way { name: "SPIR-V 1.5", older: true, ..NIGHTLY },
    Way { name: "without optimization", slow: true, ..NIGHTLY },
    Way { name: "without a pipeline cache", store: Store::Nothing, ..NIGHTLY },
    Way { name: "pipeline cache without a pointer to nothing", store: Store::Empty, ..NIGHTLY },
    Way { name: "with a render pass", pass: true, ..NIGHTLY },
    Way { name: "small table of textures", small_table: true, ..NIGHTLY },
    Way { name: "small device", small_device: true, small_table: true, ..NIGHTLY },
    Way { name: "without dynamic state", fixed: true, ..NIGHTLY },
    Way { name: "without blending", blend: false, ..NIGHTLY },
    Way { name: "without a depth state", depth: false, ..NIGHTLY },
    Way { name: "16 bit colors", format: Format::R16G16B16A16_SFLOAT, ..NIGHTLY },
];

pub const RESCUES: [Way; 4] = [
    Way { name: "addresses computed as numbers", numbers: true, ..FIRST[NEW] },
    Way { name: "without optimization", slow: true, ..FIRST[NEW] },
    Way { name: "without a pipeline cache", store: Store::Nothing, ..FIRST[NEW] },
    Way { name: "types not in order", sorted: false, ..FIRST[NEW] },
];
