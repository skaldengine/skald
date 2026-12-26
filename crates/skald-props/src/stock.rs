use crate::{
    kinds::{
        canvas, city, fence, house, masonry, nature, opening, pickup, rocks, room, store, street, timber, works, yard,
    },
    kit::Kit,
};

pub struct Prop {
    pub name: &'static str,
    pub about: &'static str,
    pub size: [f32; 3],
    pub kg: f32,
    pub least: f32,
    pub(crate) make: fn(&mut Kit),
}
type Make = fn(&mut Kit);
const fn p(name: &'static str, about: &'static str, size: [f32; 3], kg: f32, make: Make) -> Prop {
    Prop { name, about, size, kg, least: 0.4, make }
}
impl Prop {
    const fn least(self, least: f32) -> Self {
        Self { least, ..self }
    }
}

pub const ALL: &[Prop] = &[
    p("crate", "Crate of boards with a frame on every side", [0.9, 0.9, 0.9], 45.0, store::crate_),
    p("chest", "Chest with a rounded lid and iron bands", [0.95, 0.62, 0.52], 40.0, store::chest),
    p("barrel", "Barrel of bent staves with four hoops", [0.62, 0.88, 0.62], 35.0, store::barrel),
    p("sack", "Sack of coarse cloth, tied at the top", [0.52, 0.72, 0.44], 40.0, store::sack),
    p("pallet", "Wooden pallet", [1.2, 0.145, 0.8], 22.0, store::pallet),
    p("pail", "Wooden bucket with a handle", [0.30, 0.42, 0.30], 3.0, yard::pail),
    p("table", "Table of boards with an apron and stretchers", [1.7, 0.76, 0.85], 45.0, room::table),
    p("table_round", "Round table on one turned foot", [1.0, 0.75, 1.0], 28.0, room::table_round),
    p("chair", "Chair with a curved back, faces −z", [0.44, 0.94, 0.46], 6.0, room::chair),
    p("stool", "Stool with three legs", [0.36, 0.46, 0.36], 4.0, room::stool),
    p("bench", "Bench of one thick plank", [1.6, 0.46, 0.32], 18.0, room::bench),
    p("bed", "Bed with mattress, pillow and blanket, head at +z", [1.05, 0.98, 2.1], 60.0, room::bed).least(0.5),
    p("shelf", "Open shelves with a back", [1.1, 1.9, 0.34], 38.0, room::shelf),
    p("cupboard", "Cupboard with two doors and a cornice", [1.15, 1.95, 0.55], 75.0, room::cupboard),
    p("fence", "Pasture fence: posts and split rails", [4.0, 1.15, 0.18], 0.0, fence::fence),
    p("picket_fence", "Garden fence of painted pickets", [3.0, 1.0, 0.12], 0.0, fence::picket),
    p("palisade", "Wall of sharpened logs", [3.0, 2.8, 0.26], 0.0, fence::palisade),
    p("balustrade", "Wooden railing with turned balusters", [2.4, 1.0, 0.11], 0.0, fence::balustrade),
    p("gate", "Yard gate, its leaf swings", [2.4, 1.3, 0.2], 0.0, fence::gate),
    p("signpost", "Signpost with three pointed boards", [1.1, 2.3, 1.1], 0.0, fence::signpost),
    p("ladder", "Ladder that characters can climb", [0.52, 3.2, 0.06], 0.0, fence::ladder),
    p("stairs", "Wooden stairs with a handrail, up towards −z", [1.1, 2.2, 2.8], 0.0, timber::stairs),
    p("bridge", "Wooden bridge along z on three logs, with railings", [2.2, 1.5, 7.0], 0.0, timber::bridge),
    p("jetty", "Landing stage on piles, deck at its height", [1.8, 0.9, 6.0], 0.0, timber::jetty),
    p("scaffold", "Builders' scaffold with plank floors", [2.4, 4.6, 1.3], 0.0, timber::scaffold),
    p("woodpile", "Split firewood stacked between two posts", [2.0, 1.1, 0.5], 0.0, yard::woodpile),
    p("wall", "Piece of a stone wall with cap stones, broken when old", [3.2, 1.3, 0.45], 0.0, masonry::wall),
    p("arch", "Round arch in a wall", [3.4, 3.6, 0.6], 0.0, masonry::arch),
    p("column", "Fluted column with base and capital", [0.9, 3.8, 0.9], 0.0, masonry::column),
    p("pedestal", "Stone pedestal for statues and finds", [0.9, 1.1, 0.9], 0.0, street::pedestal),
    p("steps", "Stone steps, up towards −z", [2.2, 1.02, 1.8], 0.0, masonry::steps),
    p("spiral_stairs", "Stone spiral stairs around a pillar", [2.4, 3.8, 2.4], 0.0, masonry::spiral).least(0.5),
    p("stone_bridge", "Stone bridge along z: one arch, paving, parapets", [3.0, 3.2, 9.0], 0.0, masonry::bridge),
    p("cairn", "Pile of flat stones, a waymark", [0.8, 1.1, 0.8], 0.0, street::cairn),
    p("door", "Plank door with iron straps in its frame, the leaf swings", [1.0, 2.1, 0.2], 0.0, opening::door)
        .least(0.6),
    p("door_panel", "Painted panel door with a brass handle", [1.0, 2.1, 0.12], 0.0, opening::door_panel).least(0.6),
    p("window", "Window with glazing bars and sill, open shutters beside it", [1.1, 1.3, 0.16], 0.0, opening::window)
        .least(0.5),
    p("cart", "Two-wheeled cart, shafts towards −z", [1.7, 1.35, 3.4], 0.0, yard::cart).least(0.5),
    p("well", "Draw well with winch, rope, bucket and roof", [1.7, 2.7, 1.7], 0.0, yard::well).least(0.5),
    p("trough", "Water trough of thick boards", [1.7, 0.6, 0.55], 0.0, yard::trough),
    p("haystack", "Haystack around a pole", [2.6, 2.6, 2.6], 0.0, yard::haystack),
    p("stall", "Market stall with a striped awning, buyers stand at −z", [2.6, 2.5, 2.0], 0.0, canvas::stall),
    p("tent", "Ridge tent, open at the front", [2.4, 1.9, 3.0], 0.0, canvas::tent),
    p("banner", "Banner on a pole", [1.3, 3.6, 0.3], 0.0, canvas::banner),
    p("campfire", "Ring of stones with logs and a burning fire", [1.3, 0.5, 1.3], 0.0, street::campfire),
    p("lantern", "Iron lantern with a burning candle", [0.2, 0.42, 0.2], 1.5, street::lantern),
    p("lamp_post", "Wooden post with a hanging lantern", [1.1, 2.9, 0.64], 0.0, street::lamp_post),
    p("hut", "Log cabin with a thatched roof, hollow, fits a door", [6.2, 4.6, 5.6], 0.0, house::hut).least(0.75),
    p("tower", "Round stone tower with stairs inside and battlements", [6.4, 11.0, 6.4], 0.0, house::tower).least(0.5),
    p("ruin", "Broken walls of a stone house with a window", [6.5, 3.6, 5.5], 0.0, house::ruin).least(0.5),
    p("coin", "Gold coin with a star, collected by touching it", [0.34, 0.34, 0.05], 0.0, pickup::coin),
    p("key", "Brass key, whoever touches it carries it", [0.18, 0.46, 0.036], 0.0, pickup::key),
    p("heart", "Red heart that gives health back", [0.36, 0.34, 0.20], 0.0, pickup::heart),
    p("lever", "Switch to pull: a lever in a block of stone", [0.36, 0.62, 0.52], 0.0, pickup::lever),
    p("plate", "Switch in the floor, on while somebody stands on it", [1.1, 0.08, 1.1], 0.0, pickup::plate),
    p("rock", "Rock of any size, sunk into the ground a little", [1.6, 1.1, 1.3], 0.0, rocks::rock),
    p("rocks", "Two large rocks and rubble around them", [3.0, 1.6, 2.4], 0.0, rocks::rocks),
    p("cliff", "Rock face for the foot of a slope", [9.0, 5.0, 4.0], 0.0, rocks::cliff),
    p("stump", "Tree stump with roots and rings", [1.1, 0.5, 1.1], 0.0, nature::stump),
    p("log", "Fallen trunk along x", [3.6, 0.5, 0.5], 0.0, nature::log),
    p("tree", "Broadleaf tree", [6.0, 8.0, 6.0], 0.0, nature::tree),
    p("conifer", "Conifer", [4.4, 9.5, 4.4], 0.0, nature::conifer),
    p("dead_tree", "Tree without leaves", [5.0, 7.0, 5.0], 0.0, nature::tree_dead),
    p("bush", "Leafy bush", [1.6, 1.2, 1.6], 0.0, nature::bush),
    p("reeds", "Clump of reeds or tall grass", [0.9, 1.5, 0.9], 0.0, nature::reeds),
    p("container", "Freight container, doors at −z", [2.44, 2.59, 6.06], 0.0, works::container),
    p("drum", "Steel drum with two ribs, dented when old", [0.58, 0.88, 0.58], 22.0, works::drum),
    p("pipe", "Straight pipe along x with flanges", [3.0, 0.4, 0.4], 0.0, works::pipe),
    p("pipe_bend", "Pipe that turns from x upwards", [1.0, 1.0, 0.4], 0.0, works::pipe_bend),
    p("railing", "Steel railing with a toe board", [3.0, 1.1, 0.1], 0.0, works::railing),
    p("girder", "Steel beam with end plates", [4.0, 0.36, 0.2], 0.0, works::girder),
    p("barrier", "Concrete road barrier", [2.0, 0.82, 0.6], 0.0, city::barrier),
    p("bollard", "Cast iron bollard", [0.24, 0.95, 0.24], 0.0, city::bollard),
    p("street_lamp", "Street lamp, its arm reaches towards −z", [0.26, 5.4, 1.9], 0.0, city::street_lamp),
    p("dumpster", "Waste container on wheels", [1.9, 1.35, 1.1], 0.0, city::dumpster),
];

pub fn find(name: &str) -> Option<&'static Prop> {
    ALL.iter().find(|p| p.name == name)
}
