use super::{ShaderPaths, shader::entries};
use anyhow::Result;
use std::{collections::BTreeSet, io::Cursor};

const MAGIC: u32 = 0x0723_0203;

impl ShaderPaths {
    pub fn stand_ins(&self) -> Result<()> {
        std::fs::create_dir_all(&self.spirv)?;
        for path in skald_files::list(&self.src).iter().filter(|p| p.extension().is_some_and(|e| e == "slang")) {
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            let (hash, text) = (self.source_hash(&file)?, self.whole(&file, &mut BTreeSet::new())?);
            for (_, entry) in entries(&text) {
                let entry = renamed(&text, &entry);
                std::fs::write(self.spv(&file, entry, hash), words(&file, entry))?;
            }
        }
        Ok(())
    }
    fn whole(&self, file: &str, seen: &mut BTreeSet<String>) -> Result<String> {
        let mut all = String::new();
        if seen.insert(file.into()) {
            for l in self.text(file)?.lines() {
                match l.trim().strip_prefix("#include \"") {
                    Some(n) => all += &self.whole(n.trim_end_matches('"'), seen)?,
                    None => all += l,
                }
                all.push('\n');
            }
        }
        Ok(all)
    }
}
fn words(file: &str, entry: &str) -> Vec<u8> {
    let mut code = MAGIC.to_le_bytes().to_vec();
    code.extend(format!("{file}:{entry}").bytes());
    code.resize(code.len().next_multiple_of(4), 0);
    code
}
pub(super) fn code(file: &str, entry: &str) -> Result<Vec<u32>> {
    Ok(ash::util::read_spv(&mut Cursor::new(words(file, entry)))?)
}
fn renamed<'a>(text: &'a str, entry: &'a str) -> &'a str {
    let new = |l: &'a str| match l.strip_prefix("#define ")?.split_whitespace().collect::<Vec<_>>()[..] {
        [old, new] if old == entry => Some(new),
        _ => None,
    };
    text.lines().find_map(new).unwrap_or(entry)
}

#[test]
fn a_file_can_give_the_entry_of_another_its_own_name() {
    let text = "#define MANY\n#define small large\n[shader(\"compute\")]\nvoid small() {}";
    assert_eq!((renamed(text, "small"), renamed(text, "other")), ("large", "other"));
}
