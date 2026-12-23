-- Belongs to scenes/start.toml. The engine calls start(), tick(dt) and draw(). All three are optional.
-- Where to go from here: skald docs kinds-of-games, skald docs building-blocks, skald docs scripting
local view = require("skald/view")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings

local cube = world:find("cube")
-- Mouse or right stick turn the view, the wheel brings it closer
local eye = view.new("orbit", cube, { dist = 4.6, pitch = 12, idle = 4 })

function tick(dt)
    if input:pressed("pause") then menu.pause() end
    eye:tick(dt, input)
end
