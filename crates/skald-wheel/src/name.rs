use crate::{AXES, Role};

const HAT: [&str; 4] = ["HatUp", "HatDown", "HatLeft", "HatRight"];
const ROLES: [(&str, [&str; 2]); 6] = [
    ("Throttle", ["Throttle pedal", "Gaspedal"]),
    ("Brake", ["Brake pedal", "Bremspedal"]),
    ("Clutch", ["Clutch pedal", "Kupplungspedal"]),
    ("Handbrake", ["Handbrake lever", "Handbremse"]),
    ("SteerLeft", ["Wheel left", "Lenkrad links"]),
    ("SteerRight", ["Wheel right", "Lenkrad rechts"]),
];
const HATS: [[&str; 2]; 4] = [
    ["Hat up", "Steuerkreuz oben"],
    ["Hat down", "Steuerkreuz unten"],
    ["Hat left", "Steuerkreuz links"],
    ["Hat right", "Steuerkreuz rechts"],
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spot {
    Role(Role),
    Steer(bool),
    Hat(usize),
    Button(usize),
    Axis(usize),
}
pub(crate) fn split(name: &str) -> (Option<&str>, &str) {
    name.split_once(':').map_or((None, name), |(id, rest)| (Some(id), rest))
}
pub(crate) fn spot(name: &str) -> Option<Spot> {
    let number = |head: &str, most: usize| {
        let n: usize = name.strip_prefix(head)?.parse().ok()?;
        (1..=most).contains(&n).then(|| n - 1)
    };
    if let Some(r) = Role::PEDALS.iter().find(|r| r.name() == name) {
        return Some(Spot::Role(*r));
    }
    match name {
        "SteerLeft" => return Some(Spot::Steer(false)),
        "SteerRight" => return Some(Spot::Steer(true)),
        _ => {}
    }
    let hat = HAT.iter().position(|h| *h == name).map(Spot::Hat);
    hat.or_else(|| number("Button", 128).map(Spot::Button)).or_else(|| number("Axis", AXES).map(Spot::Axis))
}
fn device(id: &str) -> bool {
    let parts: Vec<&str> = id.split('_').collect();
    let hex = |s: &&str| s.len() == 4 && s.bytes().all(|b| b.is_ascii_hexdigit());
    parts.len() >= 2 && parts[..2].iter().all(hex) && parts[2..].iter().all(|n| n.parse::<u8>().is_ok())
}
pub fn check(name: &str) -> bool {
    let (id, rest) = split(name);
    spot(rest).is_some() && id.is_none_or(device)
}
pub fn names() -> impl Iterator<Item = &'static str> {
    ROLES.iter().map(|r| r.0).chain(HAT)
}
pub(crate) fn hat(k: usize) -> &'static str {
    HAT[k]
}
pub fn label(name: &str, german: bool) -> String {
    let (id, rest) = split(name);
    let k = german as usize;
    let text = match spot(rest) {
        Some(Spot::Hat(h)) => HATS[h][k].to_string(),
        Some(Spot::Button(n)) => format!("{} {}", ["Wheel button", "Lenkradtaste"][k], n + 1),
        Some(Spot::Axis(n)) => format!("{} {}", ["Axis", "Achse"][k], n + 1),
        Some(_) => ROLES.iter().find(|r| r.0 == rest).map_or(rest, |r| r.1[k]).to_string(),
        None => rest.to_string(),
    };
    match (id, spot(rest)) {
        (Some(_), Some(Spot::Button(n))) => format!("{} {}", ["Extra button", "Zusatztaste"][k], n + 1),
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_known_or_refused() {
        for good in ["Throttle", "SteerLeft", "Button1", "Button128", "Axis8", "044f_b66e:Button3", "044f_b66e_2:HatUp"]
        {
            assert!(check(good), "{good}");
        }
        for bad in ["Button0", "Button129", "Axis9", "throttle", "South", "xyz:Button1", "044f:Button1", ""] {
            assert!(!check(bad), "{bad}");
        }
        assert!(names().all(check));
    }
    #[test]
    fn every_name_has_a_text_in_both_languages() {
        for n in names().chain(["Button3", "Axis2"]) {
            assert!(label(n, false) != n && label(n, true) != n, "{n}");
        }
        assert_eq!(label("044f_b66e:Button3", false), "Extra button 3");
    }
}
