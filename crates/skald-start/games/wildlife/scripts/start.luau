-- Belongs to scenes/start.toml. The animals live by themselves, see sims/wildlife.toml. This file holds the view and
-- what the game is about; scripts/desk.luau is what stands on the screen and what the player can do.
local view = require("skald/overview")
local phase = require("skald/phase")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local desk = require("desk") -- scripts/desk.luau
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it
local T = data("wildlife")

view.keys = {
    select = "select", order = "stop", drag = "drag", fast = "fast", left = "turn_left", right = "turn_right",
    near = "closer", far = "farther",
}

local function again() world:load("start") end

-- The kind that is gone, nil while there are both
local function gone()
    if sim:count("hare") == 0 then return "hare" end
    if sim:count("fox") == 0 then return "fox" end
    return nil
end

local game
game = phase.new({
    live = {
        tick = function(g)
            g.lost = gone()
            if g.lost then
                g:go("over")
            elseif sim.day >= T.goal then
                g:go("kept")
            end
        end,
    },
    kept = { -- reached. The meadow goes on, and so may the player
        start = function() audio:play("win") end,
        draw = function(g)
            if g.t > 12 then return end
            board.list({
                { "Hares", sim:count("hare") },
                { "Foxes", sim:count("fox") },
                { "Favours left", desk.left },
            }, { title = `{T.goal} days, and both are here` })
        end,
    },
    over = {
        start = function()
            sim.paused = true
            audio:play("lose")
        end,
        tick = function()
            if input:pressed("use") then again() end
        end,
        draw = function(g)
            board.list({ { "Days", sim.day } }, { title = `The last {g.lost} is gone` })
            board.press("use", "Begin again")
        end,
    },
}, "live")

-- Events come from the rules: event = "starved" in sims/wildlife.toml
on("sim", function(e)
    if e.name == "starved" then board.note("A fox has starved", 3) end
end)

function start()
    desk.start()
    view.start({
        pos = v3(0, 0, 4), dist = 70, yaw = 20, range = { 9, 190 }, pitch = { 20, 56 },
        area = { -100, -100, 100, 100 }, orders = false,
    })
    audio:loop("wind", "wind", 0.2, 2)
    board.banner("TITLE", 3, { small = `Hares eat grass, foxes eat hares. Keep both alive for {T.goal} days` })
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    view.tick(dt)
    if game.name ~= "over" then desk.tick() end
end
function draw()
    if game.name ~= "over" then
        desk.draw()
        board.keys({
            { "move", "Move the view" }, { { "turn_left", "turn_right" }, "Turn it" },
            { if input.pad then { "closer", "farther" } else "wheel", "Zoom" }, { "stop", "Put the tool away" },
            { "hold", "Stop the clock" },
        }, { at = "bottom", y = 936, secs = 24 })
    end
    view.draw()
end
