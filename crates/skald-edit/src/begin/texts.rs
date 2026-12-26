pub const MODULE: &str =
    "-- {name}\nlocal M = {}\n\nfunction M.hello()\n    print(\"hello from {name}\")\nend\n\nreturn M\n";
pub const PART: &str = "-- {name}: write parts.{name} = {} at a thing in a scene, and it has this\nlocal Part = { \
                        keys = { speed = 1 } }\n\nfunction Part.new(e, o)\n    return {}\nend\nfunction \
                        Part:tick(dt)\n    -- self.e is the thing, self.o are its options\nend\n\nreturn Part\n";
pub const TALK: &str =
    "// What is said here. Format: skald docs dialogue\n== start\n: Someone is about to speak.\n-> end\n";
pub const SPRITE: &str = "# Its picture is sprites/{name}.png. What can stand here: skald docs 2d\n";

const BOT: &str = r#"-- scene: {scene}
-- time: 60
-- Bot for `skald test`: walks ahead for three seconds. The hero has to get somewhere.
local hero = world:find("hero")
local from = hero.pos

return function(dt)
    if time.now > 3 then
        local far = dist(hero.pos, from)
        if far < 1 then fail(`the hero moved only {far} m`) end
        pass(`{far} m in three seconds`)
    end
    return { y = 1 }
end
"#;

pub fn bot(scene: &str) -> String {
    BOT.replace("\r\n", "\n").replace("{scene}", scene)
}
