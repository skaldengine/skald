const AROUND: usize = 3;

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Same,
    Old,
    New,
}

fn steps(old: &[&str], new: &[&str]) -> Vec<Step> {
    let first = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[first..], &new[first..]);
    let last = old.iter().rev().zip(new.iter().rev()).take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[..old.len() - last], &new[..new.len() - last]);
    let wide = new.len() + 1;
    let mut most = vec![0u32; (old.len() + 1) * wide];
    for i in (0..old.len()).rev() {
        for k in (0..new.len()).rev() {
            most[i * wide + k] = if old[i] == new[k] {
                most[(i + 1) * wide + k + 1] + 1
            } else {
                most[(i + 1) * wide + k].max(most[i * wide + k + 1])
            };
        }
    }
    let mut out = vec![Step::Same; first];
    let (mut i, mut k) = (0, 0);
    while i < old.len() || k < new.len() {
        if i < old.len() && k < new.len() && old[i] == new[k] {
            out.push(Step::Same);
            (i, k) = (i + 1, k + 1);
        } else if i < old.len() && (k == new.len() || most[(i + 1) * wide + k] >= most[i * wide + k + 1]) {
            out.push(Step::Old);
            i += 1;
        } else {
            out.push(Step::New);
            k += 1;
        }
    }
    out.extend(vec![Step::Same; last]);
    out
}

pub(super) fn patch(path: &str, old: &str, new: &str) -> Option<String> {
    let (old, new): (Vec<_>, Vec<_>) = (old.lines().collect(), new.lines().collect());
    let steps = steps(&old, &new);
    let near = |at: usize| {
        let to = (at + AROUND + 1).min(steps.len());
        steps[at.saturating_sub(AROUND)..to].iter().any(|s| *s != Step::Same)
    };
    let (mut out, mut i, mut k, mut at) = (String::new(), 0, 0, 0);
    while at < steps.len() {
        let len = (at..steps.len()).take_while(|a| near(*a)).count();
        if len == 0 {
            (i, k, at) = (i + 1, k + 1, at + 1);
            continue;
        }
        let part = &steps[at..at + len];
        let count = |skip: Step| part.iter().filter(|s| **s != skip).count();
        let (olds, news) = (count(Step::New), count(Step::Old));
        let begin = |at: usize, n: usize| if n == 0 { at } else { at + 1 };
        out += &format!("@@ -{},{olds} +{},{news} @@\n", begin(i, olds), begin(k, news));
        for s in part {
            let (sign, line) = match s {
                Step::Same => (' ', old[i]),
                Step::Old => ('-', old[i]),
                Step::New => ('+', new[k]),
            };
            out += &format!("{sign}{line}\n");
            i += (*s != Step::New) as usize;
            k += (*s != Step::Old) as usize;
        }
        at += len;
    }
    let from = if old.is_empty() { "/dev/null".into() } else { format!("a/{path}") };
    (!out.is_empty()).then(|| format!("--- {from}\n+++ b/{path}\n{out}"))
}

#[test]
fn a_patch_names_the_lines_around_a_change() {
    let old = (1..=9).map(|n| format!("{n}\n")).collect::<String>();
    let new = old.replace("5\n", "five\n");
    let p = patch("x", &old, &new).unwrap();
    assert_eq!(p, "--- a/x\n+++ b/x\n@@ -2,7 +2,7 @@\n 2\n 3\n 4\n-5\n+five\n 6\n 7\n 8\n");
    assert!(patch("x", &old, &old).is_none());
}
#[test]
fn a_new_list_is_all_new() {
    assert_eq!(patch("x", "", "1\n2\n").unwrap(), "--- /dev/null\n+++ b/x\n@@ -0,0 +1,2 @@\n+1\n+2\n");
}
#[test]
fn what_moved_is_taken_out_and_put_in_once() {
    let p = patch("x", "a\nb\nc\nd\n", "b\nc\na\nd\n").unwrap();
    assert_eq!(p.lines().filter(|l| l.starts_with(['-', '+'])).count(), 4);
}
