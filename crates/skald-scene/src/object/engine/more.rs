use super::{Row, file, like, made, needs, one_of, only, range, unit};
use crate::{
    BoatDesc, EffectAt, EmitterDesc, FireDesc, LadderDesc, PlaneDesc, RopeDesc,
    flat2d::{BodyDesc, SpriteDesc},
    object::{
        Component,
        Want::{Color, List, Number, Table, Text, Vector, YesNo},
    },
};
use serde_json::{Value, json};

pub(super) fn all() -> Vec<Component> {
    let small = vec![character(), car(), climb(), breaks(), falls()];
    [small, vec![sprite(), fire(), effect(), boat(), plane(), ladder(), rope(), body2d(), sound()]].concat()
}

fn character() -> Component {
    let rows = vec![Row("name", file("character"), None, "File in characters/")];
    needs(made("character", "A figure that walks, looks and fights", Some("name"), &Value::Null, rows), "name")
}
fn car() -> Component {
    let rows = vec![Row("name", file("car"), None, "File in cars/ or a preset of the engine")];
    needs(made("car", "A car with engine, gears and tyres", Some("name"), &Value::Null, rows), "name")
}
fn climb() -> Component {
    let rows = vec![Row("on", YesNo, None, "Off: figures cannot even hold on to its edges")];
    made("climb", "Figures climb on it wherever they like", Some("on"), &only("on", json!(true)), rows)
}
fn breaks() -> Component {
    let rows = vec![Row("on", YesNo, None, "Off: stays whole although its model has shards")];
    made("breaks", "May break if its model stands in breakables.toml", Some("on"), &only("on", json!(true)), rows)
}
fn falls() -> Component {
    let rows = vec![Row("mass", Number, unit("kg"), "How heavy it is when it falls")];
    let help = "Stands firm and falls as soon as nothing carries it any more";
    needs(made("falls", help, Some("mass"), &Value::Null, rows), "mass")
}
fn sprite() -> Component {
    let rows = vec![
        Row("image", file("sprite"), None, "Picture or sheet in sprites/"),
        Row("clip", Text, None, "Movement of the sheet it begins with"),
        Row("layer", Text, None, "Layer of the scene, main if empty"),
        Row("order", Number, range(-10.0, 10.0, ""), "Larger numbers lie in front, within the layer"),
        Row("facing", one_of(&["upright", "camera", "fixed"]), None, "Where it looks in a 3D scene"),
        Row("flip", YesNo, None, "Swaps left and right"),
        Row("flop", YesNo, None, "Swaps top and bottom"),
        Row("size", List, unit("m"), "Width and height instead of those of the picture"),
        Row("repeat", YesNo, None, "Repeats the picture instead of stretching it to size"),
        Row("blend", one_of(&["normal", "add", "multiply"]), None, "Light adds up, coloured glass multiplies"),
        Row("lit", Number, range(0.0, 1.0, ""), "How much lamps matter, 0 is as bright as painted"),
        Row("glow", Number, range(0.0, 8.0, "×"), "Strength of its glowing picture"),
        Row("alpha", Number, range(0.0, 1.0, ""), "0 is invisible"),
        Row("outline", Color, None, "Colour of a line around it"),
        Row("outline_width", Number, range(0.0, 8.0, "px"), "Width of this line"),
        Row("sway", Number, range(0.0, 1.0, "m"), "How far the wind bends its upper edge"),
        Row("effect", Text, None, "Shader of the game from shaders/"),
        Row("values", List, None, "Four numbers for this shader"),
    ];
    needs(like::<SpriteDesc>("sprite", "Draws a picture", Some("image"), rows), "image")
}
fn fire() -> Component {
    let rows = vec![
        Row("pos", Vector, unit("m"), "Foot of the flame, measured from the object"),
        Row("scale", Number, range(0.1, 5.0, "×"), "Size of the flame"),
        Row("wide", Number, range(0.1, 5.0, "×"), "Width, on top of the size"),
        Row("tall", Number, range(0.1, 5.0, "×"), "Height, on top of the size"),
        Row("taper", Number, range(0.0, 1.0, ""), "1 runs to a point"),
        Row("lean", List, None, "How far wind blows it aside for each metre of height, along x and z"),
        Row("volume", Text, None, "Recording from volumes/, else the one of the engine"),
        Row("bright", Number, range(0.0, 4.0, ""), "Brightness of the flame, else it follows from power"),
        Row("tint", Color, None, "Another colour makes a ghostly fire"),
        Row("power", Number, range(0.0, 100.0, ""), "Strength of its light, 0 is off"),
        Row("color", Color, None, "Colour of its light, else it follows from tint"),
        Row("light_at", Number, range(0.0, 2.0, ""), "Height of its light in the flame"),
        Row("range", Number, range(0.0, 100.0, "m"), "How far its light reaches"),
        Row("fog", Number, range(0.0, 4.0, "×"), "How much it lights the fog"),
        Row("channels", List, None, "Light channels 1 to 8, none lights everything"),
    ];
    like::<FireDesc>("fire", "Burns and shines", None, rows)
}
fn effect() -> Component {
    let rows = vec![
        Row("name", file("effect"), None, "File in effects/"),
        Row("pos", Vector, unit("m"), "Place, measured from the object"),
        Row("rot", Vector, unit("°"), "Turn, measured from the object"),
        Row("scale", Number, range(0.1, 5.0, "×"), "Size of the effect"),
        Row("rate", Number, range(0.0, 4.0, "×"), "More or fewer particles, 0 pauses"),
        Row("color", Color, None, "Colour laid over it"),
        Row("values", Table, None, "Values for shaders of the game at its particles"),
        Row("light", Number, range(0.0, 4.0, "×"), "Strength of its light"),
    ];
    needs(like::<EffectAt>("effect", "Particles that move along with it", Some("name"), rows), "name")
}
fn boat() -> Component {
    let rows = vec![
        Row("size", List, unit("m"), "Length, width and height of the hull"),
        Row("offset", Vector, unit("m"), "Middle of the hull, measured from the object"),
        Row("mass", Number, unit("kg"), "How heavy it is"),
        Row("ballast", Number, range(0.0, 2.0, "m"), "Deeper lies calmer"),
        Row("bow", Number, range(1.0, 6.0, ""), "1 is a diamond, 2 a rowing boat, 6 a barge"),
        Row("speed", Number, range(0.0, 40.0, "m/s"), "Top speed"),
        Row("accel", Number, range(0.0, 20.0, "m/s²"), "How fast it gets there"),
        Row("turn", Number, range(0.0, 180.0, "°/s"), "Turn at full speed"),
        Row("skim", Number, range(0.0, 1.0, ""), "0 pushes through the water, 1 glides over it"),
        Row("wind", Number, range(0.0, 3.0, "×"), "How much the wind drives it"),
    ];
    like::<BoatDesc>("boat", "Swims and can be steered, its collider is the deck", None, rows)
}
fn plane() -> Component {
    let rows = vec![
        Row("speed", Number, range(5.0, 400.0, "m/s"), "Top speed"),
        Row("stall", Number, range(1.0, 100.0, "m/s"), "Slowest speed at which the wings carry"),
        Row("accel", Number, range(0.0, 40.0, "m/s²"), "Full thrust from a standstill, 0 is a glider"),
        Row("glide", Number, range(1.0, 50.0, "m"), "How far it glides for each metre of height"),
        Row("load", Number, range(1.0, 12.0, "g"), "Load when the stick is pulled all the way"),
        Row("roll", Number, range(0.0, 360.0, "°/s"), "How fast it rolls"),
        Row("steady", Number, range(0.0, 1.0, ""), "1 levels out by itself and never stalls"),
        Row("spool", Number, range(0.0, 10.0, "s"), "Until the engine does what the lever says"),
    ];
    like::<PlaneDesc>("plane", "Flies: wings and an engine for a body or a boat", None, rows)
}
fn ladder() -> Component {
    let rows = vec![
        Row("height", Number, range(0.5, 30.0, "m"), "Height above the object"),
        Row("width", Number, range(0.2, 2.0, "m"), "Width of the rungs"),
        Row("step", Number, range(0.05, 1.0, "m"), "From one rung to the next"),
        Row("first", Number, range(0.0, 1.0, "m"), "Height of the lowest rung"),
        Row("round", Number, range(0.005, 0.1, "m"), "Radius of a rung, fingers close around it"),
    ];
    like::<LadderDesc>("ladder", "Figures climb up on the side it looks to", None, rows)
}
fn rope() -> Component {
    let rows = vec![
        Row("length", Number, unit("m"), "0 takes the length of the model"),
        Row("end", Vector, unit("m"), "The other end is fixed here, measured like pos. Else it hangs freely"),
        Row("climb", YesNo, None, "Figures can climb on it"),
        Row("radius", Number, range(0.005, 0.2, "m"), "Fingers close around it"),
    ];
    like::<RopeDesc>("rope", "A rope that swings, its character is a chain of bones", None, rows)
}
fn body2d() -> Component {
    let rows = vec![
        Row("kind", one_of(&["solid", "mover", "loose", "trigger"]), None, "What it is for the physics"),
        Row("shape", one_of(&["box", "circle"]), None, "Its form"),
        Row("size", List, unit("m"), "Width and height"),
        Row("offset", List, unit("m"), "Middle, measured from the object. Else it stands with its lower edge there"),
        Row("one_way", YesNo, None, "Solid: carries only what comes from above"),
        Row("shadow", YesNo, None, "Casts a shadow in the light of lamps"),
        Row("gravity", Number, range(-1.0, 2.0, "×"), "Share of gravity, 0 floats"),
        Row("mass", Number, unit("kg"), "Loose: how heavy it is, 0 follows from its size"),
        Row("bounce", Number, range(0.0, 1.0, ""), "How well it jumps back"),
        Row("friction", Number, range(0.0, 2.0, ""), "How well it holds on to others"),
        Row("spin", YesNo, None, "Loose: may turn"),
        Row("drag", Number, range(0.0, 10.0, "/s"), "Loose: how much the air slows it"),
        Row("buoyancy", Number, range(0.0, 4.0, ""), "Loose, in water: 1 hovers, 2 swims half under, 0 sinks"),
        Row("corner", Number, range(0.0, 1.0, "m"), "Mover: a corner pushes it aside by this much"),
        Row("step", Number, range(0.0, 1.0, "m"), "Mover: walks up steps of this height"),
        Row("apart", Number, range(0.0, 10.0, ""), "Mover: how much two of them push each other away"),
        Row("push", Number, range(0.0, 1000.0, "N"), "Mover: pushes loose bodies with this force"),
        Row("only", Text, None, "Trigger: only for things with this tag"),
    ];
    like::<BodyDesc>("body2d", "Physics in a 2D scene", Some("kind"), rows)
}
fn sound() -> Component {
    let rows = vec![
        Row("sound", file("sound"), None, "What is heard, without a break"),
        Row("pos", Vector, unit("m"), "Place, measured from the object"),
        Row("vol", Number, range(0.0, 2.0, "×"), "How loud it is"),
        Row("pitch", Number, range(0.25, 4.0, "×"), "How high it is"),
        Row("range", Number, range(0.0, 600.0, "m"), "How far it is heard, else what the sound says"),
        Row("size", Number, range(0.0, 20.0, "m"), "Size of what makes the sound"),
        Row("values", List, None, "Four values for a generated sound"),
        Row("every", List, unit("s"), "Now and then instead: shortest and longest pause"),
        Row("when", Table, None, "Only while a value lies between two numbers: { hour = [20, 6] }"),
        Row("fade", Number, range(0.0, 10.0, "s"), "How long it takes to come and go"),
    ];
    needs(like::<EmitterDesc>("sound", "Is heard from its place", Some("sound"), rows), "sound")
}
