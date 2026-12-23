//! Einträge in eine Liste einfügen, ohne ihre Form zu ändern: eine Zeile je Eintrag bleibt eine Zeile je Eintrag.
use toml_edit::{Array, Decor, InlineTable, RawString, Value};

/// `v` wird der Eintrag Nummer `i`. Kommentare bleiben hinter dem Eintrag, hinter dem sie stehen
pub fn insert(a: &mut Array, i: usize, mut v: Value) {
    let n = a.len();
    if let Some(t) = v.as_inline_table_mut() {
        order(t, a.get(i.min(n.max(1) - 1)).and_then(|o| o.as_inline_table()));
    }
    let prefix = |v: &Value| v.decor().prefix().and_then(|p| p.as_str()).unwrap_or_default().to_string();
    let suffix = |v: &Value| v.decor().suffix().and_then(|p| p.as_str()).unwrap_or_default().to_string();
    // Einrückung wie bei den anderen: ab dem letzten Zeilenumbruch
    let lead = a.iter().last().map(&prefix).unwrap_or_default();
    let lead = lead.rfind('\n').map_or(String::from(if n == 0 { "" } else { " " }), |k| lead[k..].into());
    if i < n {
        let old = a.get(i).map(&prefix).unwrap_or_default();
        *v.decor_mut() = toml_edit::Decor::new(old, "");
        a.insert_formatted(i, v);
        if let Some(next) = a.get_mut(i + 1) {
            let end = suffix(next);
            *next.decor_mut() = toml_edit::Decor::new(lead, end);
        }
        return;
    }
    // Hinter dem letzten: Was dort bis zur Klammer steht, bleibt am Ende
    let rest = a.trailing().as_str().unwrap_or_default().to_string();
    let last = a.iter().last().map(&suffix).unwrap_or_default();
    let tail = if last.contains('\n') { last.clone() } else { String::new() };
    if let Some(l) = a.iter_mut().last().filter(|_| !tail.is_empty()) {
        let p = prefix(l);
        *l.decor_mut() = toml_edit::Decor::new(p, "");
    }
    let (note, close) = match rest.rfind('\n') {
        Some(k) => (rest[..k].trim_end().to_string(), rest[k..].to_string()),
        None => (String::new(), rest),
    };
    *v.decor_mut() = toml_edit::Decor::new(note + &lead, tail);
    a.push_formatted(v);
    a.set_trailing(close);
}
/// Eintrag Nummer `i` herausnehmen, mit seinen Kommentaren. Die der anderen bleiben bei ihnen
pub fn remove(a: &mut Array, i: usize) {
    let mut l = Items::take(a);
    l.all.remove(i);
    l.give(a);
}
/// Eintrag `from` ist danach Nummer `to`, seine Kommentare gehen mit
pub fn shift(a: &mut Array, from: usize, to: usize) {
    let mut l = Items::take(a);
    let one = l.all.remove(from);
    l.all.insert(to, one);
    l.give(a);
}
/// Eine Liste in Einträge zerlegt: was über jedem steht, er selbst, und der Kommentar hinter ihm. Für `toml_edit` gehört
/// der schon zum nächsten.
struct Items {
    /// Hinter der ersten Klammer in derselben Zeile
    open: String,
    all: Vec<(String, Value, String)>,
    /// Abstand vor jeder Stelle, ohne Kommentare
    space: Vec<String>,
    /// Vor der letzten Klammer
    close: String,
}
impl Items {
    fn take(a: &mut Array) -> Self {
        // Bis zum Ende der Zeile gehört es zum Eintrag davor, danach zum nächsten
        let cut = |t: String| match t.find('\n') {
            Some(k) => (t[..k].to_string(), t[k..].to_string()),
            None => (String::new(), t),
        };
        let part = |r: Option<&RawString>| r.and_then(|r| r.as_str()).unwrap_or_default().to_string();
        let values: Vec<Value> = a.iter().cloned().collect();
        let (open, mut lead) = cut(part(values.first().and_then(|v| v.decor().prefix())));
        let (mut all, mut space) = (vec![], vec![]);
        for (i, v) in values.iter().enumerate() {
            let own = part(v.decor().suffix());
            let after = match values.get(i + 1) {
                Some(n) => own.contains('#').then_some(own).unwrap_or_default() + &part(n.decor().prefix()),
                None => own + &part(Some(a.trailing())),
            };
            let (note, next) = cut(after);
            space.push(if lead.contains('#') { lead[lead.rfind('\n').unwrap_or(0)..].into() } else { lead.clone() });
            all.push((std::mem::replace(&mut lead, next), v.clone(), note));
        }
        a.clear();
        Self { open, all, space, close: lead }
    }
    fn give(self, a: &mut Array) {
        // Hinter einem Kommentar muss eine neue Zeile kommen
        let join = |note: String, next: &str| {
            let gap = if note.contains('#') && !next.starts_with('\n') { "\n" } else { "" };
            note + gap + next
        };
        let mut before = self.open;
        for ((lead, mut v, note), space) in self.all.into_iter().zip(self.space) {
            // Nur Abstand? Den bestimmt die Stelle, nicht der Eintrag
            let lead = if lead.contains('#') { lead } else { space };
            *v.decor_mut() = Decor::new(join(before, &lead), "");
            a.push_formatted(v);
            before = note;
        }
        let end = join(before, &self.close);
        a.set_trailing(if a.is_empty() && end.trim().is_empty() { String::new() } else { end });
    }
}
/// Schlüssel wie beim Nachbarn, ohne einen steht vorn, woran man den Eintrag erkennt
fn order(t: &mut InlineTable, like: Option<&InlineTable>) {
    const FIRST: [&str; 4] = ["t", "name", "kind", "sound"];
    let place = |k: &str| match like {
        Some(l) => l.iter().position(|x| x.0 == k).unwrap_or(l.len()),
        None => FIRST.iter().position(|f| *f == k).unwrap_or(FIRST.len()),
    };
    t.sort_values_by(|a, _, b, _| place(a.get()).cmp(&place(b.get())));
    t.fmt();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn with(text: &str, i: usize) -> String {
        let mut d: toml_edit::DocumentMut = text.parse().unwrap();
        insert(d["a"].as_array_mut().unwrap(), i, "9".parse().unwrap());
        let out = d.to_string();
        out.parse::<toml_edit::DocumentMut>().unwrap();
        out
    }
    #[test]
    fn a_list_keeps_its_form() {
        assert_eq!(with("a = [1, 2]", 0), "a = [9, 1, 2]\n");
        assert_eq!(with("a = [1, 2]", 1), "a = [1, 9, 2]\n");
        assert_eq!(with("a = [1, 2]", 2), "a = [1, 2, 9]\n");
        assert_eq!(with("a = []", 0), "a = [9]\n");
        assert_eq!(with("a = [\n  1,\n  2,\n]\n", 1), "a = [\n  1,\n  9,\n  2,\n]\n");
        assert_eq!(with("a = [\n  1,\n  2,\n]\n", 2), "a = [\n  1,\n  2,\n  9,\n]\n");
    }
    #[test]
    fn comments_stay_behind_their_item() {
        let t = "a = [\n  1, # one\n  2, # two\n]\n";
        assert_eq!(with(t, 1), "a = [\n  1, # one\n  9,\n  2, # two\n]\n");
        assert_eq!(with(t, 2), "a = [\n  1, # one\n  2, # two\n  9,\n]\n");
    }
    #[test]
    fn comments_leave_and_move_with_their_item() {
        let after = |t: &str, f: &dyn Fn(&mut Array)| {
            let mut d: toml_edit::DocumentMut = t.parse().unwrap();
            f(d["a"].as_array_mut().unwrap());
            let out = d.to_string();
            out.parse::<toml_edit::DocumentMut>().unwrap();
            out
        };
        let t = "a = [ # all\n  1, # one\n  # about two\n  2, # two\n  3, # three\n]\n";
        let no = |i: usize| after(t, &|a| remove(a, i));
        assert_eq!(no(0), "a = [ # all\n  # about two\n  2, # two\n  3, # three\n]\n");
        assert_eq!(no(1), "a = [ # all\n  1, # one\n  3, # three\n]\n");
        assert_eq!(no(2), "a = [ # all\n  1, # one\n  # about two\n  2, # two\n]\n");
        let up = after(t, &|a| shift(a, 1, 0));
        assert_eq!(up, "a = [ # all\n  # about two\n  2, # two\n  1, # one\n  3, # three\n]\n");
        assert_eq!(after("a = [1, 2, 3]\n", &|a| shift(a, 0, 2)), "a = [2, 3, 1]\n");
        assert_eq!(after("a = [1, 2, 3]\n", &|a| remove(a, 0)), "a = [2, 3]\n");
        assert_eq!(after("a = [\n  1, # one\n  2 # two\n]\n", &|a| remove(a, 1)), "a = [\n  1 # one\n]\n");
        assert_eq!(after("a = [\n  1,\n]\n", &|a| remove(a, 0)), "a = []\n");
    }
}
