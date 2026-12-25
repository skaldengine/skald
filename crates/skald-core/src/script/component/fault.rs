use super::{
    super::{
        Ent, R,
        access::with,
        error::clean,
        print::say,
        watch::Pulse,
    },
    hints::hint,
};
use mlua::{Lua, Table, Value};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Faults {
    pub list: Vec<String>,
    seen: HashMap<String, usize>,
}

fn lines(text: &str) -> Vec<String> {
    let all = clean(mlua::Error::runtime(text)).to_string();
    all.lines().map(|l| l.trim().trim_start_matches("runtime error: ").to_string()).collect()
}
fn place(line: &str) -> Option<&str> {
    let end = line.find(".luau:")? + 6;
    let digits = line[end..].chars().take_while(char::is_ascii_digit).count();
    let own = !line.starts_with("skald/component") && !line.starts_with("skald/prelude");
    (own && digits > 0 && !line[..end].contains(' ')).then(|| &line[..end + digits])
}
pub(in crate::script) fn plain(text: &str) -> String {
    let all = lines(text);
    let first = all.first().cloned().unwrap_or_default();
    match place(&first) {
        Some(at) if first.len() > at.len() => format!("{at}: {}", first[at.len()..].trim_start_matches(':').trim()),
        _ => first,
    }
}
fn cause(text: &str) -> (Option<String>, String) {
    let all = lines(text);
    let first = all.first().cloned().unwrap_or_default();
    if let Some(at) = place(&first) {
        let rest = first[at.len()..].trim_start_matches(':').trim().to_string();
        return (Some(at.into()), rest);
    }
    (all.iter().skip(1).find_map(|l| place(l)).map(String::from), first)
}
pub(super) fn sentence(who: &str, word: &str, what: &str, text: &str) -> (String, String) {
    let (at, why) = cause(text);
    let why = match hint(&why) {
        Some(more) => format!("{why}. {more}"),
        None => why,
    };
    let at = at.map(|a| format!("{a}: ")).unwrap_or_default();
    if what.is_empty() {
        return (format!("{who}: {at}{why}"), format!("{word}: {at}{why}"));
    }
    let call = what.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let call = if call { format!("{what}()") } else { what.to_string() };
    let rest = format!("'{word}' stopped in {call}: {at}{why}");
    (format!("{who}: the component {rest}"), rest)
}
fn fault(lua: &Lua, (e, word, what, text): (Ent, String, String, String)) -> R<()> {
    if let Some(pulse) = lua.app_data_ref::<Pulse>() {
        pulse.calm();
    }
    let who = with(lua, |w| w.said(e.0))?;
    let (whole, key) = sentence(&who, &word, &what, &text);
    let Some(mut faults) = lua.app_data_mut::<Faults>() else { return Ok(()) };
    let count = faults.seen.entry(key).or_default();
    *count += 1;
    let line = match *count {
        1 => whole.clone(),
        2 => format!("'{word}' has the same problem on more objects, for example on {who}"),
        _ => return Ok(()),
    };
    if *count == 1 {
        faults.list.push(whole);
    }
    drop(faults);
    log::error!("[script] {line}");
    say(lua, line)
}
pub(super) fn register(lua: &Lua, t: &Table) -> R<()> {
    let note = |lua: &Lua, e: Value| {
        if let Some(pulse) = lua.app_data_ref::<Pulse>() {
            pulse.calm();
        }
        Ok(format!("{}\n{}", e.to_string()?, lua.traceback(None, 1)?.to_string_lossy()))
    };
    t.set("note", lua.create_function(note)?)?;
    t.set("plain", lua.create_function(|_, e: Value| Ok(plain(&e.to_string()?)))?)?;
    t.set("fault", lua.create_function(fault)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mistake_becomes_one_sentence_with_object_file_and_line() {
        let text = "scripts/components/driver.luau:12: attempt to index nil with 'speed'\nstack traceback:\n\t[C] in ?";
        let (whole, key) = sentence("taxi", "driver", "tick", text);
        let start = "taxi: the component 'driver' stopped in tick(): scripts/components/driver.luau:12: ";
        assert!(whole.starts_with(start), "{whole}");
        assert!(whole.contains("'.speed'") && !whole.contains("traceback"), "{whole}");
        assert!(!key.contains("taxi"), "{key}");
    }
    #[test]
    fn a_mistake_told_by_the_engine_gets_the_line_that_caused_it() {
        let text = "runtime error: this vehicle no longer exists\nstack traceback:\n[C] in ?\n\
                    skald/component/life.luau:30\nscripts/components/driver.luau:7 function tick";
        let (whole, _) = sentence("taxi", "driver", "tick", text);
        assert!(whole.ends_with("tick(): scripts/components/driver.luau:7: this vehicle no longer exists"), "{whole}");
    }
    #[test]
    fn a_wrong_value_needs_no_line() {
        let (whole, _) = sentence("taxi", "driver", "", "driver.speed has to be a number, not a text");
        assert_eq!(whole, "taxi: driver.speed has to be a number, not a text");
    }
}
