//! Mitgelieferte Effekte, Texte aus `crates/skald-core/effects`.
macro_rules! library {
    ($($n:literal),* $(,)?) => { &[$(($n, include_str!(concat!("../../effects/", $n, ".toml")))),*] };
}
/// Die ersten sechs sind die Arten von `fx:burst`
#[rustfmt::skip]
pub(super) const LIBRARY: &[(&str, &str)] = library![
    "staub", "glut", "brocken", "funke", "flamme", "gischt", "ash", "backfire", "blast_wave", "blood",
    "boat_spray", "brazier", "bubbles", "building_dust", "bullet", "bullet_earth", "bullet_glass",
    "bullet_metal", "bullet_snow", "bullet_stone", "bullet_water", "bullet_wood", "burning", "campfire",
    "candle", "casing", "charge", "chimney", "collapse", "confetti", "crash", "crumble", "dissolve", "drip",
    "dust_motes", "dust_puff", "dust_step", "embers", "engine_smoke", "exhaust", "explosion", "fire_pool",
    "fireflies", "firework", "flashbang", "flies", "forge", "grenade", "ground_mist", "heal", "hull",
    "leaves", "magic", "metal_hit", "muzzle_flash", "muzzle_heavy", "muzzle_smoke", "nitro", "pickup", "plasma_hit",
    "pollen", "rocket_trail", "sawdust", "scrape", "shield_hit", "smoke_column", "smoke_grenade",
    "snow_step", "sparkle", "splash", "splash_drop", "steam", "stone_dust", "stone_hit", "teleport",
    "torch", "tyre", "tyre_earth", "tyre_grass", "tyre_gravel", "tyre_snow", "tyre_water", "water_leak",
    "water_step", "waterfall_mist", "welding", "whirl", "wood_hit",
];
