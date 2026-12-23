-- Belongs to scenes/start.toml. The people live by themselves, see sims/town.toml. This file holds the view, the sky,
-- the sails of the mills and what the game is about; scripts/desk.luau is what stands on the screen.
local view = require("skald/overview")
local build = require("skald/builder")
local phase = require("skald/phase")
local score = require("skald/score")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local desk = require("desk") -- scripts/desk.luau
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it
local T = data("town")

view.keys = {
    select = "select", order = "stop", drag = "drag", fast = "fast", left = "turn_left", right = "turn_right",
    near = "closer", far = "farther",
}
build.keys = { turn = "turn", stop = "stop" }

local function again() world:load("start") end

local sails, look_again, hour = {}, 0, 7
local houses -- how many there were at the last look

-- Sails belong to mills, and mills come and go
local function dress()
    local here = {}
    for _, id in sim:find("buildings", "kind == mill") do
        here[id] = true
        if sails[id] then continue end
        local yaw = sim:get(id, "heading")
        local front = v3(-math.sin(math.rad(yaw)), 0, -math.cos(math.rad(yaw)))
        local e = world:spawn({ model = "sails", pos = sim:pos(id) + front * 3 + UP * 8, rot = { yaw, 0, 0 } })
        sails[id] = { e = e, yaw = yaw, turn = rand(0, 360) }
    end
    for id, s in sails do
        if here[id] then continue end
        s.e:remove()
        sails[id] = nil
    end
end
-- The sky follows the clock of the town. When time races it stays at noon instead of flickering
local function sky(dt)
    local want = if sim.speed >= 30 then 11 else sim.hour
    local away = (want - hour + 12) % 24 - 12
    hour = (hour + math.clamp(away, -6 * dt, 6 * dt)) % 24
    world.sky.time = hour
end
-- The king pays for growth, once for everybody
local function gifts()
    local people = sim:count("people")
    if people > store.most then
        sim.money += (people - store.most) * T.gift
        store.most = people
        audio:play("coin", { vol = 0.25 })
    end
    return people
end

local game
game = phase.new({
    grow = {
        tick = function(g)
            local people = gifts()
            if people >= T.goal and sim:mean("people", "mood") >= T.mood then
                g:go("town")
            elseif people < T.few then
                g:go("over")
            end
        end,
    },
    town = { -- reached. The town goes on, and so may the player
        start = function(g)
            g.day = math.floor(sim.day) + 1
            g.record = score.best("day", g.day, "low")
            audio:play("win")
        end,
        tick = gifts,
        draw = function(g)
            if g.t > 14 then return end
            board.list({
                { "Day", g.day, mark = g.record },
                { "Earliest", score.record("day") },
                { "Buildings", sim:count("buildings") },
            }, { title = "A town!" })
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
        draw = function()
            board.list({ { "Days", math.floor(sim.day) + 1 } }, { title = "Nearly everybody has left" })
            board.press("use", "Begin again")
        end,
    },
}, "grow")

on("sim", function(e)
    if e.name == "broke" then board.note(`A {sim:name(e.id) or "workshop"} has no money left`, 3) end
    if e.name == "starved" then board.note("Somebody has starved", 3) end
end)

function start()
    -- A town from a saved game knows it already
    if not (world.restored and store.most) then store.most = sim:count("people") end
    view.start({
        pos = v3(0, 0, 2), dist = 92, yaw = 16, range = { 16, 220 }, pitch = { 24, 56 },
        area = { -112, -112, 112, 112 },
    })
    sim.speed = 3
    hour = sim.hour
    world.sky.time = hour
    dress()
    audio:loop("wind", "wind", 0.2, 2)
    board.banner("TITLE", 3, { small = `Make it a town: {T.goal} people who like to live here` })
end
-- Twice a second: new mills, new houses
local function look()
    dress()
    local n = sim:count("buildings")
    if houses and n > houses then audio:play("build", { vol = 0.6 }) end
    houses = n
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    look_again -= dt
    if look_again <= 0 then
        look_again = 0.5
        look()
    end
    for _, s in sails do
        if not sim.paused then s.turn = (s.turn + dt * 40) % 360 end
        s.e:rotate(s.yaw, 0, s.turn)
    end
    sky(dt)
    view.tick(dt)
    build.tick(dt)
    desk.tick(dt)
end
function draw()
    if game.name == "over" then return end
    desk.draw()
    board.keys({
        { "move", "Move the view" }, { { "turn_left", "turn_right" }, "Turn it" },
        { if input.pad then { "closer", "farther" } else "wheel", "Zoom" }, { "turn", "Turn the house" },
        { "stop", "Put the tool away" }, { "hold", "Stop the clock" },
    }, { at = "bottom", y = 936, secs = 24 })
end
