use crate::inspector::names;

const TITLES: &[(&str, &str)] = &[
    ("pos", "Position"),
    ("rot", "Rotation"),
    ("ground", "On the ground"),
    ("at", "Carried by the bone"),
    ("save", "Kept in saved games"),
    ("snow", "Snow on top"),
    ("dirt_color", "Colour of the dirt"),
    ("paint", "Other materials"),
    ("shade", "Values for its shader"),
    ("wind", "Moves in the wind"),
    ("far", "Visible up to"),
    ("rt", "Shadows and reflections"),
    ("rt_detail", "Detail of shadows"),
    ("shelter", "Keeps rain and snow off"),
    ("channels", "Light channels"),
    ("mark", "Number for shaders"),
    ("body.fast", "Very fast"),
    ("body.lock", "Locked axes"),
    ("body.center", "Centre of mass"),
    ("collider.material", "Made of"),
    ("collider.layer", "Physics layer"),
    ("collider.carries", "Carries figures"),
    ("collider.belt", "Conveyor belt"),
    ("vehicle.power", "Force of the engine"),
    ("vehicle.brake", "Braking force"),
    ("vehicle.angle", "Steers up to"),
    ("vehicle.travel", "Springs move by"),
    ("vehicle.stiffness", "Hardness of the springs"),
    ("vehicle.damping", "Calms the springs"),
    ("vehicle.roll", "Rolling resistance"),
    ("wheel.steer", "Steers"),
    ("wheel.drive", "Driven"),
    ("light.kind", "Kind"),
    ("light.kelvin", "Colour temperature"),
    ("light.radius", "Size of the source"),
    ("light.pos", "Position"),
    ("light.dir", "Points along"),
    ("light.target", "Points at"),
    ("light.roll", "Turn around its axis"),
    ("light.inner", "Full light within"),
    ("light.outer", "Cone"),
    ("light.size", "Size of the area"),
    ("light.texture", "Picture or profile"),
    ("light.channels", "Light channels"),
    ("light.two_sided", "Shines to both sides"),
    ("light.visible", "The lamp is seen"),
    ("light.gap", "No shadow within"),
    ("light.fog", "Beam in fog"),
    ("light.curve", "Course of its strength"),
    ("camera.fov", "Field of view"),
    ("camera.focus", "Sharp at"),
    ("camera.focus_on", "Keep in focus"),
    ("camera.aperture", "Background blur"),
    ("camera.lens.fstop", "f-number"),
    ("camera.lens.blades", "Aperture blades"),
    ("camera.lens.turn", "Turn of the blades"),
    ("camera.lens.cats_eye", "Narrow discs at the edge"),
    ("camera.lens.squeeze", "Anamorphic squeeze"),
    ("camera.lens.blur", "Largest blur"),
    ("climb.on", "Can be climbed"),
    ("breaks.on", "May break"),
    ("sprite.lit", "Lit by lamps"),
    ("sprite.sway", "Sways in the wind"),
    ("sprite.effect", "Shader of the game"),
    ("sprite.values", "Values for the shader"),
    ("fire.pos", "Position"),
    ("fire.wide", "Width"),
    ("fire.tall", "Height"),
    ("fire.taper", "Runs to a point"),
    ("fire.lean", "Blown aside by"),
    ("fire.volume", "Recording of the flame"),
    ("fire.bright", "Brightness"),
    ("fire.power", "Strength of its light"),
    ("fire.color", "Colour of its light"),
    ("fire.light_at", "Height of its light"),
    ("fire.range", "Its light reaches"),
    ("fire.fog", "Lights the fog"),
    ("fire.channels", "Light channels"),
    ("effect.name", "Effect"),
    ("effect.pos", "Position"),
    ("effect.rot", "Rotation"),
    ("effect.rate", "Amount"),
    ("effect.values", "Values for its shaders"),
    ("effect.light", "Strength of its light"),
    ("boat.size", "Length, width, height"),
    ("boat.ballast", "Centre of mass below middle"),
    ("boat.bow", "Shape of the ends"),
    ("boat.speed", "Top speed"),
    ("boat.accel", "Acceleration"),
    ("boat.turn", "Turns by"),
    ("boat.skim", "Lifts out of the water"),
    ("boat.wind", "Pushed by the wind"),
    ("plane.speed", "Top speed"),
    ("plane.stall", "Lowest speed"),
    ("plane.accel", "Acceleration"),
    ("plane.glide", "Metres per metre of height"),
    ("plane.load", "Highest load"),
    ("plane.roll", "Rolls by"),
    ("plane.steady", "Flies level by itself"),
    ("plane.spool", "Engine answers after"),
    ("ladder.step", "Between two rungs"),
    ("ladder.first", "First rung at"),
    ("ladder.round", "Radius of a rung"),
    ("rope.end", "Other end fixed at"),
    ("rope.climb", "Can be climbed"),
    ("body2d.one_way", "Solid only from above"),
    ("body2d.shadow", "Casts a shadow"),
    ("body2d.spin", "May turn"),
    ("body2d.corner", "Slips past corners by"),
    ("body2d.step", "Walks up steps of"),
    ("body2d.apart", "Push each other away"),
    ("body2d.push", "Pushes others with"),
    ("body2d.only", "Only for the tag"),
    ("sound.pos", "Position"),
    ("sound.vol", "Volume"),
    ("sound.range", "Heard up to"),
    ("sound.size", "Size of the source"),
    ("sound.values", "Values for the sound"),
    ("sound.every", "Only now and then"),
    ("sound.when", "Only while"),
    ("sound.fade", "Comes and goes within"),
];
const MAIN: &[(&str, &[&str])] = &[
    ("body", &["mass", "gravity"]),
    ("collider", &["shape", "size", "offset"]),
    ("vehicle", &["power", "brake", "angle"]),
    ("light", &["kind", "power", "color", "range", "shadow"]),
    ("camera", &["fov"]),
    ("sprite", &["image", "clip", "layer", "size"]),
    ("fire", &["scale", "power", "color"]),
    ("effect", &["name", "scale", "rate"]),
    ("boat", &["size", "speed", "turn"]),
    ("plane", &["speed", "accel", "glide"]),
    ("ladder", &["height", "width"]),
    ("rope", &["length", "end", "climb"]),
    ("body2d", &["kind", "shape", "size"]),
    ("sound", &["sound", "vol", "range"]),
];
const WITH: &[(&str, &[&str], &[&str])] = &[
    ("light.kind", &["spot"], &["light.dir", "light.inner", "light.outer"]),
    ("light.kind", &["rect", "disc", "tube"], &["light.dir", "light.size"]),
];
const SPACE: [&str; 13] = [
    "ground",
    "snow",
    "dirt",
    "dirt_color",
    "paint",
    "shade",
    "wind",
    "far",
    "rt",
    "rt_detail",
    "shelter",
    "channels",
    "mark",
];
const SOLID: [&str; 14] = [
    "model",
    "character",
    "body",
    "collider",
    "vehicle",
    "car",
    "wheel",
    "boat",
    "plane",
    "ladder",
    "rope",
    "climb",
    "breaks",
    "falls",
];

