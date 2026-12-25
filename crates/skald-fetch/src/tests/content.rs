use super::{failed, git::Repo};
use crate::Code;
use skald_packages::sum::Sum;
use std::fs;

#[test]
fn the_settings_of_the_user_do_not_change_the_content() {
    let repo = Repo::new("line-ends");
    repo.commit("1.2.0");
    repo.git(&["tag", "v1"]);
    let first = repo.tag("v1").unwrap();
    fs::remove_dir_all(repo.bench.store.root()).unwrap();
    repo.write("../attributes", "*.luau text eol=crlf\n");
    let attributes = repo.bench.place.0.join("attributes").display().to_string().replace('\\', "/");
    repo.config(&format!("[core]\nautocrlf = true\neol = crlf\nattributesFile = {attributes}\n"));
    assert_eq!(repo.tag("v1").unwrap(), first);
    let text = fs::read_to_string(first.0.join("scripts/init.luau")).unwrap();
    assert_eq!(text, "return {}\r\n-- two kinds of line ends\n");
}

#[test]
fn the_rules_of_a_repository_do_not_change_the_content() {
    let repo = Repo::new("rules");
    repo.write("texts/id.txt", "$Id$ $Format:%H$\n");
    repo.write("texts/word.txt", "plain é\n");
    repo.write("texts/left/out.txt", "x\n");
    repo.write("texts/out.txt", "x\n");
    repo.commit("1.2.0");
    repo.git(&["tag", "v1"]);
    let rules = [
        "[attr]mine export-ignore",
        "*.luau text eol=crlf",
        "id.txt ident export-subst filter=loud",
        "word.txt text working-tree-encoding=UTF-16LE",
        "left export-ignore",
        "out.txt mine",
    ];
    repo.write(".gitattributes", &rules.join("\n"));
    repo.git(&["add", ".gitattributes"]);
    repo.git(&["commit", "--quiet", "--message", "rules"]);
    repo.git(&["tag", "v2"]);
    repo.config("[filter \"loud\"]\nsmudge = tr a-z A-Z\n");
    let first = repo.tag("v1").unwrap();
    fs::remove_dir_all(repo.bench.store.root()).unwrap();
    let second = repo.tag("v2").unwrap();
    assert_eq!((&second.0, &second.1.sum), (&first.0, &first.1.sum));
    assert_eq!(Sum::of_folder(&repo.dir).ok(), second.1.sum);
    assert_eq!(fs::read_to_string(second.0.join("texts/id.txt")).unwrap(), "$Id$ $Format:%H$\n");
}

#[test]
fn a_link_in_a_repository_is_refused() {
    let repo = Repo::new("git-link");
    repo.commit("1.2.0");
    repo.write("target", "../../../secret");
    let target = repo.git(&["hash-object", "-w", "target"]);
    repo.link("120000", &target, "scripts/link.luau");
    repo.git(&["tag", "v1"]);
    assert_eq!(failed(repo.tag("v1")).0, Code::Unsafe);
    repo.nothing();
}

#[test]
fn a_repository_with_a_submodule_is_refused_until_it_is_hidden() {
    let repo = Repo::new("submodule");
    let commit = repo.commit("1.2.0");
    repo.write(".gitmodules", "[submodule \"more\"]\npath = more\nurl = ../repo\n");
    repo.git(&["add", ".gitmodules"]);
    repo.link("160000", &commit, "more");
    repo.git(&["tag", "v1"]);
    repo.config("[submodule]\nrecurse = true\n[fetch]\nrecurseSubmodules = true\n");
    let (code, text) = failed(repo.tag("v1"));
    assert_eq!((code, text.contains("'more' is a submodule")), (Code::Content, true), "{text}");
    repo.nothing();
    repo.git(&["rm", "--quiet", "--cached", "more"]);
    repo.link("160000", &commit, ".tools/more");
    repo.git(&["tag", "v2"]);
    let dir = repo.tag("v2").unwrap().0;
    assert!(dir.join("package.toml").exists() && !dir.join(".tools").exists());
}

#[test]
fn a_file_that_lies_in_git_lfs_is_refused() {
    let repo = Repo::new("lfs");
    let oid = "4d7a214614ab2935c943f9e0ff69d22eadbb8f32b1258daaa5e2ca24d17e2393";
    let note = format!("version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize 12345\n");
    repo.write("models/lamp.skraw", &note);
    repo.write(".gitattributes", "*.skraw filter=lfs diff=lfs merge=lfs -text\n");
    repo.commit("1.2.0");
    repo.git(&["tag", "v1"]);
    let (code, text) = failed(repo.tag("v1"));
    assert_eq!((code, text.contains("'models/lamp.skraw' lies in Git LFS")), (Code::Content, true), "{text}");
    repo.nothing();
    repo.write("models/lamp.skraw", "the model itself");
    repo.commit("1.2.1");
    repo.git(&["tag", "v2"]);
    let dir = repo.tag("v2").unwrap().0;
    assert_eq!(fs::read_to_string(dir.join("models/lamp.skraw")).unwrap(), "the model itself");
}

#[test]
fn a_repository_with_a_program_is_refused_until_it_is_hidden() {
    let repo = Repo::new("program");
    repo.write("tools/build.py", "print()");
    repo.commit("1.2.0");
    repo.git(&["tag", "v1"]);
    let (code, text) = failed(repo.tag("v1"));
    assert_eq!((code, text.contains("begins with a dot")), (Code::Unsafe, true), "{text}");
    fs::rename(repo.dir.join("tools"), repo.dir.join(".tools")).unwrap();
    repo.commit("1.2.1");
    repo.git(&["tag", "v2"]);
    let dir = repo.tag("v2").unwrap().0;
    assert!(dir.join("package.toml").exists() && !dir.join(".tools").exists());
}
