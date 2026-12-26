use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    New,
    Changed,
    Gone,
}
pub type Files = BTreeMap<String, How>;

#[derive(Default, PartialEq, Debug)]
pub struct Now {
    pub branch: Option<String>,
    pub files: Files,
    pub apart: Vec<String>,
    pub torn: Vec<String>,
}
impl Now {
    pub fn read(said: &[u8], prefix: &str) -> Self {
        let mut now = Self::default();
        let own = |path: &str| path.strip_prefix(prefix).unwrap_or(path).to_string();
        for part in String::from_utf8_lossy(said).split('\0') {
            let words = |n: usize| part.splitn(n, ' ').collect::<Vec<_>>();
            match part.chars().next() {
                Some('#') => {
                    let name = part.strip_prefix("# branch.head ").filter(|n| *n != "(detached)");
                    now.branch = name.map(String::from).or(now.branch);
                }
                Some('1') => {
                    let words = words(9);
                    if let [_, _, _, was, _, is, _, _, path] = words[..] {
                        match (was == "000000", is == "000000") {
                            (true, true) => {}
                            (true, false) => add(&mut now.files, own(path), How::New),
                            (false, true) => add(&mut now.files, own(path), How::Gone),
                            (false, false) => add(&mut now.files, own(path), How::Changed),
                        }
                    }
                }
                Some('u') => now.torn.extend(words(11).get(10).map(|path| own(path))),
                Some('?') if part.ends_with('/') => now.apart.push(own(part[2..].trim_end_matches('/'))),
                Some('?') => add(&mut now.files, own(&part[2..]), How::New),
                _ => {}
            }
        }
        now
    }
}
pub fn add(files: &mut Files, file: String, how: How) {
    let how = match (files.get(&file), how) {
        (Some(How::Gone), How::New) | (Some(How::New), How::Gone) => How::Changed,
        _ => how,
    };
    files.insert(file, how);
}
pub fn named(said: &[u8], prefix: &str) -> Files {
    let said = String::from_utf8_lossy(said);
    let mut words = said.split('\0');
    let mut files = Files::new();
    while let (Some(mark), Some(path)) = (words.next(), words.next()) {
        let how = match mark {
            "A" => How::New,
            "D" => How::Gone,
            _ => How::Changed,
        };
        add(&mut files, path.strip_prefix(prefix).unwrap_or(path).into(), how);
    }
    files
}

#[test]
fn the_answers_of_git_are_read() {
    let said = "# branch.oid 9\0# branch.head main\01 .D N... 100644 100644 000000 6 6 g/b c.txt\0\
                1 .M N... 100644 100644 100644 7 7 g/a.toml\01 D. N... 100644 000000 000000 7 0 g/d\0? g/d\0\
                ? g/new.luau\0? g/packages/x/\0u UU N... 100644 100644 100644 100644 1 2 3 g/s.toml\0";
    let now = Now::read(said.as_bytes(), "g/");
    let of = |all: &[(&str, How)]| all.iter().map(|(f, h)| (f.to_string(), *h)).collect::<Files>();
    let files = of(&[("a.toml", How::Changed), ("b c.txt", How::Gone), ("d", How::Changed), ("new.luau", How::New)]);
    let (apart, torn) = (vec!["packages/x".to_string()], vec!["s.toml".to_string()]);
    assert_eq!(now, Now { branch: Some("main".into()), files, apart, torn });
    let first = Now::read(b"# branch.oid (initial)\0# branch.head (detached)\0", "");
    assert_eq!(first, Now::default());
    assert_eq!(named(b"A\0g/x\0D\0g/y\0M\0g/z\0", "g/"), of(&[("x", How::New), ("y", How::Gone), ("z", How::Changed)]));
}
