-- Belongs to scenes/start.toml. The factory works by itself, see sims/works.toml. This file holds the view, the sky and
-- what the game is about; scripts/desk.luau is what stands on the screen.
local view = require("skald/overview")
local build = require("skald/builder")
local phase = require("skald/phase")
local score = require("skald/score")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local desk = require("desk") -- scripts/desk.luau
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it
local T = data("factory")

view.keys = {
    select = "select", order = "stop", drag = "drag", fast = "fast", left = "turn_left", right = "turn_right",
    near = "closer", far = "farther",
}
build.keys = { turn = "turn", stop = "stop" }

local function again() world:load("start") end

local hour, parts = 8, nil

-- The sky follows the clock of the factory. When time races it stays at noon instead of flickering
local function sky(dt)
    local want = if sim.speed >= 30 then 11 else sim.hour
    local away = (want - hour + 12) % 24 - 12
    hour = (hour + math.clamp(away, -6 * dt, 6 * dt)) % 24
    world.sky.time = hour
end

local game
game = phase.new({
    build = {
        tick = function(g)
            if desk.sold >= T.goal then g:go("done") end
        end,
    },
    done = { -- reached. The factory goes on, and so may the player
        start = function(g)
            g.mins = math.ceil(sim.time / 60)
            g.record = score.best("minutes", g.mins, "low")
            audio:play("win")
        end,
        draw = function(g)
            if g.t > 14 then return end
            board.list({
                { "Minutes", g.mins, mark = g.record },
                { "Fastest", score.record("minutes") },
                { "Machines", sim:count("machines") },
            }, { title = `{T.goal} boards!` })
        end,
    },
}, "build")

function start()
    view.start({
        pos = v3(-5, 0, -7), dist = 40, yaw = 14, range = { 9, 150 }, pitch = { 30, 58 }, area = { -62, -62, 62, 62 },
    })
    sim.speed = 1
    hour = sim.hour
    world.sky.time = hour
    audio:loop("wind", "wind", 0.15, 2)
    board.banner("TITLE", 3, { small = `Sell {T.goal} boards. Iron alone does not make one` })
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    sky(dt)
    view.tick(dt)
    build.tick(dt)
    desk.tick(dt)
    -- Something new stands there
    local n = sim:count("machines") + sim:count("belts") + sim:count("arms") + sim:count("links")
    if parts and n > parts then audio:play("build", { vol = 0.45 }) end
    parts = n
end
function draw()
    desk.draw()
    board.keys({
        { "move", "Move the view" }, { { "turn_left", "turn_right" }, "Turn it" },
        { if input.pad then { "closer", "farther" } else "wheel", "Zoom" }, { "turn", "Turn the part" },
        { "stop", "Put the tool away" }, { "hold", "Stop the clock" },
    }, { at = "bottom", y = 872, secs = 24 })
end
