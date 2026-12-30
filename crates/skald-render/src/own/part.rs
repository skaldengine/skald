use super::{OwnShader, Shelf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    All,
    Rays,
    Things,
    Land,
    Looks,
}
impl Part {
    pub const EVERY: [Self; 5] = [Self::All, Self::Rays, Self::Things, Self::Land, Self::Looks];
    pub const fn file(self) -> &'static str {
        match self {
            Self::All => "own_game.slang",
            Self::Rays => "own_game_rays.slang",
            Self::Things => "own_game_things.slang",
            Self::Land => "own_game_land.slang",
            Self::Looks => "own_game_looks.slang",
        }
    }
    pub fn has(self, s: &OwnShader) -> bool {
        let d = s.does;
        match self {
            Self::All => true,
            Self::Rays => s.is_seen() || d.decal || d.water,
            Self::Things => s.is_worn() || d.decal,
            Self::Land => d.surface && s.on.land || d.decal,
            Self::Looks => {
                s.is_seen() || d.particle || d.ribbon || d.cell || d.speck || d.screen || d.draw || d.light || d.ui
            }
        }
    }
    pub fn dresses(self) -> bool {
        matches!(self, Self::All | Self::Things)
    }
    pub fn shows(self, s: &OwnShader) -> bool {
        self == Self::All || s.is_seen()
    }
    pub fn pierces(self, s: &OwnShader) -> bool {
        self.dresses() || self != Self::Land && s.is_seen()
    }
}
impl Shelf {
    pub(super) fn of(&self, part: Part) -> impl Iterator<Item = (usize, &OwnShader)> {
        self.shaders.iter().enumerate().map(|(k, s)| (k + 1, s)).filter(move |s| part.has(s.1))
    }
    pub(super) fn seen(&self) -> usize {
        self.shaders.iter().filter(|s| s.is_seen()).count()
    }
}
