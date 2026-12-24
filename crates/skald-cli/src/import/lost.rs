//! Dinge einer Datei, die sich nicht lesen lassen. Die anderen kommen trotzdem mit, und je Grund gibt es einen Hinweis,
//! nicht einen je Ding.
use anyhow::{Error, Result, bail};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Lost(BTreeMap<String, Vec<String>>);

impl Lost {
    pub fn add(&mut self, name: &str, why: &Error) {
        self.0.entry(format!("{why:#}")).or_default().push(name.into());
    }
    pub fn notes(&self) -> impl Iterator<Item = String> {
        self.0.iter().map(|(why, names)| match &names[..] {
            [one] => format!("'{one}' is left out: {why}"),
            [first, rest @ ..] => format!("'{first}' and {} more are left out: {why}", rest.len()),
            [] => String::new(),
        })
    }
    /// Kam gar nichts mit, ist der Grund dafür der Fehler
    pub fn check(&self, some: bool) -> Result<()> {
        match self.0.keys().next() {
            _ if some => Ok(()),
            Some(why) => bail!("None of its objects can be read: {why}"),
            None => bail!("The file contains no objects"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;
    #[test]
    fn one_reason_is_one_note() {
        let mut l = Lost::default();
        assert!(l.check(false).unwrap_err().to_string().contains("no objects"));
        ["a", "b", "c"].iter().for_each(|n| l.add(n, &anyhow!("no triangles")));
        l.add("d", &anyhow!("damaged"));
        let want = ["'d' is left out: damaged", "'a' and 2 more are left out: no triangles"];
        assert_eq!(l.notes().collect::<Vec<_>>(), want);
        assert!(l.check(true).is_ok() && l.check(false).unwrap_err().to_string().ends_with("damaged"));
    }
}
