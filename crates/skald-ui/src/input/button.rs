use super::Device;
use anyhow::{Result, bail};

const KEYS: [(&str, &str, &str); 65] = [
    ("Space", "Space", "Leertaste"),
    ("Enter", "Enter", "Enter"),
    ("Escape", "Esc", "Esc"),
    ("Tab", "Tab", "Tab"),
    ("Backspace", "Backspace", "Backspace"),
    ("Delete", "Del", "Entf"),
    ("Insert", "Ins", "Einfg"),
    ("Home", "Home", "Pos1"),
    ("End", "End", "Ende"),
    ("PageUp", "Page up", "Bild auf"),
    ("PageDown", "Page down", "Bild ab"),
    ("ArrowUp", "Up arrow", "Pfeil oben"),
    ("ArrowDown", "Down arrow", "Pfeil unten"),
    ("ArrowLeft", "Left arrow", "Pfeil links"),
    ("ArrowRight", "Right arrow", "Pfeil rechts"),
    ("ShiftLeft", "Shift", "Umschalt"),
    ("ShiftRight", "Right shift", "Umschalt rechts"),
    ("ControlLeft", "Ctrl", "Strg"),
    ("ControlRight", "Right ctrl", "Strg rechts"),
    ("AltLeft", "Alt", "Alt"),
    ("AltRight", "Alt gr", "Alt Gr"),
    ("SuperLeft", "Super", "Super"),
    ("SuperRight", "Right super", "Right super"),
    ("CapsLock", "Caps", "Feststell"),
    ("NumLock", "Num", "Num"),
    ("ScrollLock", "Scroll", "Rollen"),
    ("PrintScreen", "Print", "Druck"),
    ("Pause", "Pause", "Pause"),
    ("ContextMenu", "Menu", "Menü"),
    ("Minus", "-", "-"),
    ("Equal", "=", "="),
    ("BracketLeft", "[", "["),
    ("BracketRight", "]", "]"),
    ("Backslash", "\\", "\\"),
    ("IntlBackslash", "<", "<"),
    ("IntlRo", "Ro", "Ro"),
    ("IntlYen", "Yen", "Yen"),
    ("Semicolon", ";", ";"),
    ("Quote", "'", "'"),
    ("Backquote", "`", "`"),
    ("Comma", ",", ","),
    ("Period", ".", "."),
    ("Slash", "/", "/"),
    ("NumpadAdd", "Num +", "Num +"),
    ("NumpadSubtract", "Num -", "Num -"),
    ("NumpadMultiply", "Num *", "Num *"),
    ("NumpadDivide", "Num /", "Num /"),
    ("NumpadDecimal", "Num .", "Num ."),
    ("NumpadEnter", "Num enter", "Num Enter"),
    ("NumpadEqual", "Num =", "Num ="),
    ("NumpadComma", "Num ,", "Num ,"),
    ("MouseLeft", "Left mouse", "Linke Maustaste"),
    ("MouseRight", "Right mouse", "Rechte Maustaste"),
    ("MouseMiddle", "Middle mouse", "Mittlere Maustaste"),
    ("MouseBack", "Mouse 4", "Maustaste 4"),
    ("MouseForward", "Mouse 5", "Maustaste 5"),
    ("WheelUp", "Wheel up", "Rad hoch"),
    ("WheelDown", "Wheel down", "Rad runter"),
    ("Convert", "Convert", "Convert"),
    ("NonConvert", "Non convert", "Non convert"),
    ("KanaMode", "Kana", "Kana"),
    ("Lang1", "Lang 1", "Lang 1"),
    ("Lang2", "Lang 2", "Lang 2"),
    ("BrowserBack", "Browser back", "Browser back"),
    ("BrowserForward", "Browser fwd", "Browser fwd"),
];
const PAD: [(&str, &str, &str); 25] = [
    ("South", "A", "Cross"),
    ("East", "B", "Circle"),
    ("West", "X", "Square"),
    ("North", "Y", "Triangle"),
    ("LeftTrigger", "LB", "L1"),
    ("RightTrigger", "RB", "R1"),
    ("LeftTrigger2", "LT", "L2"),
    ("RightTrigger2", "RT", "R2"),
    ("LeftThumb", "LS", "L3"),
    ("RightThumb", "RS", "R3"),
    ("Start", "Menu", "Options"),
    ("Select", "View", "Create"),
    ("Mode", "Guide", "PS"),
    ("DPadUp", "D-pad up", "D-pad up"),
    ("DPadDown", "D-pad down", "D-pad down"),
    ("DPadLeft", "D-pad left", "D-pad left"),
    ("DPadRight", "D-pad right", "D-pad right"),
    ("LeftStickUp", "Left stick up", "Left stick up"),
    ("LeftStickDown", "Left stick down", "Left stick down"),
    ("LeftStickLeft", "Left stick left", "Left stick left"),
    ("LeftStickRight", "Left stick right", "Left stick right"),
    ("RightStickUp", "Right stick up", "Right stick up"),
    ("RightStickDown", "Right stick down", "Right stick down"),
    ("RightStickLeft", "Right stick left", "Right stick left"),
    ("RightStickRight", "Right stick right", "Right stick right"),
];

