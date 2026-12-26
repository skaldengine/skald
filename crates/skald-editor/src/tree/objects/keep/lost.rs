use std::collections::BTreeSet;

const MOST: usize = 4;

#[derive(Default)]
pub struct Lost {
    pub variables: BTreeSet<String>,
    pub values: BTreeSet<String>,
    pub parts: BTreeSet<String>,
    pub joints: BTreeSet<String>,
    pub old: bool,
}
fn list(front: &str, all: &BTreeSet<String>) -> Option<String> {
    let first: Vec<&str> = all.iter().take(MOST).map(String::as_str).collect();
    let more = all.len().saturating_sub(MOST);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    (!all.is_empty()).then(|| format!("{front} {}{more}", first.join(", ")))
}
impl Lost {
    pub fn said(&self) -> Option<String> {
        let all = [
            list("variables of its scripts:", &self.variables),
            list("values that no file can hold:", &self.values),
            list("changes of these parts:", &self.parts),
            list("joints with", &self.joints),
            self.old.then(|| "components of the old form".to_string()),
        ];
        let all: Vec<String> = all.into_iter().flatten().collect();
        (!all.is_empty()).then(|| format!("Kept, but the scene does not get everything. Left out: {}", all.join("; ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_sentence_names_what_is_missing() {
        assert_eq!(Lost::default().said(), None);
        let mut lost = Lost::default();
        lost.variables.extend((1..=6).map(|i| format!("door.v{i}")));
        lost.joints.insert("anchor".into());
        let text = "Kept, but the scene does not get everything. Left out: \
                    variables of its scripts: door.v1, door.v2, door.v3, door.v4 and 2 more; joints with anchor";
        assert_eq!(lost.said().unwrap(), text);
    }
}
