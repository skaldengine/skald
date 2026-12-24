//! Woraus die Dinge sind. Jedes Material nennt die Oberfläche vom Lager (`skald-matter`), aus der es entsteht. Die
//! Namen sind dieselben wie in den Startspielen: Hat ein Spiel schon ein Material `timber`, nimmt jedes neue Ding das.

pub struct Mat {
    pub name: &'static str,
    /// Oberfläche vom Lager. Leer: kommt ohne eigene Bilder aus
    pub like: &'static str,
    /// Hauptfarbe, linear
    pub color: Option<[f32; 3]>,
    /// Zeilen der Tabelle. `{a}` wird zur Lage mit dem Textursatz, `{size}` zu ihrer Größe, `{name}` zum
    /// Namen im Spiel
    pub text: &'static str,
    /// Klang und Staub beim Aufprall, für `collider`
    pub sound: &'static str,
}
const fn m(name: &'static str, like: &'static str, sound: &'static str, text: &'static str) -> Mat {
    Mat { name, like, color: None, text, sound }
}
impl Mat {
    const fn color(self, r: f32, g: f32, b: f32) -> Self {
        Self { color: Some([r, g, b]), ..self }
    }
}
/// Blanke Kanten: dasselbe Holz, frisch abgerieben
const WOOD: &str = "a = {a}
b = { set = \"{name}\", size = {size}, tint = [1.55, 1.42, 1.22], rough = 0.85 }
grain = true";
const STEEL: &str = "a = {a}
b = { set = \"\", tint = [0.36, 0.35, 0.34], rough = 0.42, metal = 1.0 }";
const MOSSY: &str = "a = {a}
b = { set = \"moss\", size = 0.5 }";
const CLOTH: &str = "a = {a}
two_sided = true
folds = 0.3
fabric = { fuzz = 0.3, soft = 0.6, drape = 0.3 }";
const FLAME: &str = "a = { set = \"\", tint = [1.0, 0.6, 0.2], rough = 1.0, metal = 0.0 }
emissive = [26, 10, 2.4]";
/// Grünes nimmt das Moos, das die Engine jedem Spiel mitgibt
const LEAF: &str = "a = { set = \"moss\", size = 0.5, tint = [1.05, 1.30, 0.75], rough = 0.75 }
sss = 0.35
two_sided = true";
const NEEDLES: &str = "a = { set = \"moss\", size = 0.6, tint = [0.62, 0.86, 0.66], rough = 0.8 }
sss = 0.25
evergreen = true";
const REED: &str = "a = { set = \"moss\", size = 0.5, tint = [1.9, 1.65, 0.95], rough = 0.75 }
sss = 0.4
two_sided = true";

pub const ALL: &[Mat] = &[
    m("timber", "timber", "wood", WOOD),
    m("painted", "wood_painted", "wood", "a = {a}\ngrain = true"),
    m("charred", "wood_charred", "wood", "a = {a}\nsnow = 0"),
    m("bark", "bark", "wood", "a = {a}"),
    m("log_end", "log_end", "wood", "a = {a}"),
    m("stone", "stone_hewn", "stone", MOSSY),
    m("rock", "rock_face", "stone", MOSSY),
    m("mortar", "plaster", "stone", "a = {a}").color(0.27, 0.24, 0.20),
    m("plaster", "plaster", "stone", "a = {a}"),
    m("concrete", "concrete", "stone", "a = {a}"),
    m("iron", "cast_iron", "metal", STEEL),
    m("rust", "steel_rusty", "metal", STEEL),
    m("steel_paint", "metal_painted", "metal", STEEL),
    m("galvanized", "galvanized", "metal", "a = {a}"),
    m("brass", "brass", "metal", "a = {a}"),
    m("plastic", "plastic", "", "a = {a}").color(0.035, 0.075, 0.05),
    m("rubber", "", "", "a = { set = \"\", tint = [0.018, 0.018, 0.019], rough = 0.85, metal = 0.0 }"),
    m("linen", "linen", "cloth", CLOTH),
    m("wool", "wool", "cloth", CLOTH).color(0.20, 0.055, 0.045),
    m("burlap", "burlap", "cloth", CLOTH),
    m("rope", "burlap", "cloth", "a = {a}\nfolds = 0").color(0.34, 0.25, 0.14),
    m("canvas", "canvas", "cloth", CLOTH),
    m("awning", "canvas", "cloth", CLOTH).color(0.42, 0.055, 0.04),
    m("hay", "straw", "", "a = {a}\ntwo_sided = true\nsss = 0.2"),
    m("reed_roof", "thatch", "", "a = {a}\nmoss = 0.25"),
    m("ash", "", "", "a = { set = \"\", tint = [0.10, 0.095, 0.09], rough = 1.0, metal = 0.0 }\nsnow = 0"),
    m("water", "", "", "a = { set = \"\", tint = [0.012, 0.022, 0.02], rough = 0.03, metal = 0.0 }\nsnow = 0"),
    m("pane", "", "glass", "glass = { thin = 0.004, dirt = 0.35, wavy = 0.05 }"),
    m("wax", "", "", "a = { set = \"\", tint = [0.80, 0.72, 0.56], rough = 0.45, metal = 0.0 }\nsss = 0.6"),
    m("flame", "", "", FLAME),
    m("lamp_glow", "", "", "a = { set = \"\", rough = 0.4, metal = 0.0 }\nemissive = [16, 12, 8]"),
    m("leaf", "", "", LEAF),
    m("needles", "", "", NEEDLES),
    m("reed", "", "", REED),
];
pub fn find(name: &str) -> Option<&'static Mat> {
    ALL.iter().find(|m| m.name == name)
}
impl Mat {
    /// Tabelle für materials.toml. `name`: wie es im Spiel heißt, `size`: Kante der Kachel in Metern, `layer`: weitere
    /// Schlüssel der Oberfläche
    pub fn table(&self, name: &str, size: f32, layer: &str) -> String {
        let a = format!("{{ set = \"{name}\", size = {size:?}{layer} }}");
        let text = self.text.replace("{a}", &a).replace("{size}", &format!("{size:?}")).replace("{name}", name);
        format!("[{name}]\n{text}\n")
    }
}
