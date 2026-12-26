use super::Play;

const EAR: &str = "local Ear = component({})\n\
function Ear:start()\n    on('ping', function() print('on') end)\n    on_tick(function() print('tick') end)\n    \
on_draw(function() print('draw') end)\n    self.off = on('ping', function() print('short') end)\n    \
require('shared')\nend\nreturn Ear\n";
const SHARED: &str = "on('ping', function() print('shared') end)\nreturn {}\n";

#[test]
fn what_a_component_listens_to_ends_with_it() {
    let mut p = Play::new("ears", &[("scripts/components/ear.luau", EAR), ("scripts/shared.luau", SHARED)]);
    p.eval("e = world:spawn({ name = 'e', ear = {} }) emit('ping')");
    assert_eq!(p.said(), ["on", "short", "shared"]);
    p.eval("e:get('ear').off() emit('ping')");
    assert_eq!(p.said(), ["on", "shared"]);
    p.steps(1);
    assert_eq!(p.said(), ["tick", "draw"]);
    p.eval("e:drop('ear') emit('ping')");
    assert_eq!(p.said(), ["shared"], "a module it asked for belongs to nobody");
    p.steps(3);
    assert_eq!(p.said(), Vec::<String>::new());
    p.fine();
}
#[test]
fn an_error_after_the_end_is_told() {
    let gone = "local Gone = component({})\nfunction Gone:start()\n    on('ping', function()\n        \
                self.object:remove()\n        error('too late')\n    end)\nend\nreturn Gone\n";
    let mut p = Play::new("ears_error", &[("scripts/components/gone.luau", gone)]);
    p.eval("world:spawn({ name = 'e', gone = {} }) emit('ping')");
    let all = p.faults();
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(all[0].contains("'gone' stopped in on(\"ping\")") && all[0].ends_with("too late"), "{}", all[0]);
    p.eval("emit('ping')");
    assert_eq!(p.faults().len(), 1);
}
#[test]
fn letters_and_later_calls_end_with_the_component() {
    let post = "local net = require('skald/net')\nlocal Post = component({})\nfunction Post:start()\n    \
                net.on('hi', function() print('hi') end)\n    net.after(0.2, function() print('late') end)\nend\n\
                return Post\n";
    let files = [("net.toml", "[message.hi]\nfrom = \"client\"\n"), ("scripts/components/post.luau", post)];
    let mut p = Play::new("ears_net", &files);
    p.eval("net = require('skald/net') e = world:spawn({ name = 'e', post = {} }) net.send('hi')");
    p.steps(2);
    assert_eq!(p.said(), ["hi"]);
    p.eval("e:remove() net.send('hi')");
    p.steps(30);
    assert_eq!(p.said(), Vec::<String>::new());
    p.fine();
}
#[test]
fn what_old_parts_share_stays_when_the_first_one_goes() {
    let drum = "local running = false\nlocal Drum = {}\nfunction Drum.new()\n    if not running then\n        \
                running = true\n        on('beat', function() print('beat') end)\n    end\n    return {}\nend\n\
                return old_part(Drum)\n";
    let mut p = Play::new("ears_old", &[("scripts/components/drum.luau", drum)]);
    p.eval("a = world:spawn({ name = 'a', drum = {} }) world:spawn({ name = 'b', drum = {} })");
    p.eval("a:remove() emit('beat')");
    assert_eq!(p.said(), ["beat"]);
    p.fine();
}
