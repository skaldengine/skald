use super::{Component, Field, Range, Want, tidy::tidy};
use crate::{CamDesc, ColliderDesc, EntityDesc, LightDesc, VehicleDesc, WheelDesc};
use Want::{Any, Choice, Color, Group, List, Number, Object, Table, Text, Vector, YesNo};
use serde::Serialize;
use serde_json::{Value, json};
use std::sync::LazyLock;

struct Row(&'static str, Want, Option<Range>, &'static str);

static OWN: LazyLock<Component> = LazyLock::new(|| {
    let rows = vec![
        Row("pos", Vector, unit("m"), "Place, measured from the parent"),
        Row("rot", Any, unit("°"), "Turn in degrees: turn, tilt, roll. One number alone is the roll, for 2D"),
        Row("scale", Any, unit("×"), "One number, or one for each axis"),
        Row("ground", YesNo, None, "The height counts from the terrain below"),
        Row("at", Text, None, "Bone of the parent that carries it, also hand_r, hand_l, weapon"),
        Row("active", YesNo, None, "Off: not drawn, no light, no sound, no collider, no script, with everything below"),
        Row("visible", YesNo, None, "Off: only not drawn"),
        Row("tags", List, None, "Words by which scripts find it"),
        Row("save", YesNo, None, "An object made by a script belongs into the saved game"),
    ];
    let plain = json!({
        "pos": [0, 0, 0], "rot": [0, 0, 0], "scale": 1, "ground": false, "active": true, "visible": true, "tags": [],
        "save": false,
    });
    made("own", "What every object has", None, &plain, rows)
});
static LOOK: LazyLock<Component> = LazyLock::new(|| {
    let rows = vec![
        Row("glow", Number, range(0.0, 20.0, "×"), "Strength of the glowing parts"),
        Row("snow", Number, range(-1.0, 1.0, ""), "Snow on top, -1 takes the value of the scene"),
        Row("tint", Color, None, "Colour laid over it, the fourth number says how much"),
        Row("dirt", Number, range(0.0, 1.0, ""), "0 is clean, 1 is crusted"),
        Row("dirt_color", Color, None, "Colour of the dirt"),
        Row("paint", Table, None, "Other materials for this object only: { cloth = \"red\" }"),
        Row("shade", Table, None, "Values for a shader of the game"),
        Row("wind", YesNo, None, "Moves in the wind"),
        Row("far", Number, range(0.0, 500.0, "m"), "Invisible from this distance on, 0 is never"),
        Row("rt", YesNo, None, "Casts shadows and appears in reflections"),
        Row("rt_detail", Number, range(0.01, 1.0, ""), "Detail of its shape for rays"),
        Row("channels", List, None, "Light channels 1 to 8 it listens to"),
        Row("mark", Number, range(0.0, 255.0, ""), "Number for shaders over the whole picture, 0 is none"),
    ];
    like::<EntityDesc>("look", "How a model, a figure or a sprite looks", None, rows)
});

pub fn own() -> &'static Component {
    &OWN
}
pub fn look() -> &'static Component {
    &LOOK
}
pub(super) fn all() -> Vec<Component> {
    vec![model(), body(), collider(), vehicle(), wheel(), light(), camera()]
}

