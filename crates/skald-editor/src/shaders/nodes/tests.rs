//! Knoten und der Text, der aus ihnen wird
use super::{
    START, kinds,
    write::{Node, read, write},
};
use skald_edit::{Project, ThingId, Value, json};
use skald_render::{ShaderFile, Shelf};

fn node(name: &str, kind: &str, v: Value) -> Node {
    let kind = kinds::find(kind).unwrap();
    Node { id: ThingId(0), name: name.into(), kind, v: v.as_object().cloned().unwrap() }
}
/// Liest die Engine das als Shader?
fn accepted(text: &str) -> Shelf {
    let f = ShaderFile {
        name: "x".into(),
        path: "x.slang".into(),
        label: "shaders/x.slang".into(),
        text: Some(text.into()),
        on: Default::default(),
    };
    let s = Shelf::load(&[f]);
    assert_eq!(s.faults().next(), None, "{text}");
    s
}
#[test]
fn nodes_become_lines_in_the_order_they_need_each_other() {
    let all = [
        node("out", "surface", json!({ "color": "mix", "rough": 0.4, "glow": "rim", "hole": "cut" })),
        node("mix", "mix", json!({ "a": "wood", "b": [0.1, 0.2, 0.3], "by": "wood.height" })),
        node("cut", "range", json!({ "x": "wood.rough", "from": "much" })),
        node("wood", "texture", json!({ "size": 2 })),
        node("rim", "rim", json!({})),
        node("much", "value", json!({ "value": 0.5, "from": 0, "to": 1, "note": "how much is gone" })),
        node("ice", "color", json!({ "value": [1, 0.5, 0] })),
    ];
    let t = write(&all, "x").unwrap();
    let want = "struct Values {\n    Image wood; // a texture set\n    float much = 0.5; // how much is gone, 0 to 1\n    \
                float3 ice = float3(1, 0.5, 0); // a colour\n}\n\n\
                void surface(inout Surface s, Point p, Values v) {\n    float4 n_wood = v.wood.wrap(p, 2);\n    \
                float3 n_mix = lerp(n_wood.rgb, float3(0.1, 0.2, 0.3), n_wood.a);\n    float n_rim = edge(p, 3);\n    \
                s.color = n_mix;\n    s.rough = saturate(0.4);\n    s.glow = float3(n_rim);\n}\n\n\
                bool hole(Point p, Values v) {\n    float4 n_wood = v.wood.wrap(p, 2);\n    \
                float n_cut = smoothstep(v.much, 1, v.wood.wrap_orm(p, 2).g);\n    return (n_cut) > .5;\n}\n";
    assert!(t.ends_with(want), "{t}");
    let s = accepted(&t);
    let o = s.find("x").unwrap().1;
    assert!(o.does.surface && o.does.holes && !o.does.moves);
    assert_eq!(o.values[1].range(), Some([0.0, 1.0]));
    assert!(o.values[2].is_color());
}
#[test]
fn numbers_and_colours_fit_everywhere() {
    let all = [
        node("out", "surface", json!({ "rough": "sum", "push": "wave", "opacity": "sum" })),
        node("sum", "math", json!({ "op": "power", "a": [1, 0, 0], "b": "cells.edge" })),
        node("cells", "cells", json!({ "at": "place.world" })),
        node("place", "place", json!({})),
        node("wave", "stripes", json!({ "at": "time" })),
        node("time", "time", json!({})),
    ];
    let t = write(&all, "x").unwrap();
    assert!(t.contains("float3 n_sum = pow(max(float3(1, 0, 0), 0), float3((n_cells.y - n_cells.x)));"), "{t}");
    assert!(t.contains("s.rough = saturate(dot(n_sum, float3(.3, .6, .1)));") && t.contains("reach = 0.3"), "{t}");
    assert!(t.contains("return p.normal * (n_wave);") && t.contains("veil = {"), "{t}");
    accepted(&t);
    // Zwei ganze Zahlen teilen sich wie andere auch
    let half = [
        node("out", "surface", json!({ "rough": "half" })),
        node("half", "math", json!({ "op": "divide", "a": 1, "b": 2 })),
    ];
    assert!(write(&half, "x").unwrap().contains("float n_half = 1.0 / 2.0;"));
    // Jeder Knoten hat eine Zeile oder einen Ausgang, der etwas sagt
    for k in kinds::KINDS.iter().filter(|k| !k.is_end()) {
        for (o, _) in k.outs {
            let from = if o.is_empty() { "it".to_string() } else { format!("it.{o}") };
            let all = [node("out", "surface", json!({ "color": from })), node("it", k.id, json!({}))];
            let t = write(&all, "x").unwrap();
            assert!(t.contains("n_it") || t.contains("v.it") || k.id == "place", "{} {o}: {t}", k.id);
            accepted(&t);
        }
    }
}
#[test]
fn what_cannot_be_drawn_says_why() {
    let say = |all: &[Node]| write(all, "x").unwrap_err();
    let ring = [
        node("out", "surface", json!({ "rough": "a" })),
        node("a", "math", json!({ "a": "b" })),
        node("b", "math", json!({ "a": "a" })),
    ];
    assert!(say(&ring).contains("a would need itself"));
    assert!(say(&ring[1..]).contains("exactly one node of the kind surface"));
    assert!(say(&[node("out", "surface", json!({ "rough": "gone" }))]).contains("no such node"));
    let wrong = [node("out", "surface", json!({ "rough": "t.blue" })), node("t", "texture", json!({}))];
    assert!(say(&wrong).contains("it has color, height, rough"));
}
#[test]
fn a_new_picture_can_be_read_and_drawn() {
    let dir = std::env::temp_dir().join(format!("skald_nodes_{}", std::process::id()));
    let mut p = Project::new(dir);
    let file = "shaders/x.nodes.toml";
    p.create(file).unwrap();
    p.set_text(file, START).unwrap();
    let all = read(&p, file).unwrap();
    assert!(all.len() > 4);
    let t = write(&all, "x").unwrap();
    assert!(accepted(&t).find("x").is_some());
    p.set_text(file, "[[node]]\nname = \"a\"\nkind = \"fog\"\n").unwrap();
    assert!(read(&p, file).err().unwrap().contains("there is no node of the kind 'fog'"));
}
