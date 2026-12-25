use std::{path::Path, process::Command};

fn tree(more: &[&str]) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut ask = Command::new(env!("CARGO"));
    ask.args(["tree", "--locked", "-p", "skald-cli", "-e", "normal", "--prefix", "none"]).args(more);
    let answer = ask.current_dir(root).output().unwrap();
    assert!(answer.status.success(), "{}", String::from_utf8_lossy(&answer.stderr));
    String::from_utf8(answer.stdout).unwrap()
}

#[test]
fn a_finished_game_cannot_load_packages() {
    let (tools, game) = (tree(&[]), tree(&["--no-default-features"]));
    assert!(tools.contains("skald-fetch v") && tools.contains("ureq v"));
    assert!(game.contains("skald-core v"));
    for name in ["skald-fetch v", "ureq v", "rustls v", "zip v"] {
        assert!(!game.lines().any(|line| line.starts_with(name)), "{name}");
    }
}
