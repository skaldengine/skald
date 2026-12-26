#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    R8,
    Rg8,
    Rgba8,
    Rg16F,
    Rgba16F,
    Rg11b10F,
    R32F,
    R32U,
    Rg32U,
    Depth32F,
}
impl Format {
    pub fn can_be_written(self) -> bool {
        matches!(self, Self::Rgba8 | Self::Rgba16F | Self::R32F | Self::R32U | Self::Rg32U)
    }
    pub fn can_be_drawn(self) -> bool {
        !matches!(self, Self::Rg11b10F | Self::Depth32F)
    }
    pub fn can_be_blended(self) -> bool {
        self.can_be_drawn() && !matches!(self, Self::R32F | Self::R32U | Self::Rg32U)
    }
    pub(crate) fn cost(self) -> (u32, u32) {
        match self {
            Self::R8 => (1, 1),
            Self::Rg8 => (2, 1),
            Self::Rgba8 => (8, 1),
            Self::Rg16F => (4, 2),
            Self::Rgba16F => (8, 2),
            Self::R32F | Self::R32U | Self::Depth32F => (4, 4),
            Self::Rg11b10F | Self::Rg32U => (8, 4),
        }
    }
}
