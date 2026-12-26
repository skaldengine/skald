-- Belongs to scenes/start.toml. The engine calls start(), tick(dt) and draw(). All three are optional.
-- Where to go from here: skald docs kinds-of-games, skald docs building-blocks, skald docs scripting
local player = require("skald/player")
local view = require("skald/view")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local cube = world:find("cube")
-- Mouse or right stick turn the view, the wheel brings it closer. Once somebody plays a figure, the camera is theirs
local eye = cube and view.new("orbit", cube, { dist = 4.6, pitch = 12, idle = 4 })

local function again() world:load("start") end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    if eye and not player.list[1] then eye:tick(dt, input) end
end
function draw()
    local first = if player.list[1] then { "move", "Walk" } else { "wheel", "Closer" }
    board.keys({ first, { "look", "Turn the view" }, { "pause", "Menu" } }, { secs = 10 })
end
