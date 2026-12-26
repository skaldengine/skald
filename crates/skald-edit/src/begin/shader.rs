use anyhow::{Context, Result, ensure};

pub const BLANK: [(&str, &str); 6] = [
    ("surface", include_str!("shaders/surface.slang")),
    ("decal", include_str!("shaders/decal.slang")),
    ("water", include_str!("shaders/water.slang")),
    ("particles", include_str!("shaders/particles.slang")),
    ("picture", include_str!("shaders/picture.slang")),
    ("light", include_str!("shaders/light.slang")),
];

pub fn text(kind: &str) -> Result<&'static str> {
    let known = || BLANK.map(|b| b.0).join(", ");
    let found = BLANK.iter().find(|b| b.0 == kind).map(|b| b.1);
    found.with_context(|| {
        format!("a shader cannot begin like '{kind}'. Here are: {}. Ready ones: skald recipe hologram --save", known())
    })
}
pub fn name(name: &str) -> Result<String> {
    let n = name.trim().trim_start_matches("shaders/").trim_end_matches(".slang");
    let n = n.to_lowercase().replace([' ', '-', '.'], "_");
    let fine = !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    ensure!(fine, "The name of a shader may only have letters from a to z, digits and _. Choose another one");
    Ok(n)
}
pub fn named(text: &str, old: &str, new: &str) -> String {
    let text = text.replace("\r\n", "\n");
    if old.is_empty() {
        return text.replace("NAME", new);
    }
    let text = text.replace(&format!("shader = \"{old}\""), &format!("shader = \"{new}\""));
    text.replace(&format!("screen(\"{old}\""), &format!("screen(\"{new}\""))
}
