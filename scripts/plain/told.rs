use clap::CommandFactory;
use std::io::Write;

fn all(c: &mut clap::Command, path: &str, out: &mut String) {
    let path = format!("{path} {}", c.get_name());
    *out += &format!("===={path}\n{}\n----\n{}\n", c.render_long_help(), c.render_help());
    c.get_subcommands_mut().for_each(|s| all(s, &path, out));
}
#[test]
fn every_help_text() {
    let mut c = super::Cli::command();
    c.build();
    let mut out = String::new();
    all(&mut c, "", &mut out);
    let lines: String = out.lines().map(|l| format!("HELP|{l}\n")).collect();
    std::io::stderr().write_all(lines.as_bytes()).unwrap();
}
