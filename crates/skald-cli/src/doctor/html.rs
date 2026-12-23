//! Der Bericht als eine einzige HTML-Datei, Bilder eingeschlossen. Wer sie verschickt, kann vorher alles ansehen.
//! Dieselben Angaben stehen noch einmal als JSON darin, für Programme.
use super::{scrub::scrub, trial::Trial};
use anyhow::Result;
use serde_json::Value;

const STYLE: &str = "body{font:15px/1.5 system-ui,sans-serif;background:#14161a;color:#dde;margin:2rem auto;\
max-width:1200px;padding:0 1rem}h1,h2{font-weight:500}table{border-collapse:collapse;margin:1rem 0}\
td,th{padding:.3rem .8rem;border-bottom:1px solid #333a45;text-align:left;vertical-align:top}\
img{width:100%;display:block}.row{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:.8rem}\
figure{margin:0}figcaption,.dim{color:#9ab}pre{white-space:pre-wrap;background:#0d0f12;padding:1rem;overflow:auto}\
.bad{color:#ff9d8a}";

pub fn page(v: &Value, trials: &[Trial]) -> Result<String> {
    let mut h =
        format!("<!doctype html><html lang=en><meta charset=utf-8><title>Skald report</title><style>{STYLE}</style>");
    h += "<h1>Skald report</h1><p class=dim>Made by <code>skald doctor --report</code>. It contains the hardware, \
          times, pictures of the game and error messages below, and nothing else.</p>";
    for w in v["warnings"].as_array().into_iter().flatten() {
        h += &format!("<p class=bad>{}</p>", safe(w));
    }
    h += "<h2>Computer</h2><table>";
    for k in ["skald", "system", "threads", "game", "validation_layer"] {
        h += &format!("<tr><td>{k}<td>{}", safe(&v[k]));
    }
    for c in v["cards"].as_array().into_iter().flatten() {
        let miss = c["missing"].as_array().map_or(0, Vec::len);
        let fit = if miss == 0 { "suitable".into() } else { format!("lacks {}", safe(&c["missing"])) };
        let [name, driver, vulkan, memory] = ["name", "driver", "vulkan", "memory_mb"].map(|k| safe(&c[k]));
        h += &format!("<tr><td>card<td>{name}, driver {driver}, Vulkan {vulkan}, {memory} MB: {fit}");
    }
    h += "</table><h2>Optional features</h2><table>";
    for f in v["features"].as_array().into_iter().flatten() {
        let [name, state, used, other] = ["name", "state", "for", "without_it"].map(|k| safe(&f[k]));
        h += &format!("<tr><td>{name}<td>{state}<td>{used}<td class=dim>otherwise: {other}");
    }
    h += "</table>";
    h += &times(trials);
    h += &pictures(trials)?;
    for t in trials {
        h += &format!("<h2>Messages: {}</h2><p>{}</p><pre>", t.name, safe(&t.facts["end"]));
        t.facts["messages"].as_array().into_iter().flatten().for_each(|l| h += &(safe(l) + "\n"));
        let mut seen = std::collections::BTreeSet::new();
        let all = t.shots.iter().flat_map(|s| s.facts["validation"].as_array().into_iter().flatten());
        all.filter(|m| seen.insert(m.to_string())).for_each(|m| h += &(safe(m) + "\n"));
        h += "</pre>";
    }
    if let Some(c) = v["last_crash"].as_str() {
        h += &format!("<h2>Last crash</h2><pre>{}</pre>", escape(c));
    }
    // Ein schließendes Etikett im Text würde den Abschnitt beenden
    let json = scrub(&serde_json::to_string(v)?).replace("</", "<\\/");
    h += &format!("<script type=application/json id=report>{json}</script></html>");
    Ok(h)
}
/// Zeit je Bild und Durchlauf
fn times(trials: &[Trial]) -> String {
    let mut h = "<h2>Time on the graphics card</h2><table><tr><th>view".to_string();
    trials.iter().for_each(|t| h += &format!("<th>{}", t.name));
    let first = trials.iter().max_by_key(|t| t.shots.len());
    for (i, s) in first.iter().flat_map(|t| t.shots.iter().enumerate()) {
        h += &format!("<tr><td>{}", safe(&s.facts["name"]));
        for t in trials {
            let ms = t.shots.get(i).map_or("–".into(), |s| format!("{} ms", s.facts["gpu_ms"]));
            h += &format!("<td>{ms}");
        }
    }
    h + "</table>"
}
/// Je Ansicht eine Zeile mit den Bildern aller Durchläufe
fn pictures(trials: &[Trial]) -> Result<String> {
    let mut h = "<h2>Pictures</h2>".to_string();
    let n = trials.iter().map(|t| t.shots.len()).max().unwrap_or(0);
    for i in 0..n {
        h += "<div class=row>";
        for (t, s) in trials.iter().filter_map(|t| Some((t, t.shots.get(i)?))) {
            let px = base64(&std::fs::read(&s.file)?);
            let name = safe(&s.facts["name"]);
            h += &format!("<figure><img alt=\"{name}\" src=\"data:image/jpeg;base64,{px}\">");
            h += &format!("<figcaption>{name}, {}</figcaption></figure>", t.name);
        }
        h += "</div>";
    }
    Ok(h)
}

/// Text für die Seite, ohne Persönliches. Bilder gehen nicht hier durch: In base64 steht zufällig jeder kurze Name
fn escape(s: &str) -> String {
    scrub(s).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
fn safe(v: &Value) -> String {
    escape(&v.as_str().map_or_else(|| v.to_string(), String::from))
}
fn base64(d: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len().div_ceil(3) * 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            s.push(if k <= c.len() { ABC[(n >> (18 - 6 * k) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base64_like_everybody() {
        let all = [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")];
        all.iter().for_each(|(a, b)| assert_eq!(base64(a.as_bytes()), *b));
    }
    #[test]
    fn text_cannot_break_out() {
        let v = serde_json::json!({"game": "<script>x</script>", "warnings": ["a < b"]});
        let p = page(&v, &[]).unwrap();
        assert!(p.contains("&lt;script&gt;x") && p.contains("a &lt; b"));
        assert_eq!(p.matches("</script>").count(), 1);
    }
}
