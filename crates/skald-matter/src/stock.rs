//! Die Liste: was es gibt, wie es altert und was ein Material dazu in der Tabelle braucht.
use crate::{Look, Surface, age::Age, bare, cloth, coat, facade, field, floor, ground, metal, plain, roof, stone};
use crate::{tech, tile, timber, wall, weave, wild, wood};

type Make = fn(&Look) -> Surface;

pub struct Preset {
    pub name: &'static str,
    pub about: &'static str,
    /// Weitere Schlüssel für die Lage `a`, jeder mit einem Komma davor
    pub layer: &'static str,
    /// Weitere Zeilen für die Tabelle in materials.toml
    pub extra: &'static str,
    age: Age,
    make: Make,
}
impl Preset {
    /// Die Form aus ihrer Regel, darüber was sie erlebt hat
    pub fn surface(&self, l: &Look) -> Surface {
        let salt = self.name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
        crate::age::live((self.make)(l), l, &self.age, salt)
    }
    const fn layer(self, layer: &'static str) -> Self {
        Self { layer, ..self }
    }
    const fn extra(self, extra: &'static str) -> Self {
        Self { extra, ..self }
    }
}
const fn p(name: &'static str, about: &'static str, age: Age, make: Make) -> Preset {
    Preset { name, about, layer: "", extra: "", age, make }
}
/// Stoff: Die Textur bringt ihre Fäden mit, noch feinere darüber sähen nach Rauschen aus
const fn cloth(name: &'static str, about: &'static str, make: Make, extra: &'static str) -> Preset {
    Preset { name, about, layer: ", detail = 0", extra, age: CLOTH, make }
}
/// Boden mit Tiefe: nah steht das `relief` wirklich heraus, dahinter und auf Gelände übernimmt `depth`
const fn deep(name: &'static str, about: &'static str, make: Make, layer: &'static str) -> Preset {
    Preset { name, about, layer, extra: "wear = 0", age: GROUND, make }
}

const WALL: Age = Age::WALL;
const ROOF: Age = Age::ROOF;
const FLOOR: Age = Age::FLOOR;
const GLOSS: Age = Age::GLOSS;
const WOOD: Age = Age::WOOD;
const METAL: Age = Age::METAL;
const CLOTH: Age = Age::CLOTH;
const GROUND: Age = Age::GROUND;
/// Die Regel hat ihre Läufer schon selbst
const DRY: Age = Age { runs: 0.0, ..Age::WALL };
/// Hell und empfindlich: Schnee, Salz, Eis
const PALE: Age = Age { tone: 0.2, ..Age::GROUND };
/// Neues Zeug aus der Fabrik
const MADE: Age = Age { tone: 0.2, dirt: 0.5, ..Age::METAL };

/// Ohne Fugen und Reihen: Auf großen Flächen soll niemand die Kachel wiederfinden. Was eine Richtung hat, darf sich
/// dabei nur verschieben
const SHIFTED: &str = ", hex = 0";
const TURNED: &str = ", hex = 1";
const SILK: &str = "fabric = { fuzz = 0.15, soft = 0.1, drape = 0.7, weave = \"satin\", thread = 0.0004 }";
const VELVET: &str = "fabric = { fuzz = 1, soft = 0.9, drape = 0.6, sheen = [0.55, 0.16, 0.18] }";
/// Reihen dürfen sich nicht drehen, wenn sich das Muster nicht wiederholen soll
const ROWS: &str = ", hex = 0, depth = 0.14, relief = 0.14";
const ROWS_LOW: &str = ", hex = 0, depth = 0.08, relief = 0.08";