fn unit(unit: &str) -> Option<Range> {
    range(0.0, 0.0, unit)
}
fn range(least: f64, most: f64, unit: &str) -> Option<Range> {
    Some(Range { least, most, unit: unit.into() })
}
fn one_of(words: &[&str]) -> Want {
    Choice(words.iter().map(|w| w.to_string()).collect())
}
fn fields(plain: &Value, rows: Vec<Row>) -> Vec<Field> {
    let field = |Row(name, want, range, help)| {
        let default = plain.get(name).filter(|v| !v.is_null()).cloned().map(tidy);
        Field { name: name.into(), want, default, must: false, range, help: help.into() }
    };
    rows.into_iter().map(field).collect()
}
fn made(name: &str, help: &str, main: Option<&str>, plain: &Value, rows: Vec<Row>) -> Component {
    let (name, help, main) = (name.into(), help.into(), main.map(String::from));
    Component { name, help, main, fields: fields(plain, rows), ..Default::default() }
}
fn like<T: Default + Serialize>(name: &str, help: &str, main: Option<&str>, rows: Vec<Row>) -> Component {
    made(name, help, main, &serde_json::to_value(T::default()).unwrap_or_default(), rows)
}
fn needs(mut component: Component, name: &str) -> Component {
    for field in component.fields.iter_mut().filter(|f| f.name == name) {
        (field.must, field.default) = (true, None);
    }
    component
}

