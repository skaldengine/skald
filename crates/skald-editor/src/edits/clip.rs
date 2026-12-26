use super::{count, objects};
use crate::{editor::Editor, inside, toast::Tone};
use skald_edit::{Item, ThingId, without_heading};
use std::collections::HashSet;

pub fn copy(ed: &mut Editor) -> bool {
    take(ed, without_heading)
}
pub fn cut(ed: &mut Editor) {
    if take(ed, str::trim_end) {
        super::delete(ed);
    }
}
fn take(ed: &mut Editor, part: fn(&str) -> &str) -> bool {
    if super::on_objects(ed) {
        return objects::copy(ed, part);
    }
    let one = |t: &ThingId| {
        let rows = ed.select.items().iter().filter(|i| i.thing == *t).map(|i| i.row).collect::<Option<Vec<_>>>();
        rows.map_or_else(|| ed.docs.p.source(*t), |r| ed.docs.p.source_rows(*t, &r))
    };
    let all: Vec<String> = ed.select.things().iter().filter_map(one).collect();
    ed.clip = all.iter().map(|t| part(t).trim_end()).collect::<Vec<_>>().join("\n\n") + "\n";
    ed.clip_at = ed.look.frame;
    ed.copied = Some(ed.clip.clone());
    ed.toasts.add(Tone::Info, format!("Copied {}", count(ed.select.len())));
    true
}
pub fn paste(ed: &mut Editor) {
    if objects::paste(ed) {
        return;
    }
    let (file, after) = ed.docs.target(ed.select.primary());
    let parts = pieces(&ed.clip);
    let to = inside::between(&ed.clip_at, &ed.look.frame);
    let new = ed.edit("Paste", |p| {
        let mut at = after;
        let mut new = vec![];
        let mut names: HashSet<String> = p.list(&file).into_iter().map(|i| i.name).collect();
        for t in &parts {
            let id = p.insert(&file, at, t)?;
            p.carry(id, &to)?;
            if let Some(n) = p.info(id).map(|i| i.name).filter(|n| !n.is_empty()) {
                if !names.insert(n.clone()) {
                    let free = p.free_name(&file, &n);
                    names.insert(free.clone());
                    p.set(id, "name", free.into())?;
                }
            }
            at = Some(id);
            new.push(Item::from(id));
        }
        Ok(new)
    });
    if let Some(new) = new {
        ed.select.set(new);
    }
}
pub fn pieces(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut head = String::new();
    let mut inside = false;
    for l in text.lines() {
        let quotes = l.matches("\"\"\"").count();
        let own = l.strip_prefix("[[").is_some_and(|h| !h.split(']').next().unwrap_or(h).contains('.'));
        let lone = !inside && (l.trim().is_empty() || l.starts_with('#'));
        if !inside && own {
            out.push(std::mem::take(&mut head));
        } else if let (false, Some(o)) = (lone, out.last_mut()) {
            o.push_str(&std::mem::take(&mut head));
        }
        let to = if lone || out.is_empty() { &mut head } else { out.last_mut().unwrap() };
        to.push_str(l);
        to.push('\n');
        inside ^= quotes % 2 == 1;
    }
    out.last_mut().into_iter().for_each(|o| o.push_str(head.trim_end()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pasted_text_falls_into_its_things() {
        let t = "# one\n[[entity]]\nmodel = \"a\"\n\n[[place]]\nrows = \"\"\"\n[[1 2 3\n\"\"\"\n";
        let p = pieces(t);
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p[0].starts_with("# one\n[[entity]]") && p[1].contains("[[1 2 3"));
        let t = "[[entity]]\nmodel = \"a\"\n# why\npos = [1, 2, 3]\n[[entity.list]]\nn = 1\n\n# two\n[[entity]]\n";
        let p = pieces(t);
        assert_eq!((p.len(), p.concat().as_str()), (2, t));
        assert!(p[0].contains("# why\npos") && p[1].starts_with("\n# two\n[[entity]]"), "{p:?}");
    }
}
