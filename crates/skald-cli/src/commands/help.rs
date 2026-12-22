//! Hilfetext eines Befehls, für `skald <befehl> --help` und `skald docs commands`.
use super::{Command, Kind};

pub fn help(c: &Command) -> String {
    let need: String = c.args().filter(|a| a.need).map(|a| format!(" <{}>", a.name)).collect();
    let mut s = format!("skald {}{need}\n  {}\n", c.name, c.help);
    for a in c.args() {
        let k = match a.kind {
            Kind::Text => "text",
            Kind::Num => "number",
            Kind::Bool => "yes/no",
            Kind::Vec3 => "x,y,z",
            Kind::List => "a,b,c",
        };
        s += &format!("    --{:<8} {:<8} {}{}\n", a.name, k, a.help, if a.need { " (required)" } else { "" });
    }
    s
}