/// Alles auf Lager, nach Themen
pub const ALL: &[Preset] = &[
    // Mauern
    p("brick", "Fired clay bricks in running bond, lime mortar", WALL, wall::brick),
    p("brick_painted", "Bricks under white paint that flakes off", WALL, wall::brick_painted),
    p("clinker", "Hard burnt bricks from red to blue-black, some glassy", WALL, facade::clinker),
    p("ashlar", "Cut stone blocks with tight joints", WALL, wall::ashlar),
    p("rubble", "Field stones of all sizes in mortar", WALL, wall::rubble),
    p("cinder_block", "Grey concrete blocks", WALL, wall::cinder_block),
    // Beton und Putz
    p("concrete", "Cast concrete with air holes and stains", DRY, wall::concrete).layer(SHIFTED),
    p("concrete_boards", "Concrete that shows the grain of its formwork", WALL, wall::concrete_boards),
    p("concrete_panels", "Smooth concrete panels with anchor holes", WALL, wall::concrete_panels),
    p("concrete_stained", "Concrete with years of water marks, lime and rust", DRY, facade::concrete_stained),
    p("plaster", "Rough plaster", DRY, wall::plaster).layer(SHIFTED),
    p("plaster_old", "Plaster fallen off in pieces, bricks below", DRY, wall::plaster_old),
    p("plaster_cracked", "Plaster with long cracks and hair cracks", DRY, facade::plaster_cracked),
    p("roughcast", "Rough plaster with pebbles thrown into it", WALL, facade::roughcast).layer(SHIFTED),
    p("adobe", "Clay plaster smoothed by hand, straw in it", DRY, facade::adobe).layer(SHIFTED),
    p("clapboard", "Lapped wooden boards of a house, paint peeling", WALL, facade::clapboard),
    // Naturstein
    p("sandstone", "Layered sandstone face, soft layers washed out", WALL, stone::sandstone),
    p("basalt", "Dark lava rock, broken into blocks, full of bubbles", WALL, stone::basalt).layer(TURNED),
    p("granite", "Polished granite", GLOSS, stone::granite).layer(TURNED),
    p("marble", "Polished marble with veins", GLOSS, floor::marble),
    p("travertine", "Banded limestone with long holes", GLOSS, stone::travertine),
    // Dächer
    p("roof_tiles", "Clay roof tiles in rows", ROOF, wall::roof_tiles),
    p("roof_plain", "Flat roof tiles with round ends", ROOF, roof::roof_plain),
    p("slate", "Slate shingles of a roof", ROOF, wall::slate),
    p("shakes", "Split wooden shingles of a roof, silver grey", ROOF, roof::shakes),
    p("thatch", "Roof of reed in layers", ROOF, roof::thatch),
    p("roof_felt", "Bitumen felt with sand, in sheets", ROOF, roof::roof_felt),
    // Straßen und Böden
    p("asphalt", "Road surface: stones in bitumen", FLOOR, floor::asphalt),
    p("asphalt_cracked", "Old road with a net of cracks and patches", FLOOR, floor::asphalt_cracked),
    p("paving", "Square concrete slabs", FLOOR, floor::paving),
    p("cobbles", "Rounded cobblestones with sand between them", FLOOR, floor::cobbles),
    p("flagstones", "Split stone slabs of all shapes, moss in the joints", FLOOR, stone::flagstones),
    p("terrazzo", "Polished stone chips in cement", GLOSS, floor::terrazzo),
    // Fliesen
    p("tiles", "Glazed square tiles", GLOSS, floor::tiles),
    p("tiles_hex", "Small hexagonal tiles", GLOSS, floor::tiles_hex),
    p("tiles_metro", "Glazed wall tiles with a bevelled edge, in bond", GLOSS, tile::tiles_metro),
    p("tiles_checker", "Marble tiles, light and dark", GLOSS, tile::tiles_checker),
    p("tiles_pattern", "Cement tiles with an ornament in three colours", FLOOR, tile::tiles_pattern),
    p("terracotta", "Hand-made floor tiles of clay", FLOOR, tile::terracotta),
    p("mosaic", "Glass and stone cubes laid in waves", GLOSS, tile::mosaic),
    // Holz
    p("parquet", "Oak herringbone, varnished", WOOD, wood::parquet),
    p("floorboards", "Pine floor, oiled, worn along the paths", WOOD, timber::floorboards),
    p("planks", "Weathered boards with nails", WOOD, wood::planks),
    p("plywood", "Plywood sheet", WOOD, wood::plywood),
    p("osb", "Board pressed from large wood chips", WOOD, timber::osb),
    p("veneer", "Walnut veneer, mirrored and varnished", GLOSS, timber::veneer),
    p("wood_painted", "Old paint on wood, cracked into scales", WOOD, timber::wood_painted),
    p("wood_charred", "Burnt wood, black cubes and ash", GROUND, timber::wood_charred).layer(SHIFTED),
    p("bark", "Rough bark of an old tree", GROUND, wood::bark),
    // Metall
    p("steel_brushed", "Brushed stainless steel", METAL, metal::brushed),
    p("steel_rusty", "Iron plate with rust", METAL, metal::rusty),
    p("rust_flaking", "Rust that comes off in layers", GROUND, coat::rust_flaking).layer(TURNED),
    p("metal_painted", "Painted metal, chipped down to primer and rust", METAL, metal::painted),
    p("metal_worn", "Painted sheet metal, scuffed down to bare steel", METAL, coat::metal_worn),
    p("enamel", "White enamel on iron, chipped, with rust around", GLOSS, coat::enamel),
    p("corrugated", "Corrugated sheet, zinc and rust", METAL, metal::corrugated),
    p("tread_plate", "Steel plate with raised bars against slipping", METAL, metal::tread_plate),
    p("galvanized", "Zinc with its frost pattern", METAL, metal::galvanized),
    p("copper", "Copper that turns green", METAL, metal::copper),
    p("brass", "Cast brass, polished where hands reach", METAL, coat::brass),
    p("silver_tarnished", "Silver gone yellow, brown and black", METAL, coat::silver_tarnished),
    p("gold_hammered", "Gold with the marks of the hammer", METAL, metal::hammered),
    p("cast_iron", "Dark cast iron, sandy", METAL, metal::cast_iron),
    // Stoff und Leder
    cloth("linen", "Coarse linen", cloth::linen, "fabric = { fuzz = 0.3, soft = 0.5, drape = 0.5 }"),
    cloth(
        "canvas",
        "Heavy cloth of tents and sails, faded",
        weave::canvas,
        "fabric = { fuzz = 0.2, soft = 0.7, drape = 0.2 }",
    ),
    cloth("denim", "Blue twill", cloth::denim, "fabric = { fuzz = 0.25, soft = 0.5, drape = 0.2 }"),
    cloth(
        "corduroy",
        "Ribbed cloth with a soft pile",
        weave::corduroy,
        "fabric = { fuzz = 0.7, soft = 0.8, drape = 0.2 }",
    ),
    cloth("knit", "Knitted wool", cloth::knit, "fabric = { fuzz = 0.7, soft = 0.8, drape = 0.4 }"),
    cloth("wool", "Fulled wool of coats, the weave shows through", cloth::wool, "fabric = { fuzz = 0.6, soft = 0.8 }"),
    cloth("tweed", "Herringbone of light and dark yarn", cloth::tweed, "fabric = { fuzz = 0.5, soft = 0.7 }"),
    cloth("tartan", "Checked wool in twill, red and green", weave::tartan, "fabric = { fuzz = 0.5, soft = 0.8 }"),
    cloth("burlap", "Sacking, thick uneven threads", cloth::burlap, "fabric = { fuzz = 0.3, soft = 0.6, drape = 0.2 }"),
    cloth("felt", "Pressed felt of hats", cloth::felt, "fabric = { fuzz = 0.7, soft = 1, drape = 0 }"),
    cloth("velvet", "Velvet, brushed this way and that", cloth::velvet, VELVET),
    cloth("silk", "Silk with long smooth threads", cloth::silk, SILK),
    cloth(
        "brocade",
        "Heavy cloth with a woven ornament of gold",
        weave::brocade,
        "fabric = { fuzz = 0.2, soft = 0.3 }",
    ),
    cloth("carpet", "Short tufts", cloth::carpet, "fabric = { fuzz = 0.5, soft = 0.9, drape = 0 }"),
    p("leather", "Grained leather", WOOD, cloth::leather),
    p("leather_old", "Old leather, cracked, rubbed pale", WOOD, weave::leather_old).layer(TURNED),
    // Für Modelle, die ihre Form mitbringen: ohne Fugen und Bretter
    p("timber", "Sawn beam with knots and splits, for wood with grain = true", WOOD, plain::timber).layer(SHIFTED),
    p("stone_hewn", "Stone with the marks of the chisel, no joints", DRY, plain::stone_hewn).layer(TURNED),
    p("rock_face", "Natural rock, broken faces and fissures", GROUND, plain::rock_face).layer(TURNED),
    p("log_end", "Cut end of a trunk with its rings, one picture for a disc with UV", WOOD, plain::log_end)
        .layer(", uv = true"),
    // Boden unter freiem Himmel
    p("sand", "Fine sand with small ripples", GROUND, ground::sand).layer(SHIFTED),
    p("gravel", "Loose gravel", GROUND, ground::gravel).layer(TURNED),
    deep("pebbles", "Round pebbles of a river", wild::pebbles, ", hex = 1, depth = 0.05, relief = 0.05"),
    p("mud", "Wet mud with puddles", GROUND, ground::mud).layer(TURNED),
    p("mud_cracked", "Dry mud, torn into plates", GROUND, ground::mud_cracked).layer(TURNED),
    p("salt", "Salt flat, plates with raised rims", PALE, bare::salt).layer(TURNED),
    deep("earth", "Crumbly soil with small stones", field::earth, ", depth = 0.05, relief = 0.05"),
    deep("lawn", "Short grass from above", wild::lawn, ", hex = 1, depth = 0.05, relief = 0.05"),
    deep("moss", "Cushions of moss", wild::moss, ", hex = 1, depth = 0.04, relief = 0.04"),
    deep(
        "forest_floor",
        "Needles, twigs and moss under trees",
        wild::forest_floor,
        ", hex = 1, depth = 0.05, relief = 0.05",
    ),
    deep("leaves", "Fallen leaves on the ground of a wood", field::leaves, ", depth = 0.04, relief = 0.04"),
    // Felder
    deep("furrows", "Ploughed field, furrows 37 cm apart", field::furrows, ROWS),
    deep("grain", "Ripe grain from above, ears in rows", field::grain, ", hex = 0, depth = 0.16, relief = 0.16"),
    deep("sprouts", "Young green crop in rows on soil", field::sprouts, ", hex = 0, depth = 0.09, relief = 0.09"),
    deep("stubble", "Cut stalks and loose straw after the harvest", field::stubble, ROWS_LOW),
    deep("straw", "Loose straw", field::straw, ", depth = 0.05, relief = 0.05"),
    // Kalt und heiß
    p("snow", "Snow pressed by the wind", PALE, bare::snow).layer(SHIFTED).extra("sparkle = 0.4"),
    p("ice", "Clear ice with cracks and bubbles", PALE, ground::ice),
    p("glacier", "Old blue ice, hollowed by meltwater", PALE, bare::glacier).layer(SHIFTED),
    p("lava", "Black crust with glowing cracks", GROUND, ground::lava)
        .extra("emissive = [14, 3.2, 0.35]\nglow_mask = 1"),
    p("magma", "Flowing lava under a torn skin", GROUND, bare::magma)
        .layer(TURNED)
        .extra("emissive = [18, 4.2, 0.45]\nglow_mask = 1\nwear = 0"),
    // Gemachtes
    p("carbon", "Carbon fibre weave", MADE, tech::carbon),
    p("rubber", "Tyre tread", MADE, tech::rubber),
    p("plastic", "Grained plastic", MADE, tech::plastic),
    p("scifi_panels", "Machined hull panels with seams and bolts", METAL, tech::panels),
    p("circuit", "Circuit board with glowing traces", MADE, tech::circuit)
        .extra("emissive = [0.3, 2.6, 1.6]\nglow_mask = 1"),
    p("hazard", "Yellow and black warning stripes, scuffed", MADE, tech::hazard),
    p("foam", "Acoustic foam pyramids", MADE, tech::foam),
];

pub fn find(name: &str) -> Option<&'static Preset> {
    ALL.iter().find(|p| p.name == name)
}
