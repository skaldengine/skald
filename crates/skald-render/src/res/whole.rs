use super::MaterialDesc;
use anyhow::{Result, ensure};

fn beside(d: &MaterialDesc) -> Option<&'static str> {
    let on = |k: Option<f32>| k.is_some_and(|k| k > 0.0);
    let all = [
        (d.b.is_some(), "b"),
        (d.c.is_some(), "c"),
        (!d.layers.is_empty(), "layers"),
        (!["", "road"].contains(&d.special.as_str()), "special"),
        (d.glass.is_some(), "glass"),
        (d.veil.is_some(), "veil"),
        (d.decal.is_some(), "decal"),
        (d.paint.is_some(), "paint"),
        (d.fabric.is_some(), "fabric"),
        (d.cloth, "cloth"),
        (d.fur, "fur"),
        (d.groom.is_some(), "groom"),
        (d.skin.is_some(), "skin"),
        (on(d.wear), "wear"),
        (on(d.folds), "folds"),
        (d.moss > 0.0, "moss"),
        (d.pane > 0.0, "pane"),
    ];
    all.into_iter().find(|k| k.0).map(|k| k.1)
}
impl MaterialDesc {
    pub(crate) fn may_paint(&self, why: &[&str]) -> bool {
        !self.shader_paints && !why.contains(&"special") && beside(self).is_none()
    }
}
pub(super) fn check(name: &str, d: &MaterialDesc) -> Result<()> {
    if !d.shader_paints {
        return Ok(());
    }
    ensure!(
        d.shader.is_some(),
        "Material '{name}': shader_paints = true says that a shader of the game paints the surface. Add \
         `shader = \"name\"`, or remove it"
    );
    let more = beside(d);
    ensure!(
        more.is_none(),
        "Material '{name}': with shader_paints = true the shader paints the whole surface, so `{}` would never be seen. \
         Remove one of the two",
        more.unwrap_or_default()
    );
    Ok(())
}

#[test]
fn a_surface_has_one_painter() {
    let of = |keys: &str| -> Result<()> {
        check("fern", &serde_json::from_str(&format!("{{\"shader_paints\": true, {keys}}}"))?)
    };
    let own = |keys: &str| of(&format!("\"shader\": \"fern\", {keys}"));
    assert!(own(r#""a": {"set": "fern", "relief": 0.02, "depth": 0.1}, "wear": 0"#).is_ok());
    assert!(own(r#""cutout": true, "two_sided": true, "keep_normals": true, "sss": 0.4, "special": "road""#).is_ok());
    assert!(of(r#""cutout": true"#).unwrap_err().to_string().contains("Add `shader = \"name\"`"));
    for (keys, name) in [
        (r#""b": {}"#, "b"),
        (r#""layers": [{"a": {"set": "moss"}}]"#, "layers"),
        (r#""special": "terrain""#, "special"),
        (r#""veil": {}"#, "veil"),
        (r#""decal": {}"#, "decal"),
        (r#""cloth": true"#, "cloth"),
        (r#""wear": 0.5"#, "wear"),
        (r#""pane": 0.5"#, "pane"),
    ] {
        let says = own(keys).unwrap_err().to_string();
        assert!(says.starts_with("Material 'fern': ") && says.contains(&format!("so `{name}` would")), "{says}");
    }
}
