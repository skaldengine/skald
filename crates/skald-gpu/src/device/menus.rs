use super::Gpu;
use std::sync::atomic::Ordering::Relaxed;

const INTEL: u32 = 0x8086;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Menus {
    #[default]
    Rich,
    Plain,
    Bare,
    Painted,
}
impl Menus {
    pub const STEP: &str = "menu";
    pub const PAINTED: &str = "lay_over";
    pub fn from_number(n: u8) -> Option<Self> {
        [Self::Rich, Self::Plain, Self::Bare, Self::Painted].get(n as usize).copied()
    }
    pub fn simpler(self) -> Option<Self> {
        Self::from_number(self as u8 + 1)
    }
    pub fn asked() -> Option<Self> {
        read(&std::env::var("SKALD_PLAIN").ok()?)
    }
    pub(super) fn usual(vendor: u32, built_in: bool) -> Self {
        if vendor == INTEL && built_in { Self::Plain } else { Self::Rich }
    }
}
fn read(text: &str) -> Option<Menus> {
    Menus::from_number(text.trim().parse().ok()?)
}

impl Gpu {
    pub fn menus(&self) -> Menus {
        Menus::from_number(self.menus.load(Relaxed)).unwrap_or_default()
    }
    pub fn draw_menus(&self, way: Menus) {
        self.menus.store(way as u8, Relaxed);
    }
}

#[test]
fn intel_inside_the_processor_draws_menus_in_the_plain_way() {
    assert_eq!(Menus::usual(INTEL, true), Menus::Plain);
    assert_eq!([Menus::usual(INTEL, false), Menus::usual(0x1002, true)], [Menus::Rich; 2]);
    let ways = std::iter::successors(Some(Menus::Rich), |m| m.simpler()).collect::<Vec<_>>();
    assert_eq!(ways, [Menus::Rich, Menus::Plain, Menus::Bare, Menus::Painted]);
    assert_eq!(["0", " 3 ", "4", "yes"].map(read), [Some(Menus::Rich), Some(Menus::Painted), None, None]);
}
