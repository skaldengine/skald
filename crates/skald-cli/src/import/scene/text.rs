//! Eine Szene als TOML: Dinge, Reihen gleicher Dinge, Kameras und die Hauptdatei mit Licht und Blick.
use super::group::Row;
use crate::import::solid::Solid;
use glam::{EulerRot, Vec3};
use skald_read::gltf::Camera;

/// Modell mit seinen Angaben und Plätzen
pub struct Thing<'a> {
    pub name: &'a str,
    /// Ohne Modell bleibt nur ein Körper
    pub model: Option<&'a str>,
    pub visible: bool,
    /// Zeilen wie `glow = 1`
    pub keys: String,
    pub body: Solid,
    pub rows: &'a [Row],
}
pub fn digits(x: f32, n: usize) -> String {
    let s = format!("{x:.n$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { s.as_str() };
    if s == "-0" { "0".into() } else { s.into() }
}
pub fn place(p: Vec3) -> [String; 3] {
    p.to_array().map(|x| digits(x, 4))
}
/// Drehung um y, x und z in Grad
fn angles(r: &Row) -> [String; 3] {
    let (y, x, z) = r.turn.to_euler(EulerRot::YXZ);
    [y, x, z].map(|a| digits(a.to_degrees(), 3))
}
pub fn even(s: Vec3) -> bool {
    s.max_element() - s.min_element() <= 1e-3 * s.max_element()
}
/// Eine Zahl, wenn es nach allen Seiten gleich ist, sonst drei
fn sizes(s: Vec3, one: bool) -> Vec<String> {
    if one { vec![digits(s.element_sum() / 3.0, 5)] } else { s.to_array().map(|x| digits(x, 5)).into() }
}
/// Passt ein einfacher Körper noch, wenn das Ding so gestreckt ist?
pub fn fits(body: &Solid, rows: &[Row]) -> bool {
    let round = |a: f32, b: f32| (a - b).abs() <= 0.03 * a.max(b);
    rows.iter().all(|r| match body.shape {
        "sphere" => round(r.scale.max_element(), r.scale.min_element()),
        "cylinder" => round(r.scale.x, r.scale.z),
        _ => true,
    })
}
/// Einmal da: ein Ding mit Namen. Mehrmals: eine Zeile je Platz
pub fn thing(t: &Thing) -> String {
    let model = t.model.map_or(String::new(), |m| format!("model = \"{m}\"\n"));
    let hidden = if t.visible { "" } else { "visible = false\n" };
    let rest = format!("{hidden}{}{}", t.keys, t.body.line());
    if let [r] = t.rows {
        let mut s = format!("\n[[entity]]\nname = \"{}\"\n{model}pos = [{}]\n", t.name, place(r.pos).join(", "));
        let turn = angles(r);
        if turn.iter().any(|a| a != "0") {
            s += &format!("rot = [{}]\n", turn.join(", "));
        }
        match &sizes(r.scale, even(r.scale))[..] {
            [one] if one == "1" => {}
            [one] => s += &format!("scale = {one}\n"),
            all => s += &format!("scale = [{}]\n", all.join(", ")),
        }
        return s + &rest;
    }
    let one = t.rows.iter().all(|r| even(r.scale));
    let columns = if one { "" } else { "columns = \"x y z yaw pitch roll scale_x scale_y scale_z\"\n" };
    let mut s = format!("\n[[place]]\n{model}{rest}{columns}rows = \"\"\"\n");
    for r in t.rows {
        let mut v: Vec<String> = place(r.pos).into_iter().chain(angles(r)).collect();
        v.extend(sizes(r.scale, one));
        // Am Ende darf fehlen, was der Vorgabe entspricht
        let usual = |n: usize| if n > 6 { "1" } else { "0" };
        while v.len() > 3 && v[v.len() - 1] == usual(v.len()) {
            v.pop();
        }
        s += &(v.join(" ") + "\n");
    }
    s + "\"\"\"\n"
}
/// Eine Kamera als Ort, den ein Skript findet. `c`: Lage in der Szene
pub fn mark(name: &str, c: &Camera) -> String {
    let turn = [(-c.dir.x).atan2(-c.dir.z), c.dir.y.clamp(-1.0, 1.0).asin()].map(|a| digits(a.to_degrees(), 3));
    format!(
        "\n[[entity]]\nname = \"{name}\"\npos = [{}]\nrot = [{}, 0]\ntags = [\"camera\"]   # fov = {}\n",
        place(c.pos).join(", "),
        turn.join(", "),
        digits(c.fov, 1)
    )
}
/// Richtung zur Sonne und ihre Farbe
pub struct Sun {
    pub to: Vec3,
    pub color: Vec3,
}
impl Sun {
    /// Himmelsrichtung und Höhe, wie sie in `[env]` stehen. Unter dem Horizont wäre es Nacht
    pub fn angles(&self) -> [String; 2] {
        let turn = self.to.z.atan2(self.to.x).to_degrees().rem_euclid(360.0);
        [digits(turn, 1), digits(self.to.y.clamp(-1.0, 1.0).asin().to_degrees().max(3.0), 1)]
    }
}
/// Hauptdatei: ein klarer Tag mit der Sonne und der Kamera der Datei. `lo`, `hi`: Ecken der ganzen Szene
pub fn head(name: &str, sun: &Sun, camera: Option<&Camera>, [lo, hi]: [Vec3; 2]) -> String {
    let mid = (lo + hi) * 0.5;
    let (pos, dir, fov) = match camera {
        Some(c) => (c.pos, c.dir, c.fov),
        // Schräg von oben auf alles
        None => {
            let from = Vec3::new(0.55, 0.45, 0.70).normalize();
            (mid + from * ((hi - lo).length() * 1.1).max(2.0), -from, 45.0)
        }
    };
    let far = Some((mid - pos).dot(dir)).filter(|d| *d > 1.0).unwrap_or(5.0);
    let [turn, height] = sun.angles();
    let color = sun.color / sun.color.max_element().max(1e-3);
    format!(
        "# {name}: light and view. The things stand in scenes/{name}/. All keys: skald docs scene-format\n\
         height = \"none\"             # only things with a collider carry\n\n[env]\nsun_angle = {turn}\n\
         sun_height = {height}\nsun_color = [{}]\nsun_strength = 8\nsun_size = 1\nmoon = false\nclouds = 0.35\n\
         aurora = 0\nzenith = [0.075, 0.18, 0.42]\nhorizon = [0.46, 0.54, 0.64]\nfog = 0.002\nexposure = 1\n\
         vignette = 0.2\nsnowfall = 0\nsnow_cover = 0\n\n[camera]\npos = [{}]\ntarget = [{}]\nfov = {}\n",
        color.to_array().map(|x| digits(x, 3)).join(", "),
        place(pos).join(", "),
        place(pos + dir * far).join(", "),
        digits(fov, 1)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;
    fn row(x: f32, turn: f32, scale: Vec3) -> Row {
        Row { pos: Vec3::X * x, turn: Quat::from_rotation_y(turn.to_radians()), scale }
    }
    fn of(rows: &[Row]) -> String {
        thing(&Thing { name: "t", model: Some("t"), visible: true, keys: String::new(), body: Solid::MESH, rows })
    }
    #[test]
    fn rows_are_short() {
        let s = of(&[row(1.0, 0.0, Vec3::ONE), row(-0.00001, 90.0, Vec3::ONE), row(2.5, 0.0, Vec3::splat(2.0))]);
        assert!(s.contains("\n1 0 0\n0 0 0 90\n2.5 0 0 0 0 0 2\n") && !s.contains("columns"), "{s}");
        let s = of(&[row(1.0, 0.0, Vec3::ONE), row(2.0, 0.0, Vec3::new(1.0, 2.0, 1.0))]);
        assert!(s.contains("scale_z\"\n") && s.contains("\n1 0 0\n2 0 0 0 0 0 1 2\n"), "{s}");
        let s = of(&[row(100.0, -45.0, Vec3::splat(0.5))]);
        assert!(s.contains("pos = [100, 0, 0]\nrot = [-45, 0, 0]\nscale = 0.5\ncollider"), "{s}");
        assert!(!of(&[row(0.0, 0.0, Vec3::ONE)]).contains("scale"));
    }
    #[test]
    fn stretched_balls_are_no_balls() {
        let ball = Solid::plain("sphere");
        let long = Vec3::new(1.0, 2.0, 1.0);
        assert!(fits(&ball, &[row(0.0, 0.0, Vec3::splat(3.0))]) && !fits(&ball, &[row(0.0, 0.0, long)]));
        assert!(fits(&Solid::plain("cylinder"), &[row(0.0, 0.0, long)]));
    }
}
