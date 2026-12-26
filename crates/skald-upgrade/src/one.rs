use crate::{Files, head::ENGLISH, plan};
use anyhow::{Context, Result};

pub fn objects(file: &str, text: &str) -> Result<String> {
    let game = format!("engine = \"{ENGLISH}\"\n");
    let files = Files::from([("game.toml".into(), game.into()), (file.into(), text.into())]);
    let done = plan(&files, ENGLISH, true)?.changes.into_iter().find(|c| c.old == file);
    done.map_or_else(|| Ok(text.into()), |c| String::from_utf8(c.after).with_context(|| file.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_file_becomes_objects() {
        let old = "# Two things\n[[entity]]\nname = \"door\"\nparts.door = { turn = 95 }\n\n\
                   [[light]]\nname = \"lamp\"\npos = [1, 2, 3]\npower = 5\n";
        let new = objects("prefabs/gate.toml", old).unwrap();
        let t: toml::Table = new.parse().unwrap();
        assert!(new.starts_with("# Two things\n[[object]]") && !new.contains("parts"), "{new}");
        assert_eq!(t["object"][0]["door"]["turn"].as_integer(), Some(95));
        assert_eq!(t["object"][1]["light"]["power"].as_integer(), Some(5));
        assert_eq!(objects("scenes/a.toml", &new).unwrap(), new);
        assert_eq!(objects("scenes/a.toml", "[env]\nfog = 0\n").unwrap(), "[env]\nfog = 0\n");
    }
}
