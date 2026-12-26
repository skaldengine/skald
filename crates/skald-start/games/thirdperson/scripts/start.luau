-- Belongs to scenes/start.toml. The engine calls start(), tick(dt) and draw(). All three are optional.
-- What the crystal does is in scripts/components/crystal.luau: a component belongs to one object, this file to all.
-- Everything a script can do: skald docs scripting. What skald/player is: skald docs building-blocks
local player = require("skald/player")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local hero = world:find("hero")

local function again() world:load("start") end
-- How the figure moves and what the camera does: skald docs skald/move, skald docs skald/view
player.new(hero, {
    kind = "third",
    -- A walk, and a run with the sprint key. Low values of accel and stop show the weight of the body
    move = { speed = 1.9, sprint = 2.75, jump = 5.4, accel = 16, stop = 20 },
    view = { dist = 3.6, pitch = 10 },
})

function start()
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
    board.banner("TITLE", 3, { small = "A crystal floats between the standing stones. Go and touch it" })
end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
end

function draw()
    -- What the keys do, for the first seconds
    board.keys({
        { "move", "Walk" }, { "look", "Look around" }, { "sprint", "Run" }, { "jump", "Jump" }, { "pause", "Menu" },
    }, { secs = 14 })
end
