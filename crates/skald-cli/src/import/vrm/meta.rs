//! Wer eine VRM-Figur gemacht hat und was er nicht erlaubt. Das steht in jeder dieser Dateien.
use super::list;
use serde_json::Value;
use skald_read::gltf::Doc;

/// Zwei Sätze: wer es war, und was in einem Spiel zu beachten ist
pub struct Terms {
    pub by: String,
    pub limits: String,
}
/// Fremder Text für eine Zeile: keine Umbrüche, nicht endlos
fn line(v: &Value) -> Option<String> {
    let s: String = v.as_str()?.chars().take(160).map(|c| if c.is_control() { ' ' } else { c }).collect();
    Some(s.trim().to_string()).filter(|s| !s.is_empty())
}
pub fn terms(d: &Doc) -> Option<Terms> {
    let x = &d.j["extensions"];
    let (old, new) = (&x["VRM"]["meta"], &x["VRMC_vrm"]["meta"]);
    let m = if new.is_object() { new } else { old };
    if !m.is_object() {
        return None;
    }
    let is = |k: &str, v: &[&str]| m[k].as_str().is_some_and(|s| v.contains(&s));
    let no = |k: &str| m[k].as_bool() == Some(false);
    let mut limits = vec![];
    let mut put = |on: bool, what: &'static str| {
        if on {
            limits.push(what);
        }
    };
    put(
        is("allowedUserName", &["OnlyAuthor", "ExplicitlyLicensedPerson"])
            || is("avatarPermission", &["onlyAuthor", "onlySeparatelyLicensedPerson"]),
        "use by others without asking the author",
    );
    put(
        is("commercialUssageName", &["Disallow"]) || is("commercialUsage", &["personalNonProfit"]),
        "games that earn money",
    );
    put(is("violentUssageName", &["Disallow"]) || no("allowExcessivelyViolentUsage"), "violent games");
    put(is("modification", &["prohibited"]), "changing the figure");
    put(is("licenseName", &["Redistribution_Prohibited"]) || no("allowRedistribution"), "passing the file on");
    // Ohne Angabe gilt in Fassung 1 das Strengste
    put(new.is_object() && m["avatarPermission"].is_null(), "use by others without asking the author");
    let makers: Vec<String> = match line(&m["author"]) {
        Some(a) => vec![a],
        None => list(&m["authors"]).take(8).filter_map(line).collect(),
    };
    let title = line(&m["title"]).or_else(|| line(&m["name"])).unwrap_or_else(|| "This figure".into());
    let by = if makers.is_empty() { "an unnamed author".into() } else { makers.join(", ") };
    let licence = ["licenseName", "licenseUrl", "otherLicenseUrl", "otherPermissionUrl"];
    let licence: Vec<String> = licence.iter().filter_map(|k| line(&m[*k])).collect();
    let licence = if licence.is_empty() { String::new() } else { format!(", licence {}", licence.join(", ")) };
    let limits = match limits.is_empty() {
        true => "Read the licence before you publish the game".into(),
        false => format!("The file does not allow: {}. Ask the author if you need it", limits.join(", ")),
    };
    Some(Terms { by: format!("'{title}' was made by {by}{licence}"), limits })
}
