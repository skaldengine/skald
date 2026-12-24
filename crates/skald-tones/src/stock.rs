//! Das Lager: jede Art mit Namen, üblicher Länge und dem, was für `sound.toml` nahe liegt.
use crate::{
    buf::Buf,
    kinds::{bangs, beasts, blows, breaks, doors, magic, motors, nature, pads, signs, steps},
    kit::Kit,
};

pub struct Kind {
    pub name: &'static str,
    pub about: &'static str,
    /// Übliche Länge (s). Was ausklingt, darf etwas länger oder kürzer werden
    pub secs: f32,
    /// So viele Fassungen, wenn niemand etwas anderes will: Was sich oft wiederholt, braucht mehrere
    pub versions: usize,
    /// Läuft ohne Naht im Kreis
    pub looped: bool,
    /// Zwei Kanäle: Umgebung ohne Ort
    pub wide: bool,
    /// Vorschlag für `sound.toml`: Lautstärke in dB und Größe der Quelle in Metern (0 = ohne)
    pub volume: f32,
    pub size: f32,
    pub bus: Option<&'static str>,
    /// Klingt bei `audio:hit("boot", …)` auf dieser Oberfläche: `boot/stone`
    pub pair: Option<&'static str>,
    pub(crate) make: fn(&mut Kit) -> Buf,
}
/// Einzelner Klang an einem Ort
const fn one(name: &'static str, secs: f32, make: fn(&mut Kit) -> Buf, about: &'static str) -> Kind {
    let (versions, looped, wide, volume, size) = (3, false, false, -4.0, 1.0);
    Kind { name, about, secs, versions, looped, wide, volume, size, bus: None, pair: None, make }
}
/// Schleife an einem Ort
const fn round(name: &'static str, secs: f32, make: fn(&mut Kit) -> Buf, about: &'static str) -> Kind {
    Kind { versions: 1, looped: true, volume: -8.0, ..one(name, secs, make, about) }
}
/// Schleife rundherum
const fn around(name: &'static str, secs: f32, make: fn(&mut Kit) -> Buf, about: &'static str) -> Kind {
    Kind { wide: true, volume: -12.0, size: 0.0, ..round(name, secs, make, about) }
}
/// Klang der Oberfläche
const fn sign(name: &'static str, secs: f32, make: fn(&mut Kit) -> Buf, about: &'static str) -> Kind {
    Kind { versions: 1, volume: -8.0, size: 0.0, bus: Some("interface"), ..one(name, secs, make, about) }
}
const fn step(name: &'static str, pair: &'static str, make: fn(&mut Kit) -> Buf, about: &'static str) -> Kind {
    Kind { versions: 5, volume: -12.0, size: 0.5, pair: Some(pair), ..one(name, 0.3, make, about) }
}
const fn blow(
    name: &'static str,
    pair: &'static str,
    secs: f32,
    make: fn(&mut Kit) -> Buf,
    about: &'static str,
) -> Kind {
    Kind { versions: 4, pair: Some(pair), ..one(name, secs, make, about) }
}
impl Kind {
    const fn loud(self, volume: f32, size: f32) -> Self {
        Self { volume, size, ..self }
    }
    const fn times(self, versions: usize) -> Self {
        Self { versions, ..self }
    }
}