fn model() -> Component {
    let rows = vec![Row("name", Want::Asset("model".into()), None, "File in models/")];
    needs(made("model", "Draws a model", Some("name"), &Value::Null, rows), "name")
}
fn body() -> Component {
    let rows = vec![
        Row("mass", Number, unit("kg"), "How heavy it is"),
        Row("fast", YesNo, None, "Very fast, such as an arrow: still flies through nothing"),
        Row("gravity", Number, range(-1.0, 2.0, "×"), "Share of gravity, 0 floats"),
        Row("drag", Number, range(0.0, 10.0, "/s"), "How much the air slows its flight"),
        Row("spin_drag", Number, range(0.0, 10.0, "/s"), "How much the air slows its spin"),
        Row("lock", List, None, "Axes in which it does not move: x, y, z, turn, turn_x, turn_y, turn_z"),
        Row("center", Vector, unit("m"), "Centre of mass, measured from the object"),
    ];
    let plain = json!({ "mass": 1, "fast": false, "lock": [] });
    made("body", "Physics moves it", Some("mass"), &plain, rows)
}
fn collider() -> Component {
    let shapes = one_of(&["box", "sphere", "capsule", "cylinder", "hull", "mesh", "none"]);
    let rows = vec![
        Row("shape", shapes, None, "Its form"),
        Row("size", List, unit("m"), "box: half edges. sphere: radius. capsule and cylinder: radius, half height"),
        Row("offset", Vector, unit("m"), "Middle of the shape, measured from the object"),
        Row("material", Text, None, "What it is made of: sound and dust of an impact"),
        Row("layer", Text, None, "Layer from [physics]"),
        Row("friction", Number, range(0.0, 2.0, ""), "How well it holds on to others"),
        Row("bounce", Number, range(0.0, 1.0, ""), "0 stays down, 1 jumps back up as high as it fell"),
        Row("carries", YesNo, None, "Carries figures even if it is light"),
        Row("belt", Vector, unit("m/s"), "The surface runs like a conveyor belt"),
    ];
    let help = "Others bump into it";
    needs(like::<ColliderDesc>("collider", help, Some("shape"), rows), "shape")
}
fn vehicle() -> Component {
    let rows = vec![
        Row("power", Number, range(0.0, 20000.0, "N"), "Force of all driven wheels together"),
        Row("brake", Number, range(0.0, 40000.0, "N"), "Braking force of all wheels together"),
        Row("angle", Number, range(0.0, 60.0, "°"), "How far the front wheels turn"),
        Row("travel", Number, range(0.01, 1.0, "m"), "How far a wheel moves on its spring"),
        Row("stiffness", Number, range(1.0, 200.0, ""), "Hardness of the springs, 40 is a cart, 100 a racing car"),
        Row("damping", Number, range(0.0, 1.0, ""), "0 keeps swinging, 1 does not swing at all"),
        Row("grip", Number, range(0.0, 4.0, ""), "How well the wheels hold the road"),
        Row("roll", Number, range(0.0, 0.5, ""), "Resistance to rolling, 0 rolls for ever"),
    ];
    like::<VehicleDesc>("vehicle", "Drives on the objects below it that have a wheel", None, rows)
}
fn wheel() -> Component {
    let rows = vec![
        Row("radius", Number, range(0.05, 2.0, "m"), "Size of the wheel"),
        Row("steer", YesNo, None, "Turns with the steering wheel"),
        Row("drive", YesNo, None, "The engine turns it"),
    ];
    like::<WheelDesc>("wheel", "A wheel of the vehicle above it", None, rows)
}
fn light() -> Component {
    let kinds = one_of(&["point", "spot", "rect", "disc", "tube", "mesh"]);
    let rows = vec![
        Row("kind", kinds, None, "Form of the lamp"),
        Row("power", Number, range(0.0, 1000.0, ""), "Strength in the unit below"),
        Row("unit", one_of(&["power", "lm", "cd", "nits"]), None, "Measure of the strength"),
        Row("color", Color, None, "Colour of the light"),
        Row("kelvin", Number, range(0.0, 12000.0, "K"), "Colour as a temperature, 0 takes only the colour"),
        Row("range", Number, range(0.0, 200.0, "m"), "How far it reaches"),
        Row("radius", Number, range(0.0, 5.0, "m"), "Size of the source, larger makes softer shadows"),
        Row("dir", Vector, None, "Where it shines, turns with the object"),
        Row("target", Vector, unit("m"), "Instead of dir: a point it looks at, measured like pos"),
        Row("roll", Number, range(-180.0, 180.0, "°"), "Turn around its own axis"),
        Row("inner", Number, range(0.0, 89.0, "°"), "Full light up to this angle"),
        Row("outer", Number, range(1.0, 89.0, "°"), "No light from this angle on"),
        Row("size", List, unit("m"), "Area: width and height. Disc: diameter. Tube: length"),
        Row("texture", Text, None, "Picture or profile from lights/"),
        Row("channels", List, None, "Light channels 1 to 8, none lights everything"),
        Row("two_sided", YesNo, None, "An area shines to both sides"),
        Row("visible", YesNo, None, "Draws the glowing area itself"),
        Row("shadow", YesNo, None, "Casts shadows"),
        Row("gap", Number, range(0.0, 2.0, "m"), "Nothing this close casts a shadow, for lamps in a housing"),
        Row("fog", Number, range(0.0, 4.0, "×"), "Strength in fog, 0 has no beam"),
        Row("flicker", Number, range(0.0, 1.0, ""), "How restless it is"),
        Row("curve", Any, None, "Course of its strength: candle, torch, broken, pulse, beacon or a table"),
    ];
    like::<LightDesc>("light", "Shines", None, rows)
}
fn camera() -> Component {
    let plain = serde_json::to_value(CamDesc::default()).unwrap_or_default();
    let lens = vec![
        Row("fstop", Number, range(0.0, 22.0, ""), "Aperture as on a real lens"),
        Row("blades", Number, range(0.0, 9.0, ""), "Blades of the aperture, 0 is round"),
        Row("turn", Number, range(0.0, 180.0, "°"), "Turn of the blades"),
        Row("cats_eye", Number, range(0.0, 1.0, ""), "Squeezed blur at the edge of the picture"),
        Row("squeeze", Number, range(1.0, 2.0, "×"), "Oval blur as with film lenses"),
        Row("blur", Number, range(0.0, 0.05, ""), "Largest blur, as a share of the height of the picture"),
    ];
    let lens = Group(fields(&plain["lens"], lens));
    let rows = vec![
        Row("fov", Number, range(5.0, 110.0, "°"), "Angle of view"),
        Row("focus", Number, range(0.0, 100.0, "m"), "Sharp at this distance"),
        Row("focus_on", Object, None, "Sharp on this object instead"),
        Row("aperture", Number, range(0.0, 1.0, ""), "How blurred everything else is"),
        Row("lens", lens, None, "Kind of the blur"),
    ];
    made("camera", "Looks forward from its place", None, &plain, rows)
}
