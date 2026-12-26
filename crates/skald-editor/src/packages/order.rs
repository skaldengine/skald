use std::path::Path;

#[derive(Clone, PartialEq, Debug)]
pub struct Order {
    pub what: &'static str,
    pub names: Vec<String>,
    pub flags: Vec<String>,
}
impl Order {
    pub fn new(what: &'static str, name: &str) -> Self {
        Self { what, names: vec![name.into()], flags: vec![] }
    }
    pub fn all(what: &'static str) -> Self {
        Self { what, names: vec![], flags: vec![] }
    }
    pub fn search(words: &str) -> Self {
        Self { names: words.split_whitespace().map(String::from).collect(), ..Self::all("search") }
    }
    pub fn from(game: &Path, place: &str, tag: &str) -> Self {
        let place = place.trim();
        if is_address(place) {
            let order = Self::new("add", place);
            return if tag.trim().is_empty() { order } else { order.with("--tag").with(tag.trim()) };
        }
        let is_folder = place.contains(['/', '\\']) || place.starts_with('.');
        let place = if is_folder { game.join(place).to_string_lossy().into_owned() } else { place.into() };
        Self::new("add", &place)
    }
    pub fn with(mut self, flag: &str) -> Self {
        self.flags.push(flag.into());
        self
    }
    pub fn args(&self) -> Vec<&str> {
        let flags = self.flags.iter().map(String::as_str);
        let end = (!self.names.is_empty()).then_some("--");
        let names = self.names.iter().map(String::as_str);
        let of = (self.what != "upgrade").then_some("package");
        of.into_iter().chain([self.what]).chain(flags).chain(end).chain(names).collect()
    }
    pub fn is_search(&self) -> bool {
        self.what == "search"
    }
    pub fn short(&self) -> String {
        let last = |name: &String| name.trim_end_matches('/').rsplit(['/', '\\']).next().map(String::from);
        self.names.iter().filter_map(last).collect::<Vec<_>>().join(", ")
    }
    pub fn doing(&self) -> String {
        let name = self.short();
        match self.what {
            "search" => "Looking through the lists".into(),
            "add" => format!("Taking {name} into the game"),
            "remove" => format!("Taking {name} out of the game"),
            "own" => format!("Copying {name} into the game"),
            "upgrade" => "Bringing the game up to date".into(),
            "update" => "Looking for new versions".into(),
            "fetch" => "Loading what is missing".into(),
            "new" => format!("Creating {name}"),
            _ => format!("Checking {name}, its bots play the examples"),
        }
    }
}
pub fn is_address(place: &str) -> bool {
    ["https://", "http://", "ssh://", "git@"].iter().any(|s| place.trim_start().starts_with(s))
}