pub const ALL: &[Kind] = &[
    // Schritte
    step("step_stone", "boot/stone", |k| steps::step(k, &steps::STONE), "Boot on stone or tiles"),
    step("step_wood", "boot/wood", |k| steps::step(k, &steps::WOOD), "Boot on a hollow wooden floor"),
    step("step_metal", "boot/metal", |k| steps::step(k, &steps::METAL), "Boot on a metal grating"),
    step("step_gravel", "boot/gravel", |k| steps::step(k, &steps::GRAVEL), "Boot on gravel"),
    step("step_sand", "boot/sand", |k| steps::step(k, &steps::SAND), "Boot in dry sand"),
    step("step_grass", "boot/grass", |k| steps::step(k, &steps::GRASS), "Boot in grass"),
    step("step_earth", "boot/earth", |k| steps::step(k, &steps::EARTH), "Boot on trodden earth"),
    step("step_snow", "boot/snow", |k| steps::step(k, &steps::SNOW), "Boot in crunching snow"),
    step("step_water", "boot/water", |k| steps::step(k, &steps::WATER), "Boot in shallow water"),
    step("step_mud", "boot/mud", |k| steps::step(k, &steps::MUD), "Boot in mud"),
    step("step_leaves", "boot/leaves", |k| steps::step(k, &steps::LEAVES), "Boot in dry leaves"),
    step("step_carpet", "boot/cloth", |k| steps::step(k, &steps::CARPET), "Boot on carpet"),
    one("jump", 0.32, steps::jump, "Pushing off from the ground").loud(-12.0, 0.5),
    one("land", 0.4, steps::land, "Coming down from a height").loud(-7.0, 0.7),
    one("splash", 1.4, steps::splash, "Something falls into deep water").loud(-5.0, 1.5),
    // Hiebe
    one("swing", 0.32, blows::swing, "A blade through the air").times(4).loud(-9.0, 0.8),
    one("swing_heavy", 0.55, blows::swing_heavy, "An axe or a hammer through the air").times(4).loud(-7.0, 1.0),
    one("swing_stick", 0.26, blows::swing_stick, "A stick or a fist through the air").times(4).loud(-10.0, 0.7),
    one("whip", 0.4, blows::whip, "A whip cracks"),
    one("bow", 0.6, blows::bow, "A bow is loosed").loud(-7.0, 0.7),
    one("draw", 1.0, blows::draw, "A sword leaves its scabbard").times(2).loud(-10.0, 0.6),
    one("clash", 1.1, blows::clash, "Blade on blade").times(4),
    one("block", 0.7, blows::block, "A shield holds").times(4),
    one("punch", 0.28, blows::punch, "A fist lands").times(4),
    // Treffer
    blow("hit_flesh", "blade/flesh", 0.45, blows::flesh, "A blade in flesh"),
    blow("hit_wood", "blade/wood", 0.5, blows::wood, "A blade in wood"),
    blow("hit_stone", "blade/stone", 0.5, blows::stone, "A blade on stone, splinters fall"),
    blow("hit_metal", "blade/metal", 1.2, blows::metal, "A blade on metal"),
    blow("hit_glass", "blade/glass", 0.8, blows::glass, "A blade on glass that holds"),
    blow("hit_leather", "blade/cloth", 0.3, blows::leather, "A blade on leather or cloth"),
    blow("hit_earth", "blade/earth", 0.5, blows::earth, "A blade in the ground"),
    blow("hit_water", "blade/water", 0.8, blows::water, "A blade in water"),
    one("hit_armour", 0.6, blows::armour, "A blow on plate and mail").times(4),
    one("hit_bone", 0.35, blows::bone, "A blow on bones: skeletons").times(4),
    // Brüche
    one("break_wood", 1.1, breaks::wood, "A crate or a door bursts").loud(-2.0, 1.5),
    one("break_glass", 1.5, breaks::glass, "A window shatters").loud(-3.0, 1.5),
    one("break_stone", 1.6, breaks::stone, "A boulder breaks apart").loud(-1.0, 2.0),
    one("break_pot", 1.0, breaks::pot, "A jug or a plate shatters").loud(-5.0, 1.0),
    one("break_metal", 1.6, breaks::metal, "Metal tears and falls").loud(-2.0, 2.0),
    one("break_ice", 1.3, breaks::ice, "Ice cracks").loud(-3.0, 2.0),
    one("collapse", 3.6, breaks::collapse, "A wall comes down").times(2).loud(0.0, 8.0),
    one("tear", 0.55, breaks::tear, "Cloth or paper tears").loud(-9.0, 0.5),
    // Explosionen und Schüsse
    one("explosion", 3.2, bangs::explosion, "A large explosion with falling debris").loud(0.0, 12.0),
    one("explosion_small", 1.3, bangs::small, "A grenade or a barrel").loud(-1.0, 7.0),
    one("explosion_far", 4.0, bangs::far, "An explosion behind the hills").loud(-6.0, 60.0),
    one("fireball", 1.8, bangs::fireball, "A ball of fire bursts").loud(-2.0, 5.0),
    one("thunder", 7.5, bangs::thunder, "Thunder that rolls away").loud(-2.0, 80.0),
    one("pistol", 0.7, bangs::pistol, "A pistol shot").times(4).loud(-3.0, 3.0),
    one("rifle", 1.2, bangs::rifle, "A rifle shot").times(4).loud(-2.0, 4.0),
    one("shotgun", 1.3, bangs::shotgun, "A shotgun").times(4).loud(-1.0, 4.0),
    one("sniper", 2.7, bangs::sniper, "A heavy rifle, long echo of the land").loud(-1.0, 6.0),
    one("cannon", 3.0, bangs::cannon, "A cannon").loud(0.0, 10.0),
    one("silenced", 0.35, bangs::silenced, "A shot with a silencer").times(4).loud(-10.0, 1.0),
    one("laser", 0.4, bangs::laser, "A light, fast energy shot").times(4).loud(-6.0, 2.0),
    one("plasma", 0.7, bangs::plasma, "A heavy energy shot").times(4).loud(-4.0, 3.0),
    one("reload", 1.25, bangs::reload, "Magazine out, in, bolt").times(2).loud(-11.0, 0.5),
    one("dry_fire", 0.12, bangs::dry, "Click of an empty weapon").loud(-12.0, 0.4),
    one("shell", 0.75, bangs::shell, "A cartridge case falls").times(4).loud(-17.0, 0.4),
    one("ricochet", 0.7, bangs::ricochet, "A bullet glances off").times(4).loud(-7.0, 1.0),
    one("flyby", 0.3, bangs::flyby, "A bullet passes the ear").times(4).loud(-8.0, 1.0),
    // Motoren und Maschinen
    round("engine", 4.0, motors::engine, "A small engine, idling").loud(-8.0, 2.0),
    round("engine_truck", 5.0, motors::truck, "A diesel, idling").loud(-6.0, 3.0),
    round("engine_sport", 4.0, motors::sport, "Eight cylinders at speed").loud(-6.0, 3.0),
    round("engine_electric", 4.0, motors::electric, "An electric motor").loud(-12.0, 1.5),
    round("propeller", 5.0, motors::propeller, "An aeroplane with a propeller").loud(-4.0, 6.0),
    round("helicopter", 5.0, motors::helicopter, "A helicopter").loud(-2.0, 10.0),
    round("jet", 6.0, motors::jet, "A jet or a rocket").loud(-3.0, 12.0),
    round("hum", 4.0, motors::hum, "A transformer, a fridge, a neon tube").loud(-22.0, 0.5),
    round("fan", 5.0, motors::fan, "A fan or an air duct").loud(-18.0, 0.8),
    round("factory", 6.0, motors::factory, "A stamping machine with steam").loud(-8.0, 3.0),
    // Türen
    one("door_open", 1.5, doors::open, "A wooden door creaks open").loud(-9.0, 1.0),
    one("door_close", 1.0, doors::close, "A wooden door falls shut").loud(-6.0, 1.2),
    one("door_metal", 1.8, doors::metal, "A steel door falls shut").loud(-4.0, 1.5),
    one("door_slide", 1.0, doors::slide, "A sliding door with a motor").loud(-9.0, 1.2),
    one("gate_stone", 3.4, doors::gate, "A stone gate grinds open").times(1).loud(-3.0, 4.0),
    one("chest", 1.3, doors::chest, "A chest opens").times(2).loud(-9.0, 0.8),
    one("lock", 0.75, doors::lock, "A key turns, the bolt springs").times(2).loud(-13.0, 0.5),
    one("lever", 0.9, doors::lever, "A lever is pulled").times(2).loud(-8.0, 0.8),
    round("drag", 4.0, doors::drag, "Something heavy is pushed over the floor").loud(-12.0, 1.0),
    // Oberfläche und Belohnung
    sign("click", 0.07, signs::click, "A button is pressed"),
    sign("hover", 0.09, signs::hover, "The pointer moves onto a button").loud(-20.0, 0.0),
    sign("tick", 0.06, signs::tick, "One step of a slider or a list").loud(-16.0, 0.0),
    sign("back", 0.3, signs::back, "One menu back"),
    sign("confirm", 0.6, signs::confirm, "Yes, done"),
    sign("error", 0.45, signs::error, "That does not work"),
    sign("warning", 0.9, signs::warning, "Three beeps: danger"),
    sign("open", 0.35, signs::open, "A window or a bag opens").loud(-12.0, 0.0),
    sign("close", 0.35, signs::close, "A window or a bag closes").loud(-12.0, 0.0),
    sign("page", 0.5, signs::page, "A page is turned").times(3).loud(-12.0, 0.0),
    sign("coin", 0.6, signs::coin, "Money"),
    sign("pickup", 0.3, signs::pickup, "Something is picked up"),
    sign("reward", 1.6, signs::reward, "Something was found or solved"),
    sign("levelup", 2.6, signs::levelup, "A level gained").loud(-5.0, 0.0),
    sign("win", 1.8, signs::win, "Short fanfare: won").loud(-5.0, 0.0),
    sign("lose", 1.9, signs::lose, "Short fanfare: lost").loud(-5.0, 0.0),
    round("clock", 4.0, signs::clock, "A clock ticks").loud(-20.0, 0.4),
    round("heartbeat", 3.8, signs::heart, "A heart beats: little life left").loud(-8.0, 0.0),
    one("drink", 1.1, signs::drink, "Three gulps").times(2).loud(-11.0, 0.5),
    // Zauber
    one("magic_cast", 1.3, magic::cast, "A spell leaves the hand").loud(-6.0, 1.5),
    one("magic_hit", 1.0, magic::impact, "A spell strikes").loud(-4.0, 2.0),
    one("magic_heal", 2.0, magic::heal, "Healing").times(2).loud(-8.0, 1.0),
    one("magic_shield", 1.5, magic::shield, "A shield of light rises").times(2).loud(-7.0, 1.5),
    one("magic_frost", 1.4, magic::frost, "Frost spreads").loud(-6.0, 1.5),
    one("magic_lightning", 0.9, magic::lightning, "Lightning from the hand").loud(-3.0, 3.0),
    one("magic_charge", 1.4, magic::charge, "Power gathers").times(1).loud(-8.0, 1.5),
    one("teleport", 1.2, magic::teleport, "Gone, and the air closes").times(2).loud(-5.0, 2.0),
    // Tiere
    one("bird", 1.2, beasts::bird, "One verse of a songbird").times(6).loud(-14.0, 1.0),
    one("crow", 1.3, beasts::crow, "A crow").loud(-10.0, 2.0),
    one("owl", 2.6, beasts::owl, "An owl").times(2).loud(-12.0, 2.0),
    one("gull", 1.6, beasts::gull, "A seagull").loud(-10.0, 2.0),
    one("wolf", 3.4, beasts::wolf, "A wolf howls").loud(-9.0, 8.0),
    one("dog", 0.75, beasts::dog, "A dog barks twice").loud(-6.0, 2.0),
    one("roar", 2.1, beasts::roar, "Something huge roars").loud(-1.0, 6.0),
    one("growl", 1.5, beasts::growl, "Something growls").loud(-7.0, 1.5),
    one("slime", 0.6, beasts::slime, "Something slimy moves").times(4).loud(-10.0, 0.7),
    around("birds", 20.0, beasts::birds, "Many birds in the morning").loud(-16.0, 0.0),
    around("crickets", 10.0, beasts::crickets, "Crickets at night").loud(-20.0, 0.0),
    around("cicadas", 10.0, beasts::cicadas, "Cicadas in the heat").loud(-20.0, 0.0),
    around("frogs", 14.0, beasts::frogs, "Frogs at a pond").loud(-18.0, 0.0),
    // Wetter, Wasser, Feuer
    around("wind", 16.0, nature::wind, "Wind over open land"),
    around("wind_trees", 16.0, nature::trees, "Wind in the leaves"),
    around("wind_howl", 16.0, nature::howl, "Wind howls around the house"),
    around("rain", 12.0, nature::rain, "Steady rain"),
    around("rain_heavy", 12.0, nature::rain_heavy, "A downpour").loud(-8.0, 0.0),
    around("rain_roof", 12.0, nature::rain_roof, "Rain on the roof, heard from inside"),
    around("sea", 28.0, nature::sea, "Waves on a beach"),
    round("brook", 12.0, nature::brook, "A brook").loud(-12.0, 1.5),
    round("river", 12.0, nature::river, "A fast river").loud(-8.0, 5.0),
    round("waterfall", 10.0, nature::waterfall, "A waterfall").loud(-4.0, 6.0),
    round("fire", 10.0, nature::fire, "A camp fire or a hearth").loud(-12.0, 0.8),
    round("fire_big", 10.0, nature::fire_big, "A burning house").loud(-4.0, 5.0),
    // Musikflächen
    around("pad_warm", 16.0, pads::warm, "A warm chord that never ends").loud(-14.0, 0.0),
    around("pad_dark", 16.0, pads::dark, "A deep, dark chord").loud(-14.0, 0.0),
    around("pad_bright", 16.0, pads::bright, "A bright, floating chord").loud(-16.0, 0.0),
    around("pad_tense", 16.0, pads::tense, "Two tones that rub: something is wrong").loud(-14.0, 0.0),
    // Orte
    around("cave", 20.0, nature::cave, "A cave: deep air, drops now and then").loud(-16.0, 0.0),
    around("drip", 12.0, nature::drip, "Water drips").loud(-16.0, 0.0),
    around("forest_day", 24.0, nature::forest_day, "A wood by day"),
    around("forest_night", 24.0, nature::forest_night, "A wood at night"),
    around("room", 8.0, nature::room, "The silence of a room").loud(-30.0, 0.0),
    around("hall", 12.0, nature::hall, "The silence of a large hall").loud(-26.0, 0.0),
    around("town", 20.0, nature::town, "Voices and traffic far away").loud(-18.0, 0.0),
    around("ship", 10.0, nature::ship, "Inside a spaceship").loud(-18.0, 0.0),
    around("underwater", 14.0, nature::underwater, "Under water").loud(-12.0, 0.0),
];
/// Mehrere auf einmal: `skald sound new step --like steps` schreibt `step_stone`, `step_wood` und so weiter
pub const SETS: &[(&str, &str, &str)] = &[
    ("steps", "step_", "Steps on all twelve grounds"),
    ("hits", "hit_", "Hits on all materials"),
    ("breaks", "break_", "Everything that breaks"),
];

pub fn find(name: &str) -> Option<&'static Kind> {
    ALL.iter().find(|k| k.name == name)
}
/// Die Arten einer Sammlung mit dem, was ihren Namen unterscheidet: `stone`, `wood`, …
pub fn set(name: &str) -> Option<Vec<(&'static str, &'static Kind)>> {
    let (_, pre, _) = SETS.iter().find(|s| s.0 == name)?;
    Some(ALL.iter().filter_map(|k| Some((k.name.strip_prefix(pre)?, k))).collect())
}
