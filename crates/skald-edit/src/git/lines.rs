const MOST: usize = 400;
const CELLS: usize = 2_000_000;

pub struct Lines {
    pub added: usize,
    pub removed: usize,
    pub text: Vec<String>,
}
type Marked<'a> = (char, &'a str);

pub fn compare(old: &str, new: &str) -> Lines {
    let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let start = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    let mut all: Vec<Marked> = a[..start].iter().map(|l| (' ', *l)).collect();
    all.extend(steps(&a[start..a.len() - end], &b[start..b.len() - end]));
    all.extend(a[a.len() - end..].iter().map(|l| (' ', *l)));
    let count = |mark: char| all.iter().filter(|l| l.0 == mark).count();
    Lines { added: count('+'), removed: count('-'), text: parts(&all) }
}
fn steps<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<Marked<'a>> {
    let (removed, added) = (a.iter().map(|l| ('-', *l)), b.iter().map(|l| ('+', *l)));
    let wide = b.len() + 1;
    if (a.len() + 1) * wide > CELLS {
        return removed.chain(added).collect();
    }
    let mut common = vec![0u32; (a.len() + 1) * wide];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            common[i * wide + j] = if a[i] == b[j] {
                common[(i + 1) * wide + j + 1] + 1
            } else {
                common[(i + 1) * wide + j].max(common[i * wide + j + 1])
            };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, vec![]);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            out.push((' ', a[i]));
            (i, j) = (i + 1, j + 1);
        } else if common[(i + 1) * wide + j] >= common[i * wide + j + 1] {
            out.push(('-', a[i]));
            i += 1;
        } else {
            out.push(('+', b[j]));
            j += 1;
        }
    }
    out.extend(removed.skip(i).chain(added.skip(j)));
    out
}
fn parts(all: &[Marked]) -> Vec<String> {
    let near = |k: usize| all[k.saturating_sub(2)..(k + 3).min(all.len())].iter().any(|l| l.0 != ' ');
    let (mut out, mut line, mut gap) = (vec![], 1, true);
    for (k, (mark, text)) in all.iter().enumerate() {
        let shown = near(k);
        if shown && gap {
            out.push(format!("@ {line}"));
        }
        if shown {
            out.push(format!("{mark} {text}"));
        }
        gap = !shown;
        line += usize::from(*mark != '-');
    }
    if out.len() > MOST {
        let more = out.len() - MOST;
        out.truncate(MOST);
        out.push(format!("… {more} lines more"));
    }
    out
}

#[test]
fn only_what_differs_is_shown() {
    let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\n";
    let l = compare(old, "a\nb\nc\nD\ne\nf\ng\nh\ni\nj\n");
    assert_eq!((l.added, l.removed), (2, 1));
    assert_eq!(l.text, ["@ 2", "  b", "  c", "- d", "+ D", "  e", "  f", "@ 8", "  h", "  i", "+ j"]);
    assert!(compare(old, old).text.is_empty());
    assert_eq!(compare("", "x\ny\n").text, ["@ 1", "+ x", "+ y"]);
    let many = |c: &str| (0..3000).map(|n| format!("{c}{n}\n")).collect::<String>();
    let l = compare(&many("a"), &many("b"));
    assert_eq!((l.added, l.removed, l.text.len()), (3000, 3000, MOST + 1));
}
