use super::*;

const CAMP: &str = r#"
== start
Mara (tired, close): You came back. #cam:close
if trust > 1:
    Mara: I kept your place warm.
elif met:
    Mara: Again.
else:
    : She does not look up.
@timer 6 -> silence
* {has("rope")} Show the rope | Here. It held. #anim:give
    ~ trust += 1
    Mara: Good knot: the old one.
+ Ask about the gate -> gate
* Say nothing
random:
    - Mara: Cold tonight.
    - Mara: The fire is low.
-> rumours ->
-> end

== silence
Mara: Suit yourself. // nothing more
== gate
-> other/start
== rumours
Mara: They say it opens.
<-
"#;
#[test]
fn a_condition_fits_on_one_line() {
    let t = "== start\nif quest(\"a\") == \"x\": -> b\nif seen(\"b\"): -> end\nelif c: ~ c = 1\nelse: -> b\n== b\nMara: Hi.";
    let t = Talk::parse("x", t, &cast()).unwrap();
    let Op::Test { code, .. } = &t.ops[1] else { panic!("{:?}", t.ops[1]) };
    assert_eq!(code, "quest(\"a\") == \"x\"");
    assert!(t.ops.iter().any(|o| matches!(o, Op::Run { code, .. } if code == "c = 1")));
    // Groß und klein geschrieben ist derselbe Sprecher
    let big = Talk::parse("x", "== start\nMARA: Hi.", &["Mara".to_string()]).unwrap();
    assert!(matches!(&big.ops[1], Op::Line(l) if l.who == "Mara"));
}
fn cast() -> Vec<String> {
    ["hero", "mara"].map(String::from).to_vec()
}
fn fault(t: &str) -> String {
    format!("{:#}", Talk::parse("x", t, &cast()).unwrap_err())
}

#[test]
fn a_conversation_becomes_steps() {
    let t = Talk::parse("camp", CAMP, &cast()).unwrap();
    let Op::Line(l) = &t.ops[1] else { panic!("{:?}", t.ops[1]) };
    assert_eq!((&l.who[..], &l.text[..], l.moods.len(), &l.tags["cam"][..]), ("mara", "You came back.", 2, "close"));
    let (list, timer, late, after) = t
        .ops
        .iter()
        .find_map(|o| match o {
            Op::Choose { list, timer, late, after } => Some((list, *timer, *late, *after)),
            _ => None,
        })
        .unwrap();
    assert_eq!((list.len(), timer, late), (3, Some(6.0), Some(t.nodes["silence"])));
    let say = list[0].say.as_ref().unwrap();
    assert_eq!((&say.who[..], &say.text[..]), ("hero", "Here. It held."));
    assert_eq!(list[0].cond.as_deref(), Some("has(\"rope\")"));
    // Die Antwort ohne Folge geht hinter der Auswahl weiter
    assert!(matches!(t.ops[list[2].to - 1], Op::Jump { to } if to == after));
    assert!(matches!(t.ops[after - 1], Op::Vary { .. }));
    // Ein Doppelpunkt mitten im Satz bleibt Text
    assert!(t.texts().iter().any(|x| x.2 == "Good knot: the old one."));
    assert_eq!(t.away(), [("other", "start")]);
    // Kein Sprung zeigt ins Leere
    for o in &t.ops {
        if let Op::Jump { to } | Op::Test { to, .. } = o {
            assert!(*to > 0 && *to <= t.ops.len());
        }
    }
}
#[test]
fn mistakes_name_line_and_remedy() {
    assert!(fault("== a\nMara: Hi\n-> b").contains("line 3: there is no node 'b'. Available: a"));
    assert!(fault("== a\nBob: Hi").contains("line 2: 'Bob' is not in dialogue/cast.toml"));
    assert!(fault("Mara: Hi").contains("before the first node"));
    assert!(fault("== a\nMara: Hi #cma:close").contains("unknown tag '#cma'"));
    assert!(fault("== a\nif x:\nMara: Hi").contains("nothing is indented"));
    assert!(fault("== a\nMara: You have {n, plural, one {a}}").contains("other"));
    assert!(fault("== a\n* A\n   Mara: x\n     Mara: y").contains("indented by 5"));
}
#[test]
fn keys_survive_moving_lines() {
    let a = Talk::parse("x", "== a\nMara: One\nMara: Two", &cast()).unwrap().texts();
    let b = Talk::parse("x", "== a\nMara: Two\nMara: One #id:first", &cast()).unwrap().texts();
    assert_eq!(a[1].0, b[0].0);
    assert_eq!(b[1].0, "talk.x.first");
}
