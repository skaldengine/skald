//! Mitgelieferte Effekte, Texte aus `crates/skald-core/effects`.
macro_rules! library {
    ($($n:literal),* $(,)?) => { &[$(($n, include_str!(concat!("../../effects/", $n, ".toml")))),*] };
}
/// Die ersten sechs sind die Arten von `fx:burst`
#[rustfmt::skip]
pub(super) const LIBRARY: &[(&str, &str)] = library![
    "staub", "glut", "brocken", "funke", "flamme", "gischt", "ash", "backfire", "blast_wave", "blood",
    "blood_spot", "boat_spray", "brazier", "bubbles", "building_dust", "bullet", "bullet_earth", "bullet_glass",
    "bullet_metal", "bullet_snow", "bullet_stone", "bullet_water", "bullet_wood", "burning", "campfire",
    "candle", "casing", "chimney", "coin_rain", "collapse", "confetti", "confetti_rain", "crash", "crumble",
    "drip", "dust_motes", "dust_puff", "dust_step", "embers", "engine_smoke", "exhaust", "explosion",
    "explosion_large", "explosion_small", "fire_pool", "fireflies", "firework", "flashbang", "flies", "forge",
    "grenade", "ground_crack", "ground_mist", "ground_slam", "hull", "leaf_whirl", "leaves", "metal_hit",
    "muzzle_cannon", "muzzle_flash", "muzzle_heavy", "muzzle_plasma", "muzzle_shotgun", "muzzle_smoke", "nitro",
    "pickup", "plasma_hit", "pollen", "rocket_trail", "sand_whirl", "sawdust", "scrape", "smoke_column",
    "smoke_grenade", "snow_step", "snow_whirl", "sparkle", "splash", "splash_big", "splash_drop", "steam",
    "stone_dust", "stone_hit", "torch", "tyre", "tyre_earth", "tyre_grass", "tyre_gravel", "tyre_snow",
    "tyre_water", "water_leak", "water_step", "waterfall_mist", "welding", "whirl", "wood_hit",
];
