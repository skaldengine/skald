use egui::{Context, Event, Key, Modifiers};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Chord {
    pub key: Key,
    pub mods: Modifiers,
}
impl Chord {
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
        o + match self.key {
            Key::Backslash => "\\",
            Key::OpenBracket => "[",
            Key::CloseBracket => "]",
            k => k.name(),
        }
    }
    pub fn same(&self, b: &Self) -> bool {
        let mods = |c: &Self| {
            let ctrl = c.mods.command || c.mods.ctrl;
            let alt_gr = ctrl && c.mods.alt && matches!(c.key, Key::Backslash | Key::OpenBracket | Key::CloseBracket);
            (ctrl && !alt_gr, c.mods.shift, c.mods.alt && !alt_gr)
        };
        self.key == b.key && mods(self) == mods(b)
    }
    fn is_plain(&self) -> bool {
        !self.mods.command && !self.mods.ctrl && !self.mods.alt
    }
    pub fn is_text(&self) -> bool {
        use Key::*;
        let own = [A, C, X, V, Z, Y, Backspace, Delete, ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Home, End];
        !self.is_function() && (self.is_plain() || !self.mods.alt && own.contains(&self.key))
    }
    fn is_function(&self) -> bool {
        self.key.name().strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok())
    }
    pub fn hit(&self, ctx: &Context) -> bool {
        ctx.input_mut(|i| {
            let m = i.modifiers;
            self.same(&Self { key: self.key, mods: m }) && i.consume_key(m, self.key)
        })
    }
    pub fn caught(ctx: &Context) -> Option<Self> {
        ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Key { key, pressed: true, modifiers, .. } => Some(Self { key: *key, mods: *modifiers }),
                _ => None,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chords_read_back() {
        for s in ["Ctrl+Shift+S", "F", "Alt+F4", "Ctrl+P", "Delete", "\\", "Ctrl+\\", "Ctrl+[", "Ctrl+]", "Shift+Space"]
        {
            assert_eq!(Chord::parse(s).unwrap().name(), s);
        }
        assert!(Chord::parse("Ctrl+").is_none());
    }
    #[test]
    fn a_key_that_needs_alt_gr_counts_as_the_key_alone() {
        let same = |a: &str, b: &str| Chord::parse(a).unwrap().same(&Chord::parse(b).unwrap());
        assert!(same("Ctrl+Alt+\\", "\\") && same("Ctrl+Alt+Shift+[", "Shift+["));
        assert!(!same("Ctrl+\\", "\\") && !same("Ctrl+Alt+F", "F"));
    }
    #[test]
    fn what_a_writer_needs_stays_with_the_text() {
        let is_text = |s: &str| Chord::parse(s).unwrap().is_text();
        assert!(["A", "Shift+Space", "Ctrl+C", "Ctrl+Shift+V", "Delete"].iter().all(|s| is_text(s)));
        assert!(!["Ctrl+K", "Alt+Shift+N", "Ctrl+Alt+F", "F5", "Shift+F5", "F2"].iter().any(|s| is_text(s)));
    }
}
