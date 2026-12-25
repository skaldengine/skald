mod bench;
mod changes;
mod folders;
mod looks;
mod real;
mod trust;

use super::*;
use bench::{Bench, GIT};

fn names(value: &Value) -> Vec<String> {
    let all = value.as_array().map(Vec::as_slice).unwrap_or_default();
    all.iter().map(|v| v["name"].as_str().or(v.as_str()).unwrap_or_default().to_string()).collect()
}
fn racing(name: &str) -> Bench {
    let mut b = Bench::new(name);
    b.publish("skald", "cars 1.2.3", &[]);
    b.publish("skald", "racing 1.1.0 cars@1.2", &[]);
    b
}
