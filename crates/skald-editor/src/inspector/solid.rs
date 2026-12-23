//! Körper zum Anstoßen: ein neuer passt um sein Modell, und wechselt die Form, passt die Größe wieder dazu.
use crate::{editor::Cx, pose};
use anyhow::Result;
use glam::Vec3;
use skald_edit::{Project, ThingId, Value, json};

/// Ein Kasten um das Modell, ohne Modell einer von einem Meter
pub fn fresh(cx: &Cx, i: ThingId) -> Value {
    let name = cx.ed.docs.p.get(i, "model");
    let model = cx.live.as_ref().zip(name.as_ref().and_then(Value::as_str)).and_then(|(l, n)| l.a.models.get(n));
    let Some(m) = model else { return json!({ "shape": "box", "size": [0.5, 0.5, 0.5] }) };
    let half = ((m.max - m.min) * 0.5).max(Vec3::splat(0.01));
    let mid = (m.max + m.min) * 0.5;
    json!({ "shape": "box", "size": pose::round(half, 1000.0), "offset": pose::round(mid, 1000.0) })
}
/// Nach einer Änderung an `path`: Eine Kugel hat eine Zahl als Größe, ein Kasten drei, ein Netz gar keine
pub fn refit(p: &mut Project, i: ThingId, path: &str) -> Result<()> {
    let body = path == "collider.shape" || path.ends_with(".collider.shape");
    let volume = path == "shape" && p.info(i).is_some_and(|t| t.key == "volume");
    let Some(at) = path.strip_suffix("shape").filter(|_| body || volume) else { return Ok(()) };
    let Some(shape) = p.get(i, path).as_ref().and_then(Value::as_str).map(String::from) else { return Ok(()) };
    let (size, offset) = (format!("{at}size"), format!("{at}offset"));
    let old =
        p.get(i, &size).and_then(|v| v.as_array().map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>()));
    // Bei einem Teil eines Prefabs kann die Größe in dessen Datei stehen
    if old.is_none() && path != "collider.shape" {
        return Ok(());
    }
    match (sized(&shape, old.as_deref().unwrap_or_default()), old) {
        (Some(new), old) => {
            if old.as_ref() != Some(&new) {
                p.set(i, &size, json!(new))?;
            }
        }
        // Modell und Netz liegen genau aufeinander, der Versatz galt dem Kasten
        (None, Some(_)) => {
            p.unset(i, &size)?;
            if p.get(i, &offset).is_some() {
                p.unset(i, &offset)?;
            }
        }
        (None, None) => {}
    }
    Ok(())
}
/// Größe für diese Form, die von der alten behält, was passt. `None`: Sie hat keine
fn sized(shape: &str, old: &[f64]) -> Option<Vec<f64>> {
    let first = old.first().copied().unwrap_or(0.5);
    let high = old.get(1).copied().unwrap_or(first);
    match shape {
        "box" if old.len() == 3 => Some(old.to_vec()),
        // Aus Radius und halber Höhe
        "box" => Some(vec![first, high, first]),
        "sphere" => Some(vec![first]),
        "capsule" | "cylinder" => Some(vec![first, high]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_new_shape_gets_a_size_that_fits() {
        let b = [0.4, 1.8, 0.3];
        assert_eq!(sized("box", &b).unwrap(), b);
        assert_eq!(sized("sphere", &b).unwrap(), [0.4]);
        assert_eq!(sized("cylinder", &b).unwrap(), [0.4, 1.8]);
        assert_eq!(sized("box", &[0.4, 1.8]).unwrap(), [0.4, 1.8, 0.4]);
        assert_eq!(sized("box", &[]).unwrap(), [0.5, 0.5, 0.5]);
        assert_eq!([sized("mesh", &b), sized("hull", &b), sized("none", &[])], [None, None, None]);
    }
    #[test]
    fn the_triangles_of_a_model_need_no_size() {
        let d = std::env::temp_dir().join(format!("skald-solid-{}", std::process::id()));
        std::fs::create_dir_all(d.join("scenes")).unwrap();
        let t = "[[entity]]\nmodel = \"a\"\ncollider = { shape = \"mesh\", size = [1, 1, 1], offset = [0, 1, 0] }\n";
        std::fs::write(d.join("scenes/a.toml"), t).unwrap();
        let mut p = Project::new(d.clone());
        p.open_scene("a").unwrap();
        let i = p.things("scenes/a.toml")[0];
        refit(&mut p, i, "collider.shape").unwrap();
        assert_eq!((p.get(i, "collider.size"), p.get(i, "collider.offset")), (None, None));
        p.set(i, "collider.shape", json!("cylinder")).unwrap();
        refit(&mut p, i, "collider.shape").unwrap();
        assert_eq!(p.get(i, "collider.size"), Some(json!([0.5, 0.5])));
        std::fs::remove_dir_all(d).ok();
    }
}
