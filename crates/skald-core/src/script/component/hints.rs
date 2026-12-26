fn between<'a>(text: &'a str, before: &str, after: &str) -> Option<&'a str> {
    let rest = &text[text.find(before)? + before.len()..];
    Some(&rest[..rest.find(after)?])
}
pub(super) fn hint(why: &str) -> Option<String> {
    if let Some(name) = between(why, "attempt to index nil with '", "'") {
        return Some(format!(
            "What stands before '.{name}' is nil, so it was not found or not set yet. Check it first: if x then … end"
        ));
    }
    if let Some(name) = between(why, "attempt to call missing method '", "'") {
        return Some(format!("There is no function '{name}' here. Is it spelled right?"));
    }
    let known = [
        ("attempt to call a nil value", "There is no function with this name. Is it spelled right?"),
        ("attempt to index", "Only objects, components and tables have something behind a point"),
        ("attempt to perform arithmetic", "One of the two sides is not a number, often because it is nil"),
        ("attempt to compare", "Only two values of the same kind can be compared, and one of them may be nil"),
        ("attempt to concatenate", "Turn it into a text first: tostring(x)"),
        ("attempt to yield", "wait() works in start() and inside go(function() … end)"),
        ("endless loop", "Put a wait(0) into the loop and run it inside go(function() … end)"),
    ];
    known.iter().find(|(word, _)| why.contains(word)).map(|(_, more)| more.to_string())
}
