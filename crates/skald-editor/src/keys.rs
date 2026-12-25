//! Tasten der Befehle. Eigene Belegungen stehen in cache/editor/keys.toml und lassen sich im Editor ändern.
use crate::action::{self, Action};
use egui::{Context, Key, Modifiers};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Chord {
    pub key: Key,
    pub mods: Modifiers,
}
impl Chord {
    /// `Ctrl+Shift+S`
    pub fn parse(s: &str) -> Option<Self> {
        let mut mods = Modifiers::NONE;
        let mut key = None;
        for p in s.split('+').map(str::trim) {
            match p.to_ascii_lowercase().as_str() {
                "ctrl" | "cmd" => mods |= Modifiers::COMMAND,
                "shift" => mods.shift = true,
                "alt" => mods.alt = true,
                _ => key = Some(Key::from_name(p)?),
            }
        }
        Some(Self { key: key?, mods })
    }
    pub fn name(&self) -> String {
        let mut o = String::new();
        for (on, n) in
            [(self.mods.command || self.mods.ctrl, "Ctrl+"), (self.mods.shift, "Shift+"), (self.mods.alt, "Alt+")]
        {
            o.push_str(if on { n } else { "" });
        }
        o + self.key.name()
    }
    fn plain(&self) -> bool {
        !self.mods.command && !self.mods.ctrl && !self.mods.alt
    }
    /// Gehört dem, der gerade schreibt: Buchstaben, dazu alles auswählen, kopieren, zurück und wortweise gehen
    fn text(&self) -> bool {
        use Key::*;
        let own = [A, C, X, V, Z, Y, Backspace, Delete, ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Home, End];
        self.plain() || !self.mods.alt && own.contains(&self.key)
    }
    fn hit(&self, ctx: &Context) -> bool {
        ctx.input_mut(|i| {
            let m = i.modifiers;
            let same = (m.command || m.ctrl, m.shift, m.alt)
                == (self.mods.command || self.mods.ctrl, self.mods.shift, self.mods.alt);
            same && i.consume_key(m, self.key)
        })
    }
}

pub struct Keys {
    file: PathBuf,
    /// Befehl → Tasten, leer = keine
    pub own: BTreeMap<String, String>,
    /// Dieser Befehl wartet auf seine neue Taste
    pub waiting: Option<&'static str>,
    /// Ein Bereich wartet selbst auf eine Taste, Befehle ruhen
    pub quiet: bool,
    pub context: crate::buttons::Context,
}
impl Keys {
    pub fn load(file: PathBuf) -> Self {
        let own = crate::files::read_toml(&file).0;
        Self { file, own, waiting: None, quiet: false, context: Default::default() }
    }
    pub fn of(&self, a: &Action) -> Option<Chord> {
        Chord::parse(self.own.get(a.id).map_or(a.keys, String::as_str))
    }
    /// Text fürs Menü, leer ohne Taste
    pub fn text(&self, a: &Action) -> String {
        self.of(a).map(|c| c.name()).unwrap_or_default()
    }
    /// Belegen, `None`: wieder die übliche Taste. Wer die Taste bisher hatte, verliert sie
    pub fn set(&mut self, id: &str, c: Option<Chord>) {
        let Some(c) = c else {
            self.own.remove(id);
            return self.save();
        };
        for a in action::all() {
            if a.id != id && self.of(a) == Some(c) {
                self.own.insert(a.id.into(), String::new());
            }
        }
        self.own.insert(id.into(), c.name());
        self.save();
    }
    pub fn reset(&mut self) {
        self.own.clear();
        self.save();
    }
    fn save(&self) {
        let text = toml::to_string(&self.own).unwrap_or_default();
        if let Err(e) = crate::files::write(&self.file, text.as_bytes()) {
            log::warn!("The shortcuts could not be saved: {e:#}");
        }
    }
    /// Welche Befehle gerade gedrückt wurden. `typing`: Jemand schreibt, seine Tasten (`Chord::text`) gehören ihm.
    /// `inside`: Etwas liegt darüber und will Escape selbst
    pub fn pressed(&mut self, ctx: &Context, typing: bool, inside: bool) -> Vec<&'static Action> {
        // Gilt nur, solange der Bereich zu sehen ist und jedes Bild darum bittet
        if std::mem::take(&mut self.quiet) {
            return vec![];
        }
        if let Some(id) = self.waiting {
            if let Some(c) = caught(ctx) {
                self.waiting = None;
                if c.key != Key::Escape {
                    self.set(id, Some(c));
                }
            }
            return vec![];
        }
        let free = |c: &Chord| !(typing && c.text() || inside && c.key == Key::Escape);
        let hit = |a: &&'static Action| self.of(a).is_some_and(|c| free(&c) && c.hit(ctx));
        action::all().iter().copied().filter(hit).collect()
    }
}
/// Nächste gedrückte Taste
fn caught(ctx: &Context) -> Option<Chord> {
    ctx.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Key { key, pressed: true, modifiers, .. } => Some(Chord { key: *key, mods: *modifiers }),
            _ => None,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chords_read_back() {
        for s in ["Ctrl+Shift+S", "F", "Alt+F4", "Ctrl+P", "Delete"] {
            assert_eq!(Chord::parse(s).unwrap().name(), s);
        }
        assert!(Chord::parse("Ctrl+").is_none());
    }
    #[test]
    fn every_action_is_known_once() {
        let mut seen = std::collections::BTreeSet::new();
        let mut keys = BTreeMap::new();
        for a in action::all() {
            assert!(seen.insert(a.id), "{} exists twice", a.id);
            assert!(a.keys.is_empty() || Chord::parse(a.keys).is_some(), "{}: keys '{}'", a.id, a.keys);
            if !a.keys.is_empty()
                && let Some(b) = keys.insert(a.keys, a.id)
            {
                panic!("{} and {b} share {}", a.id, a.keys);
            }
        }
    }
}