pub fn of(path: &str) -> String {
    TITLES.iter().find(|t| t.0 == path).map_or_else(|| names::plain(path), |t| t.1.into())
}
pub fn is_main(path: &str) -> bool {
    let Some((front, rest)) = path.split_once('.') else { return ["visible", "tags", "save"].contains(&path) };
    MAIN.iter().find(|m| m.0 == front).is_none_or(|m| m.1.contains(&rest))
}
pub fn follows(path: &str, is: impl Fn(&str, &str) -> bool) -> bool {
    WITH.iter().any(|(key, kinds, with)| with.contains(&path) && kinds.iter().any(|kind| is(key, kind)))
}
pub fn suits(path: &str, flat: bool) -> bool {
    !flat || !SPACE.contains(&path)
}
pub fn is_usual(component: &str, flat: bool) -> bool {
    if flat { !SOLID.contains(&component) } else { component != "body2d" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inspector::objects::forms::lines;
    use skald_core::scene::object::{Components, look, own};
    #[test]
    fn every_title_belongs_to_a_field_of_the_engine() {
        let all = Components::engine();
        let mut known: Vec<String> =
            [own(), look()].iter().flat_map(|c| lines("", &c.fields)).map(|l| l.path).collect();
        known.extend(all.iter().flat_map(|c| lines(&c.name, &c.fields)).map(|l| l.path));
        let wrong = |path: &&str| !known.iter().any(|k| k == path);
        let main = MAIN.iter().flat_map(|(c, all)| all.iter().map(move |f| format!("{c}.{f}")));
        assert_eq!(TITLES.iter().map(|t| t.0).filter(wrong).collect::<Vec<_>>(), [""; 0]);
        assert_eq!(SPACE.into_iter().filter(wrong).collect::<Vec<_>>(), [""; 0]);
        assert!(main.into_iter().all(|m| known.contains(&m)));
        assert!(WITH.iter().flat_map(|w| w.2).all(|f| known.iter().any(|k| k == f)));
        assert!(SOLID.iter().chain(MAIN.iter().map(|m| &m.0)).all(|c| all.iter().any(|a| a.name == **c)));
    }
    #[test]
    fn fields_are_named_in_words() {
        let all = ["rt", "far", "light.pos", "body2d.kind", "climb.on", "driver.kind", "light.power"].map(of);
        let want = ["Shadows and reflections", "Visible up to", "Position", "Kind", "Can be climbed", "Kind", "Power"];
        assert_eq!(all, want);
        assert!(is_main("light.power") && !is_main("light.gap") && is_main("driver.kind") && !is_main("glow"));
        let spot = |key: &str, kind: &str| (key, kind) == ("light.kind", "spot");
        assert!(follows("light.outer", spot) && !follows("light.size", spot) && !follows("light.fog", spot));
        assert!(suits("glow", true) && !suits("rt", true) && suits("rt", false));
        assert!(is_usual("light", true) && !is_usual("plane", true) && is_usual("driver", true));
    }
}
