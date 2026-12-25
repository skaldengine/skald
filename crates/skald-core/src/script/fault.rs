use super::{R, error::clean};
use anyhow::{Result, anyhow};

const MOST: usize = 8;

#[derive(Default)]
pub(super) struct Faults(Vec<anyhow::Error>);

impl Faults {
    pub fn note<T>(&mut self, r: Result<T>) -> Option<T> {
        match r {
            Ok(v) => Some(v),
            Err(e) => {
                let text = format!("{e:#}");
                if self.0.len() < MOST && !self.0.iter().any(|o| format!("{o:#}") == text) {
                    self.0.push(e);
                }
                None
            }
        }
    }
    pub fn hear<T>(&mut self, r: R<T>) -> Option<T> {
        self.note(r.map_err(clean))
    }
    pub fn end(mut self) -> Result<()> {
        if self.0.len() < 2 {
            return self.0.pop().map_or(Ok(()), Err);
        }
        let all: Vec<String> = self.0.iter().map(|e| format!("{e:#}")).collect();
        Err(anyhow!(all.join("\n")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::bail;

    fn fails(text: &str) -> Result<u32> {
        bail!("{text}")
    }
    #[test]
    fn every_message_is_told_once() {
        let mut f = Faults::default();
        assert_eq!(f.note(Ok(3)), Some(3));
        assert_eq!(f.note(fails("one")), None);
        f.note(fails("two"));
        f.note(fails("one"));
        assert_eq!(f.end().unwrap_err().to_string(), "one\ntwo");
        assert!(Faults::default().end().is_ok());
    }
    #[test]
    fn a_flood_of_messages_is_cut() {
        let mut f = Faults::default();
        (0..100).for_each(|k| _ = f.note(fails(&k.to_string())));
        assert_eq!(f.end().unwrap_err().to_string().lines().count(), MOST);
    }
}
