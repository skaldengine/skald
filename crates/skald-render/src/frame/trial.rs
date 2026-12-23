//! Bits von `Renderer::tests`: einzelne Ursachen von Unruhe, die `skald calm --without …` abschaltet. Gegenstück:
//! shaders/common.slang

/// Ränder von Blättern stehen still
pub const T_LEAVES: u32 = 1;
/// Kein Wind. Das weiß nur die CPU
pub const T_WIND: u32 = 2;
/// Wasser ohne Schaum
pub const T_FOAM: u32 = 4;
/// Sonne und Spiegelbild auf Wasser ohne Streuung
pub const T_SPREAD: u32 = 8;
/// Blätter und Halme wachsen nicht zwischen zwei Stufen, sie verdoppeln sich auf einmal
pub const T_JUMP: u32 = 16;
/// Strahlen von fernen Figuren beginnen dicht an ihrer Fläche. Das weiß nur die CPU
pub const T_LIFT: u32 = 32;
/// Glanz ohne Rücksicht darauf, wie gekrümmt die Fläche im Bildpunkt ist
pub const T_SHINE: u32 = 64;
