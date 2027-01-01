use crate::{
    engine::{
        Eye,
        measure::{count, measure_apart, r2},
    },
    session::Session,
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_gpu::PartTime;
use skald_render::Counted;

const SHOWN: usize = 20;
const APART: &str = "Measured a second time, with the parts of a pass one after the other. Without that they run \
                     side by side, so the sum is a little higher than the pass in 'passes'. Compare the parts with \
                     each other.";
const WHOLE: &str = "No pass of this picture comes apart. That works for 'materials' when the card draws with rays.";
const COUNTS: &str = "Counts of one picture, not times. Triangles and clusters are what was drawn after everything \
                      hidden was left out, pixels where it is in front. Glass, water, hair and effects are not in it.";

pub fn add(j: &mut Value, s: &mut Session, eye: &Eye, frames: u32, passes: &[(String, f32)]) -> Result<()> {
    let apart = measure_apart(&mut s.e, eye, frames)?;
    j["parts"] = table(&apart.parts, passes);
    if let Some(c) = count(&mut s.e, eye)? {
        let [w, h] = s.e.r.render_size();
        j["counted"] = counted(&c, w * h);
    }
    Ok(())
}
fn table(parts: &[PartTime], passes: &[(String, f32)]) -> Value {
    if parts.is_empty() {
        return json!({ "note": WHOLE });
    }
    let mut j = json!({ "note": APART });
    for (pass, ms) in passes {
        let mut own: Vec<&PartTime> = parts.iter().filter(|p| p.pass == *pass).collect();
        if own.is_empty() {
            continue;
        }
        own.sort_by(|a, b| b.ms.total_cmp(&a.ms));
        let rows: Vec<Value> = own.iter().map(|p| json!([p.part, p.program, r2(p.ms)])).collect();
        let sum = own.iter().map(|p| p.ms).sum();
        j[pass] = json!({ "ms": r2(*ms), "sum": r2(sum), "columns": ["part", "program", "ms"], "rows": rows });
    }
    j
}
fn counted(c: &Counted, pixels: u32) -> Value {
    let share = |n: u32| r2(n as f32 * 100.0 / pixels.max(1) as f32);
    let models = c.models.iter().map(|(n, m)| json!([n, m.triangles, m.clusters, share(m.pixels)]));
    let materials = c.materials.iter().map(|m| json!([m.name, m.shader, share(m.pixels)]));
    json!({
        "note": COUNTS,
        "models": short(models, &["model", "triangles", "clusters", "pixels_percent"]),
        "materials": short(materials, &["material", "shader", "pixels_percent"]),
    })
}
fn short(rows: impl ExactSizeIterator<Item = Value>, columns: &[&str]) -> Value {
    let more = rows.len().saturating_sub(SHOWN);
    json!({ "columns": columns, "rows": rows.take(SHOWN).collect::<Vec<_>>(), "more": more })
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_render::{Coat, Share};

    #[test]
    fn parts_stand_under_their_pass_and_the_longest_comes_first() {
        let part = |part, ms| PartTime { pass: "materials".into(), part, program: "a.slang [b]".into(), ms };
        let passes = [("light".to_string(), 3.0), ("materials".to_string(), 2.0)];
        let j = table(&[part("landscape", 0.5), part("with a shader", 1.75)], &passes);
        let rows = json!([["with a shader", "a.slang [b]", 1.75], ["landscape", "a.slang [b]", 0.5]]);
        assert_eq!((&j["materials"]["rows"], &j["materials"]["ms"]), (&rows, &json!(2.0)));
        assert_eq!((&j["materials"]["sum"], &j["note"], j.get("light")), (&json!(2.25), &json!(APART), None));
        assert_eq!(table(&[], &passes), json!({ "note": WHOLE }));
    }
    #[test]
    fn a_long_count_is_cut_and_says_so() {
        let share = Share { triangles: 9, clusters: 2, pixels: 50 };
        let coat = Coat { name: "bark".into(), shader: Some("fir".into()), pixels: 25 };
        let c = Counted { models: vec![("fir".into(), share); SHOWN + 3], materials: vec![coat] };
        let j = counted(&c, 200);
        assert_eq!((&j["models"]["rows"][0], &j["models"]["more"]), (&json!(["fir", 9, 2, 25.0]), &json!(3)));
        assert_eq!(j["models"]["rows"].as_array().map(Vec::len), Some(SHOWN));
        assert_eq!((&j["materials"]["rows"], &j["materials"]["more"]), (&json!([["bark", "fir", 12.5]]), &json!(0)));
    }
}
