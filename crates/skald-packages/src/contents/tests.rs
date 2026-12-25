use super::*;
use crate::scratch::Scratch;

fn wrong(path: &str) -> String {
    problems([("package.toml", 1), (path, 1)]).join("; ")
}

#[test]
fn a_folder_says_what_it_brings() {
    let d = Scratch::new("contents");
    d.put("package.toml", "name")
        .put("scripts/init.luau", "return {}")
        .put("parts/a.luau", "")
        .put("shaders/a.slang", "");
    d.put("models/a.glb", "12345").put("models/a.skraw", "").put("textures/a.ktx2", "").put("sounds/a.ogg", "");
    d.put("bots/demo.luau", "").put("LICENSE", "").put("README.md", "");
    let c = Contents::read(&d.0).unwrap();
    let brings: Vec<_> = c.brings.iter().map(|(k, n)| (k.as_str(), *n)).collect();
    assert_eq!(brings, [("models", 2), ("scripts", 2), ("shaders", 1), ("sounds", 1), ("textures", 1)]);
    assert_eq!((c.files.len(), c.bytes), (11, 4 + 9 + 5));
    assert!(c.uses.is_empty() && c.hidden.is_empty() && c.problems.is_empty(), "{c:?}");
    d.put("net.toml", "");
    assert_eq!(Contents::read(&d.0).unwrap().uses, ["network"]);
}
#[test]
fn hidden_files_are_named_and_are_no_part_of_the_package() {
    let d = Scratch::new("hidden");
    d.put("package.toml", "").put(".git/a.luau", "").put(".gitignore", "*").put(".github/workflows/a.yml", "");
    d.put("scripts/.cache/b.luau", "").put("parts/.c.luau", "require('skald/net')").put(".vscode/settings.json", "");
    let c = Contents::read(&d.0).unwrap();
    assert_eq!(c.files, [File { path: "package.toml".into(), bytes: 0 }]);
    assert_eq!(c.hidden, [".vscode/settings.json", "parts/.c.luau", "scripts/.cache/b.luau"]);
    assert!(c.uses.is_empty() && c.problems.is_empty());
}
#[test]
fn a_link_is_no_file_of_a_package() {
    let d = Scratch::new("contents-link");
    d.put("package/package.toml", "").put("other/a.md", "");
    d.link("other", "package/docs");
    assert!(Contents::read(&d.0.join("package")).unwrap_err().to_string().contains("is a link"));
}
#[test]
fn names_that_do_not_belong_into_an_archive() {
    for path in [
        "../a.md",
        "a/../b.md",
        "..",
        "/a.md",
        "a//b.md",
        "a/",
        "",
        "C:/a.md",
        "C:a.md",
        "a\\b.md",
        "a./b.md",
        "a b.md",
        "ä.md",
        "a\n.md",
        "-a.md",
        "a.md.",
        "...",
        "./a.md",
    ] {
        assert!(wrong(path).contains("cannot be a name here"), "{path:?}: {}", wrong(path));
    }
    for path in ["con.md", "a/NUL/b.md", "Com1.tar.md", "lpt0.md", "aux"] {
        assert!(wrong(path).contains("Windows keeps for itself"), "{path}: {}", wrong(path));
    }
    for path in [".a.md", ".git/a.md", "scripts/.cache/x.luau", "..a.md"] {
        assert!(wrong(path).contains("begins with a dot"), "{path}: {}", wrong(path));
    }
    for path in
        ["a.exe", "a.dll", "a.so", "a.py", "a.ps1", "a.bat", "Makefile", "a.md.sh", "md", "a.PNG", "a/LICENSE.b"]
    {
        assert!(wrong(path).contains("is not a kind of file"), "{path}: {}", wrong(path));
    }
    for path in ["a.md", "LICENSE", "docs/LICENSE", "com10.md", "console.md", "a-b_c.1.luau", "0/1.otf"] {
        assert_eq!(wrong(path), "", "{path}");
    }
}
#[test]
fn names_that_meet_on_windows() {
    let all = |paths: &[&'static str]| problems(paths.iter().map(|p| (*p, 1)).chain([("package.toml", 1)])).join("; ");
    assert!(all(&["a.md", "A.md"]).contains("differ only in capital letters"));
    assert!(all(&["docs/a.md", "Docs/b.md"]).contains("\"Docs\" and \"docs\" differ only"));
    assert!(all(&["a.md", "a.md/b.md"]).contains("is a file and a folder"));
    assert!(all(&["a.md", "a.md"]).contains("is there twice"));
    assert_eq!(all(&["docs/a.md", "docs/b.md", "docs-a.md"]), "");
}
#[test]
fn an_archive_needs_its_manifest_and_a_limit() {
    assert_eq!(problems([("lamps/package.toml", 1)]), ["package.toml is missing at the top"]);
    assert!(problems([("package.toml", LARGEST)]).is_empty());
    for more in [1, u64::MAX] {
        assert_eq!(
            problems([("package.toml", LARGEST), ("a.md", more)]),
            ["the files are larger than 512 MB together"]
        );
    }
}
#[test]
fn the_network_is_found_in_the_code_and_not_in_comments() {
    for script in [
        "local net = require('skald/net')",
        "local net = require(\"@skald/net\")",
        "local net = require [[skald/net]]",
        "pcall(_net)",
        "--[[ a ]] _net()",
        "local a = '--' _net()",
        "local a = \"\\\"--\" _net()",
        "local a = [==[ ]] -- ]==] _net()",
        "local a = `--` _net()",
        "-- a\n_net()",
        "--[==[ ]] ]==] _net()",
    ] {
        assert!(asks_for_network(script.as_bytes()), "{script}");
    }
    for script in
        ["-- require('skald/net')", "--[[ _net() ]] a()", "--[=[\n]]\n_net() ]=]", "by_net()", "_nets()", "a.b", ""]
    {
        assert!(!asks_for_network(script.as_bytes()), "{script}");
    }
    for broken in ["--[[ a", "[==[", "'a", "\"\\", "[", "--", "`"] {
        assert!(!asks_for_network(broken.as_bytes()), "{broken}");
    }
}
