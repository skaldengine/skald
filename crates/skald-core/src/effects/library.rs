//! Mitgelieferte Effekte, Texte aus `crates/skald-core/effects`.
macro_rules! library {
    ($($n:literal),* $(,)?) => { &[$(($n, include_str!(concat!("../../effects/", $n, ".toml")))),*] };
}
/// Die ersten sechs sind die Arten von `fx:burst`
#[rustfmt::skip]
pub(super) const LIBRARY: &[(&str, &str)] = library![
    "staub", "glut", "brocken", "funke", "flamme", "gischt", "acid_spot", "ash", "aura", "backfire",
    "blast_wave", "blink_in", "blink_out", "blood", "blood_spot", "boat_spray", "brazier", "bubbles",
    "building_dust", "bullet", "bullet_earth", "bullet_glass", "bullet_metal", "bullet_snow", "bullet_stone",
    "bullet_water", "bullet_wood", "burn_away", "burning", "campfire", "candle", "casing", "charge", "chimney",
    "coin_rain", "collapse", "confetti", "confetti_rain", "crash", "crumble", "dissolve", "drip", "dust_motes",
    "dust_puff", "dust_step", "embers", "engine_smoke", "exhaust", "explosion", "explosion_large",
    "explosion_small", "fire_bolt", "fire_burst", "fire_cast", "fire_pool", "fireflies", "firework",
    "flashbang", "flies", "forge", "grenade", "ground_crack", "ground_mist", "ground_slam", "heal",
    "heal_circle", "hull", "ice_bolt", "ice_burst", "ice_cast", "leaf_whirl", "leaves", "light_bolt",
    "light_burst", "light_cast", "lightning_bolt", "lightning_burst", "lightning_cast", "magic", "metal_hit",
    "muzzle_cannon", "muzzle_flash", "muzzle_heavy", "muzzle_plasma", "muzzle_shotgun", "muzzle_smoke", "nitro",
    "pickup", "plasma_hit", "poison_bolt", "poison_burst", "poison_cast", "pollen", "portal", "power_up",
    "rocket_trail", "sand_whirl", "sawdust", "scrape", "shield", "shield_break", "shield_hit", "shockwave",
    "slash_claws", "slash_dagger", "slash_heavy", "slash_spear", "slash_staff", "slash_sword", "smoke_column",
    "smoke_grenade", "snow_step", "snow_whirl", "sparkle", "splash", "splash_big", "splash_drop", "steam",
    "stone_dust", "stone_hit", "strike", "strike_flesh", "strike_metal", "strike_stone", "strike_wood",
    "summon", "teleport", "torch", "tyre", "tyre_earth", "tyre_grass", "tyre_gravel", "tyre_snow", "tyre_water",
    "water_leak", "water_step", "waterfall_mist", "welding", "whirl", "wood_hit",
];
