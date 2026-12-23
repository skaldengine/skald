-- Belongs to scenes/demo.toml: somebody walks up and down between the lanterns
local hero = world:find("hero")
function tick() hero.pos = v3(-10 * math.cos(time.now * 0.5), 0, 1.5) end
