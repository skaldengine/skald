//! Auf eine Taste warten. Die Namen sind die der Engine, sie nennen den Ort auf der Tastatur.
use egui::{Context, Event, Key, PointerButton};
use skald_core::input::{Device, button};

/// Welche Stelle neu belegt wird. Hinter der letzten kommt eine dazu
#[derive(Clone, PartialEq, Debug)]
pub struct Listen {
    pub action: String,
    pub device: Device,
    pub slot: usize,
}
pub enum Heard {
    Key(String),
    /// Escape: alles bleibt, wie es war
    Nothing,
}
/// Nächste Taste oder Maustaste. Klicks zählen nur, wenn der Zeiger im Feld ist: `inside`
pub fn heard(ctx: &Context, inside: bool) -> Option<Heard> {
    ctx.input_mut(|i| {
        let k = i.events.iter().position(|e| match e {
            Event::Key { pressed, .. } => *pressed,
            Event::PointerButton { pressed, .. } => *pressed && inside,
            Event::MouseWheel { .. } => inside,
            _ => false,
        })?;
        Some(match i.events.remove(k) {
            Event::Key { key: Key::Escape, .. } => Heard::Nothing,
            Event::Key { key, physical_key, .. } => Heard::Key(name(physical_key.unwrap_or(key))?),
            Event::PointerButton { button, .. } => Heard::Key(mouse(button).into()),
            Event::MouseWheel { delta, .. } => Heard::Key(if delta.y > 0.0 { "WheelUp" } else { "WheelDown" }.into()),
            _ => return None,
        })
    })
}
fn mouse(b: PointerButton) -> &'static str {
    match b {
        PointerButton::Primary => "MouseLeft",
        PointerButton::Secondary => "MouseRight",
        PointerButton::Middle => "MouseMiddle",
        PointerButton::Extra1 => "MouseBack",
        PointerButton::Extra2 => "MouseForward",
    }
}
/// `None`: Diese Taste kennt die Engine nicht
fn name(k: Key) -> Option<String> {
    let t = format!("{k:?}");
    let n = match &t[..] {
        "OpenBracket" => "BracketLeft".into(),
        "CloseBracket" => "BracketRight".into(),
        "Backtick" => "Backquote".into(),
        "Equals" | "Plus" => "Equal".into(),
        "Menu" => "ContextMenu".into(),
        _ if t.len() == 1 => format!("Key{t}"),
        _ => t.strip_prefix("Num").filter(|r| r.len() == 1).map_or(t.clone(), |r| format!("Digit{r}")),
    };
    button::check(Device::Keys, &n).ok().map(|_| n)
}
/// Alles, was sich belegen lässt
pub fn all(d: Device) -> Vec<String> {
    if d == Device::Pad {
        return button::pad();
    }
    let mut v: Vec<String> =
        ["MouseLeft", "MouseRight", "MouseMiddle", "MouseBack", "MouseForward", "WheelUp", "WheelDown"]
            .map(String::from)
            .into();
    v.extend(button::keyboard());
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_have_the_names_of_the_engine() {
        let n = |k| name(k).unwrap_or_default();
        assert_eq!([n(Key::A), n(Key::Num3), n(Key::F5), n(Key::ArrowUp)], ["KeyA", "Digit3", "F5", "ArrowUp"]);
        assert_eq!([n(Key::OpenBracket), n(Key::ShiftLeft), n(Key::Space)], ["BracketLeft", "ShiftLeft", "Space"]);
        assert!(name(Key::MediaStop).is_none());
        for d in Device::ALL {
            assert!(all(d).len() > 20 && all(d).iter().all(|k| button::check(d, k).is_ok()));
        }
    }
}
