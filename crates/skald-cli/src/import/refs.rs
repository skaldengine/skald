//! Verweise eines Materials auf Bilder: welches Bild, welcher UV-Satz, wie verschoben, gedreht und gestreckt.
use glam::{Affine2, Mat2, Vec2};
use serde_json::Value;
use skald_read::gltf::{float, floats, index};

/// Wofür die fünf Bilder stehen
pub const ROLES: [&str; 5] = ["colour", "normal", "roughness", "occlusion", "emission"];

/// Texturverweise eines Materials in der Reihenfolge von [`ROLES`]
pub fn textures(m: &Value) -> [&Value; 5] {
    let p = &m["pbrMetallicRoughness"];
    let base = if p["baseColorTexture"].is_null() {
        &m["extensions"]["KHR_materials_pbrSpecularGlossiness"]["diffuseTexture"]
    } else {
        &p["baseColorTexture"]
    };
    [base, &m["normalTexture"], &p["metallicRoughnessTexture"], &m["occlusionTexture"], &m["emissiveTexture"]]
}

/// Von den UV der Datei zu denen eines Bilds
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Way {
    pub set: usize,
    pub by: Affine2,
}
impl Way {
    pub const PLAIN: Self = Self { set: 0, by: Affine2::IDENTITY };
    pub fn of(t: &Value) -> Self {
        let x = &t["extensions"]["KHR_texture_transform"];
        let (sin, cos) = float(&x["rotation"], 0.0).sin_cos();
        let turn = Mat2::from_cols(Vec2::new(cos, -sin), Vec2::new(sin, cos));
        Self {
            set: index(&x["texCoord"]).or(index(&t["texCoord"])).unwrap_or(0),
            by: Affine2::from_mat2_translation(
                turn * Mat2::from_diagonal(floats(&x["scale"], [1.0; 2]).into()),
                floats(&x["offset"], [0.0; 2]).into(),
            ),
        }
    }
    /// Von diesen UV zu denen von `to`. Nur wenn sich dabei jede Kachel auf ganze Kacheln legt, sonst entstünde
    /// beim Umrechnen eines Bilds eine Naht
    fn onto(&self, to: &Way) -> Option<Affine2> {
        if self.set != to.set || self.by.matrix2.determinant().abs() < 1e-9 {
            return None;
        }
        let m = to.by * self.by.inverse();
        let whole = |v: Vec2| (v - v.round()).abs().max_element() < 1e-3;
        (whole(m.matrix2.x_axis) && whole(m.matrix2.y_axis)).then_some(m)
    }
}

/// Die UV, nach denen sich das ganze Material richtet: der Satz des ersten Bilds, und darin die gröbste Teilung,
/// denn feinere lassen sich in ein grobes Bild hineinrechnen
pub fn lead(m: &Value) -> Way {
    let all: Vec<Way> = textures(m).into_iter().filter(|t| !t.is_null()).map(Way::of).collect();
    let Some(first) = all.first() else { return Way::PLAIN };
    let fits = |w: &&Way| w.set == first.set && all.iter().all(|o| o.set != w.set || w.onto(o).is_some());
    *all.iter().find(fits).unwrap_or(first)
}

/// Ein Bild und wie es in die Lage des Materials kommt
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pick {
    pub tex: usize,
    /// Von den UV des Materials zu denen des Bilds. `None`: beide sind gleich
    pub by: Option<Affine2>,
}
/// Bild hinter einem Verweis, passend zu den UV `lead`. `None`: es lässt sich nicht umrechnen
pub fn pick(t: &Value, lead: &Way) -> Option<Pick> {
    let by = lead.onto(&Way::of(t))?;
    let turned = Vec2::new(by.matrix2.x_axis.distance(Vec2::X), by.matrix2.y_axis.distance(Vec2::Y));
    let moved = by.translation - by.translation.round();
    let same = turned.max_element() < 1e-3 && moved.abs().max_element() < 1e-3;
    Some(Pick { tex: index(&t["index"])?, by: (!same).then_some(by) })
}

/// Drehung und Spiegelung eines Bilds gegen das Material, ohne seine Teilung. `None`: es liegt gerade
pub fn twist(by: &Affine2) -> Option<Mat2> {
    let (x, y) = (by.matrix2.x_axis, by.matrix2.y_axis);
    let straight = x.y.abs() < 1e-3 && y.x.abs() < 1e-3 && x.x > 0.0 && y.y > 0.0;
    (!straight).then(|| Mat2::from_cols(x.normalize_or(Vec2::X), y.normalize_or(Vec2::Y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn moved(scale: f32, offset: f32) -> Value {
        json!({"index": 3, "extensions": {"KHR_texture_transform": {"scale": [scale, scale], "offset": [offset, 0]}}})
    }
    #[test]
    fn the_coarsest_picture_leads() {
        let m = json!({"normalTexture": moved(8.0, 0.0), "occlusionTexture": moved(2.0, 0.0)});
        let w = lead(&m);
        assert_eq!(w.by.matrix2.x_axis, Vec2::new(2.0, 0.0));
        let p = pick(&m["normalTexture"], &w).unwrap();
        assert_eq!((p.tex, p.by.unwrap().matrix2.x_axis), (3, Vec2::new(4.0, 0.0)));
        assert_eq!(pick(&m["occlusionTexture"], &w).unwrap().by, None);
        assert_eq!(lead(&Value::Null), Way::PLAIN);
    }
    #[test]
    fn what_would_leave_a_seam_is_refused() {
        let w = Way::of(&moved(2.0, 0.0));
        assert!(pick(&moved(3.0, 0.0), &w).is_none(), "one and a half tiles");
        assert!(pick(&json!({"index": 0, "texCoord": 1}), &w).is_none(), "another set");
        assert!(pick(&moved(2.0, 1.0), &w).unwrap().by.is_none(), "a whole tile further is the same place");
        assert!(pick(&moved(2.0, 0.5), &w).unwrap().by.is_some());
        assert!(Way::of(&moved(0.0, 0.0)).onto(&w).is_none(), "a flat transform must not divide by zero");
    }
}
