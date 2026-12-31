mod basic;
mod more;

use super::{Component, Field, Range, Want, tidy::tidy};
use crate::EntityDesc;
use Want::{Any, Asset, Choice, Color, List, Number, Table, Text, Vector, YesNo};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

struct Row(&'static str, Want, Option<Range>, &'static str);

static OWN: LazyLock<Component> = LazyLock::new(|| {
    let rows = vec![
        Row("pos", Vector, unit("m"), "Place, measured from the parent"),
        Row("rot", Any, unit("°"), "Turn in degrees: turn, tilt, roll. One number alone is the roll, for 2D"),
        Row("scale", Any, unit("×"), "One number, or one for each axis"),
        Row("ground", YesNo, None, "The height counts from the terrain below"),
        Row(
            "at",
            Text,
            None,
            "Bone of the figure above that carries it, or the grip of a hand: hand_r, hand_l, weapon",
        ),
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
        Row("shelter", YesNo, None, "Keeps rain and snow off what lies below it"),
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
    [basic::all(), more::all()].concat()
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
fn starts(mut component: Component, name: &str, value: Value) -> Component {
    component.fields.iter_mut().filter(|f| f.name == name).for_each(|f| f.default = Some(value.clone()));
    component
}
fn file(kind: &str) -> Want {
    Asset(kind.into())
}
fn only(name: &str, value: Value) -> Value {
    Value::Object(Map::from_iter([(name.to_string(), value)]))
}
