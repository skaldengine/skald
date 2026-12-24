//! Lampen. Sie scheinen hier wie in glTF nach −z.
use super::nodes::{Build, Thing};
use serde_json::json;
use std::f64::consts::PI;

/// Lumen je Watt, wie Blender rechnet
const WATT: f64 = 683.0;

impl Build<'_> {
    pub fn lamp(&mut self, t: &Thing) {
        let (p, kind) = (t.prim, t.prim.kind.as_str());
        if ["DomeLight", "DomeLight_1", "GeometryLight", "PortalLight"].contains(&kind) {
            self.out.lose("These lights are left out. Set the sky in [env] of the scene instead", &p.name);
            return;
        }
        // Ältere Dateien schreiben die Namen ohne Vorsilbe
        let value = |n: &str| p.value(&format!("inputs:{n}")).or_else(|| p.value(n));
        let get = |n: &str, or: f64| value(n).and_then(|v| v.num()).unwrap_or(or);
        let far = kind == "DistantLight";
        let power = get("intensity", if far { 50_000.0 } else { 1.0 }) * get("exposure", 0.0).exp2();
        // Mit `normalize` ist es schon die ganze Lichtmenge, sonst zählt die leuchtende Fläche
        let even = get("normalize", 0.0) > 0.0;
        let (r, w, h) = (get("radius", 0.5), get("width", 1.0), get("height", 1.0));
        let area = |a: f64| if even { 1.0 } else { a };
        let candela = match kind {
            "DistantLight" => power,
            // Eine Kugel zeigt von jeder Seite ein Viertel ihrer Fläche
            "SphereLight" => power * area(4.0 * PI * r * r) / 4.0,
            "DiskLight" => power * area(PI * r * r),
            "CylinderLight" => power * area(2.0 * PI * r * get("length", 1.0)) / PI,
            _ => power * area(w * h),
        };
        let candela = if self.blender { candela * WATT } else { candela };
        if !self.blender {
            self.note("How bright lamps are differs between programs. Check the power of the lamps in the prefab");
        }
        if !(candela > 0.0 && candela < 1e12) {
            return;
        }
        let warm = (get("enableColorTemperature", 0.0) > 0.0).then(|| glow(get("colorTemperature", 6500.0)));
        let color = value("color").and_then(|v| v.rows::<3>().first().copied()).unwrap_or([1.0; 3]);
        let warm = warm.unwrap_or([1.0; 3]);
        let color: [f64; 3] = std::array::from_fn(|k| color[k] as f64 * warm[k]);
        let mut j = json!({"name": p.name, "color": color, "intensity": candela});
        let cone = get("shaping:cone:angle", 90.0);
        j["type"] = if far {
            "directional"
        } else if kind != "SphereLight" || cone < 89.0 {
            let (outer, soft) = (cone.clamp(1.0, 80.0).to_radians(), get("shaping:cone:softness", 0.0).clamp(0.0, 1.0));
            let inner = if kind == "SphereLight" { outer * (1.0 - soft) } else { 0.0 };
            j["spot"] = json!({"innerConeAngle": inner, "outerConeAngle": outer});
            "spot"
        } else {
            "point"
        }
        .into();
        self.out.lamp(t.node, j);
    }
}
/// Farbe eines glühenden Körpers bei so viel Kelvin, die hellste Farbe voll
fn glow(kelvin: f64) -> [f64; 3] {
    let t = kelvin.clamp(1000.0, 15_000.0) / 100.0;
    let screen = if t <= 66.0 {
        let blue = if t <= 19.0 { 0.0 } else { 138.52 * (t - 10.0).ln() - 305.04 };
        [255.0, 99.47 * t.ln() - 161.12, blue]
    } else {
        [329.7 * (t - 60.0).powf(-0.1332), 288.12 * (t - 60.0).powf(-0.0755), 255.0]
    };
    screen.map(|c| crate::project::linear((c / 255.0).clamp(0.0, 1.0) as f32) as f64)
}
