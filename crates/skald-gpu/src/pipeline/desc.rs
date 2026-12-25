use ash::vk;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Blend {
    Off,
    Premul,
    Add,
    Multiply,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    Compute,
    Rays {
        depth: u32,
    },
    Graphics {
        colors: Vec<vk::Format>,
        blend: Blend,
        depth: Option<vk::Format>,
        depth_write: bool,
        depth_test: vk::CompareOp,
        cull: vk::CullModeFlags,
    },
}

#[derive(Clone, PartialEq, Debug)]
pub struct PipeDesc {
    pub name: &'static str,
    pub file: &'static str,
    pub entries: Vec<(&'static str, vk::ShaderStageFlags)>,
    pub kind: Kind,
}
impl PipeDesc {
    pub fn compute(file: &'static str, entry: &'static str) -> Self {
        Self { name: entry, file, entries: vec![(entry, vk::ShaderStageFlags::COMPUTE)], kind: Kind::Compute }
    }
}
