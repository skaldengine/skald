//! Was ein fertiger Server für Linux neben dem Programm braucht: Dienst, Behälter, Sicherung, eine kurze Anleitung.

/// Name des Programms darin. Kurz und ohne Leerzeichen, denn jemand tippt ihn in ein Terminal
pub const PROGRAM: &str = "server";

const FILES: [(&str, &str); 8] = [
    ("README.txt", include_str!("../service/README.txt")),
    ("install.sh", include_str!("../service/install.sh")),
    ("backup.sh", include_str!("../service/backup.sh")),
    ("Dockerfile", include_str!("../service/Dockerfile")),
    ("compose.yaml", include_str!("../service/compose.yaml")),
    ("service/settings.toml", include_str!("../service/settings.toml")),
    ("service/{slug}.service", include_str!("../service/server.service")),
    ("service/{slug}.socket", include_str!("../service/server.socket")),
];
/// Dateien und ihr Inhalt für das Spiel mit diesem Titel. `port`: der aus seiner `net.toml`
pub fn files(title: &str, port: u16) -> Vec<(String, String)> {
    let (title, slug, port) = (plain(title), slug(title), port.to_string());
    let fill = |t: &str| {
        // Ein Skript mit Zeilenenden von Windows läuft unter Linux nicht
        t.replace('\r', "").replace("{title}", &title).replace("{slug}", &slug).replace("{port}", &port)
    };
    FILES.iter().map(|(name, t)| (fill(name), fill(t))).collect()
}
/// Der Titel steht in Skripten und Einstellungen. Zeichen, die dort etwas bedeuten, fallen weg
fn plain(title: &str) -> String {
    let good = |c: char| c.is_alphanumeric() || " -_.,!()".contains(c);
    let t: String = title.chars().map(|c| if good(c) { c } else { ' ' }).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("{} Server", if t.is_empty() { "Game" } else { &t })
}
/// Name des Dienstes, seines Benutzers und seiner Ordner: höchstens 32 kleine Zeichen, das erste ein Buchstabe
fn slug(title: &str) -> String {
    let flat = title.to_lowercase().replace('ä', "ae").replace('ö', "oe").replace('ü', "ue").replace('ß', "ss");
    let parts: Vec<&str> = flat.split(|c: char| !c.is_ascii_alphanumeric()).filter(|p| !p.is_empty()).collect();
    let all = parts.join("-");
    let own = all.trim_start_matches(|c: char| !c.is_ascii_lowercase());
    let own = own.get(..24).unwrap_or(own).trim_end_matches('-');
    format!("{}-server", if own.is_empty() { "game" } else { own })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_title_becomes_a_name_for_the_system() {
        for (t, want) in [
            ("The Quiet Mill", "the-quiet-mill-server"),
            ("Die Höhle!", "die-hoehle-server"),
            ("2048", "game-server"),
            ("7 Days", "days-server"),
            ("A very long title that never seems to end", "a-very-long-title-that-n-server"),
            ("Ночь", "game-server"),
        ] {
            assert_eq!(slug(t), want);
            assert!(slug(t).len() <= 32);
        }
    }
    #[test]
    fn nothing_is_left_to_fill_in() {
        let all = files("Bob's \"$(rm)\" `Game` 50%", 7461);
        for (name, t) in &all {
            assert!(!t.contains('\r') && !t.contains("$(rm") && !t.contains("`Game"), "{name}");
            for hole in ["{title}", "{slug}", "{port}"] {
                assert!(!t.contains(hole) && !name.contains(hole), "{name}");
            }
        }
        let unit = &all.iter().find(|f| f.0.ends_with(".service")).unwrap().1;
        assert!(
            unit.contains("Description=Bob s (rm) Game 50 Server\n") && unit.contains("/opt/bob-s-rm-game-50-server/")
        );
        assert!(all.iter().any(|f| f.0 == "service/bob-s-rm-game-50-server.socket"));
        let docker = &all.iter().find(|f| f.0 == "Dockerfile").unwrap().1;
        assert!(docker.contains(&format!("/game/{PROGRAM}")) && docker.contains("EXPOSE 7461/udp"));
    }
}
