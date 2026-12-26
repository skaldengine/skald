use super::{kinds::kinds, told};

fn split(list: &str) -> Vec<&str> {
    let (mut all, mut depth, mut from) = (vec![], 0, 0);
    for (at, c) in list.char_indices() {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                all.push(list[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    all.push(list[from..].trim());
    all.retain(|part| !part.is_empty());
    all
}
fn signature(kind: &str) -> (Vec<&str>, &str) {
    let mut depth = 0;
    let end = kind.find(|c| {
        depth += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        depth == 0
    });
    let end = end.unwrap();
    (split(&kind[1..end]), kind[end + 1..].trim_start_matches(':').trim())
}
fn fits(rust: &str, said: &str) -> bool {
    let said = said.replace("Color", "{ number }");
    let (rust, said) = (rust.trim_end_matches('?'), said.trim_end_matches('?'));
    let list = rust == "{ any }" && said.starts_with('{');
    let function = rust.contains("...any") && said.contains("->");
    rust == "any" || rust == said || list || function
}
fn given(rust: &str, said: &str) -> bool {
    let kind = |param: &str| param.split_once(": ").map_or("any", |p| p.1).to_string();
    let (rust, said) = (kind(rust), kind(said));
    fits(&rust, &said) && (rust == "any" || rust.ends_with('?') == said.ends_with('?'))
}
fn back(rust: &str, said: &str) -> bool {
    let several = |kind: &str| kind.starts_with('(') && !kind.starts_with("((");
    if !several(rust) || !several(said) {
        return fits(rust, said);
    }
    let (rust, said) = (split(&rust[1..rust.len() - 1]), split(&said[1..said.len() - 1]));
    rust.len() == said.len() && rust.iter().zip(said).all(|(rust, said)| fits(rust, said))
}
fn agrees(rust: &str, said: &str) -> bool {
    if !rust.starts_with('(') || rust.starts_with("((") {
        return fits(rust, said.trim_start_matches(':').trim());
    }
    if !said.starts_with('(') {
        return false;
    }
    let ((a, x), (b, y)) = (signature(rust), signature(said));
    a.len() == b.len() && a.iter().zip(b).all(|(rust, said)| given(rust, said)) && back(x, y)
}

#[test]
fn the_text_says_the_same_types_as_the_code() {
    let mut wrong = vec![];
    let said = told::members();
    for (kind, all) in kinds() {
        let fields = all.fields.iter().filter(|f| !all.calls.contains_key(f.0));
        let fields = fields.map(|(name, f)| (name, f.line(name).split_once(": ").unwrap().1.to_string()));
        let calls = all.calls.iter().filter(|c| all.is_call(c.0)).map(|(name, known)| (name, known.clone()));
        for (name, rust) in fields.chain(calls) {
            let Some(said) = said.get(&(kind, name.as_str())) else { continue };
            if !agrees(&rust, said.kind) {
                wrong.push(format!("{kind}.{name} is {rust} in the code and {} in lua/types/members", said.kind));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
#[test]
fn a_wrong_type_is_noticed() {
    let good = [
        ("number", ": number?"),
        ("(a: vector, b: number?): any", "(pos: vector, far: number?): Object"),
        ("(a: any): (number, number)", "(x: { at: vector? }?): (number, number)"),
        ("(a: ((...any) -> ...any)): ()", "(f: (x: number) -> ()): ()"),
        ("{ any }", ": { { a: number } }"),
        ("((...any) -> ...any)?", ": ((...any) -> ...any)?"),
    ];
    let bad = [
        ("number", ": string"),
        ("(a: vector): any", "(): any"),
        ("(a: number?): ()", "(a: number): ()"),
        ("(a: number): (number, number)", "(a: number): (number, string)"),
        ("(): boolean", "(): any"),
        ("(): boolean", ": boolean"),
        ("((...any) -> ...any)?", "(f: number): ()"),
    ];
    for (rust, said) in good {
        assert!(agrees(rust, said), "{rust} {said}");
    }
    for (rust, said) in bad {
        assert!(!agrees(rust, said), "{rust} {said}");
    }
}
