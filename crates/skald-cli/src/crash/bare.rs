use std::path::PathBuf;

pub fn text(text: &str) -> String {
    let named = ["APPDATA", "LOCALAPPDATA"].map(|v| (std::env::var_os(v).map(PathBuf::from), format!("%{v}%")));
    let home = (std::env::home_dir(), "~".to_string());
    let known: Vec<_> = named.into_iter().chain([home]).filter_map(|(p, w)| Some((p?, w))).collect();
    without(text, &known)
}
fn without(text: &str, known: &[(PathBuf, String)]) -> String {
    known.iter().filter(|(p, _)| p.components().count() > 2).fold(text.to_string(), |text, (p, word)| {
        let path = p.display().to_string();
        let ways = [path.replace('\\', "\\\\"), path.replace('/', "\\"), path.replace('\\', "/")];
        ways.iter().fold(text, |t, way| swap(&t, way, word))
    })
}
fn swap(text: &str, path: &str, word: &str) -> String {
    let mut parts = text.split(path);
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let ends = part.chars().next().is_none_or(|c| !c.is_alphanumeric());
        out += if ends { word } else { path };
        out += part;
    }
    out
}

#[test]
fn folders_of_the_user_get_a_short_name() {
    let known: Vec<_> = [("C:\\Users\\ada\\AppData\\Roaming", "%APPDATA%"), ("C:\\Users\\ada", "~"), ("C:\\", "x")]
        .map(|(p, w)| (PathBuf::from(p), w.to_string()))
        .into();
    if cfg!(windows) {
        let all =
            "C:\\Users\\ada\\AppData\\Roaming\\Jumper, C:/Users/ada/Games, \"C:\\\\Users\\\\ada\\\\x\", C:\\Games";
        let short = "%APPDATA%\\Jumper, ~/Games, \"~\\\\x\", C:\\Games";
        assert_eq!(without(all, &known), short);
    }
    let unix = [(PathBuf::from("/home/ada"), "~".to_string())];
    assert_eq!(without("/home/ada/game, /home/adam", &unix), "~/game, /home/adam");
}
