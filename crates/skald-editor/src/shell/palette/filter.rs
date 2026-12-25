use crate::editor::Cx;
use skald_edit::{Info, Value};

const KEYS: [&str; 10] = ["kind", "has", "model", "prefab", "tag", "file", "group", "name", "is", "by"];

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Filter {
    pub words: String,
    keys: Vec<(String, String)>,
    not: Vec<(String, String)>,
}
impl Filter {
    pub fn read(query: &str) -> Self {
        let (mut out, mut words) = (Self::default(), vec![]);
        for word in query.split_whitespace() {
            let (not, rest) = word.strip_prefix('-').map_or((false, word), |rest| (true, rest));
            match rest.split_once(':').filter(|(k, _)| KEYS.contains(&k.to_lowercase().as_str())) {
                Some((_, "")) => {}
                Some((k, v)) => {
                    let list = if not { &mut out.not } else { &mut out.keys };
                    list.push((k.to_lowercase(), v.to_lowercase()));
                }
                None => words.push(word),
            }
        }
        out.words = words.join(" ");
        out
    }
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty() && self.not.is_empty()
    }
    pub fn fits(&self, has: impl Fn(&str, &str) -> bool) -> bool {
        let any = |key: &str| self.keys.iter().filter(|(k, _)| k == key).any(|(k, v)| has(k, v));
        self.keys.iter().all(|(k, _)| any(k)) && !self.not.iter().any(|(k, v)| has(k, v))
    }
}
pub fn object(cx: &Cx, unsaved: &[String], i: &Info, key: &str, word: &str) -> bool {
    let values = cx.ed.docs.p.values(i.id);
    let text = |k: &str| values.and_then(|v| v.get(k)).and_then(Value::as_str).unwrap_or_default().to_lowercase();
    let part = |t: &str| t.to_lowercase().contains(word);
    match key {
        "kind" => i.key == word || values.is_some_and(|v| v.get(word).is_some()),
        "has" => word.split('.').try_fold(values, |v, k| Some(v?.get(k))).flatten().is_some(),
        "model" => ["model", "prefab", "character"].iter().any(|k| text(k).contains(word)),
        "prefab" => text("prefab").contains(word),
        "tag" => {
            let tags = values.and_then(|v| v.get("tags")).and_then(Value::as_array);
            tags.is_some_and(|t| t.iter().filter_map(Value::as_str).any(|t| t.to_lowercase() == word))
        }
        "file" => part(&i.file),
        "group" => part(&i.group),
        "name" => part(&i.name),
        "is" => match word {
            "selected" => cx.ed.select.items().iter().any(|s| s.thing == i.id),
            "hidden" => cx.ed.select.hidden.contains(&i.id),
            "locked" => cx.ed.select.locked.contains(&i.id),
            "changed" => unsaved.contains(&i.file),
            "agent" => cx.ed.review.has(i.id),
            _ => false,
        },
        "by" => word == "agent" && cx.ed.review.has(i.id),
        _ => false,
    }
}
pub fn file(unsaved: &[String], file: &str, key: &str, word: &str) -> bool {
    match key {
        "file" | "name" => file.to_lowercase().contains(word),
        "is" => word == "changed" && unsaved.iter().any(|f| f == file),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fits(query: &str) -> bool {
        let is = [("kind", "light"), ("tag", "night"), ("tag", "hall"), ("has", "light.power")];
        Filter::read(query).fits(|k, v| is.contains(&(k, v)))
    }
    #[test]
    fn the_same_key_twice_means_or_and_two_keys_mean_and() {
        for good in ["", "kind:light", "kind:fire kind:light", "Tag:Night has:light.power", "-kind:fire", "kind:"] {
            assert!(fits(good), "{good}");
        }
        for bad in ["kind:fire", "kind:light tag:day", "-kind:light", "kind:light -tag:hall"] {
            assert!(!fits(bad), "{bad}");
        }
    }
    #[test]
    fn what_is_no_filter_stays_a_word() {
        let f = Filter::read("old lamp: kind:light -5 http://x");
        assert_eq!(f.words, "old lamp: -5 http://x");
        assert!(!f.is_empty() && Filter::read("lamp -5").is_empty());
    }
    #[test]
    fn files_know_their_name_and_whether_they_are_saved() {
        let open = ["scenes/start.toml".to_string()];
        let has = |f: &str, k: &str, w: &str| file(&open, f, k, w);
        assert!(has("scenes/start.toml", "is", "changed") && !has("scenes/end.toml", "is", "changed"));
        assert!(has("scenes/end.toml", "file", "end") && !has("scenes/end.toml", "tag", "end"));
    }
}