pub fn label(d: Device, n: &str, playstation: bool, lang: &str) -> Option<String> {
    if d == Device::Wheel {
        return skald_wheel::check_name(n).then(|| skald_wheel::name_label(n, lang == "de"));
    }
    if d == Device::Pad {
        return PAD.iter().find(|p| p.0 == n).map(|p| if playstation { p.2 } else { p.1 }.into());
    }
    let one = |rest: &str, ok: fn(&char) -> bool| {
        let mut c = rest.chars();
        c.next().filter(|x| ok(x) && c.next().is_none()).map(|c| c.to_string())
    };
    let f = |rest: &str| rest.parse::<u32>().ok().filter(|k| (1..=24).contains(k)).map(|k| format!("F{k}"));
    let by = |start: &str| n.strip_prefix(start);
    by("Key")
        .and_then(|r| one(r, char::is_ascii_uppercase))
        .or_else(|| by("Digit").and_then(|r| one(r, char::is_ascii_digit)))
        .or_else(|| by("Numpad").and_then(|r| one(r, char::is_ascii_digit)).map(|k| format!("Num {k}")))
        .or_else(|| by("F").and_then(f))
        .or_else(|| KEYS.iter().find(|k| k.0 == n).map(|k| if lang == "de" { k.2 } else { k.1 }.into()))
}
pub fn check(d: Device, n: &str) -> Result<()> {
    if label(d, n, false, "en").is_some() {
        return Ok(());
    }
    match d {
        Device::Pad => bail!("Unknown button '{n}'. Allowed: {}", PAD.map(|p| p.0).join(", ")),
        Device::Wheel => bail!(
            "Unknown part of a steering wheel '{n}'. Allowed: {}, Button1 to Button128, Axis1 to Axis8, \
             and with the number of another device in front, such as 044f_b66e:Button3",
            skald_wheel::names().collect::<Vec<_>>().join(", ")
        ),
        Device::Keys => bail!(
            "Unknown key '{n}'. Allowed: KeyA to KeyZ, Digit0 to Digit9, Numpad0 to Numpad9, F1 to F24, {}",
            KEYS.map(|k| k.0).join(", ")
        ),
    }
}
pub fn pad() -> Vec<String> {
    PAD.iter().map(|p| p.0.into()).collect()
}
pub fn wheel() -> Vec<String> {
    skald_wheel::names().map(String::from).chain((1..=32).map(|k| format!("Button{k}"))).collect()
}
pub fn keyboard() -> Vec<String> {
    let mut v: Vec<String> = ('A'..='Z').map(|c| format!("Key{c}")).collect();
    v.extend((0..10).flat_map(|k| [format!("Digit{k}"), format!("Numpad{k}")]));
    v.extend((1..=24).map(|k| format!("F{k}")));
    v.extend(KEYS.iter().map(|k| k.0.into()).filter(|k: &String| !k.starts_with("Mouse") && !k.starts_with("Wheel")));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        let k = |n| label(Device::Keys, n, false, "en");
        assert_eq!(
            (k("KeyG").as_deref(), k("F11").as_deref(), k("Numpad3").as_deref()),
            (Some("G"), Some("F11"), Some("Num 3"))
        );
        assert!(
            k("KeyGG").is_none() && k("Keyg").is_none() && k("F25").is_none() && k("").is_none() && k("F").is_none()
        );
        assert_eq!(label(Device::Pad, "South", true, "en").as_deref(), Some("Cross"));
        assert!(keyboard().iter().all(|n| check(Device::Keys, n).is_ok()));
    }
}
