-- Belongs to scenes/start.toml. Doors, plates, beams and checkpoints work by themselves, they are parts in the scene.
-- What is left for the script: who plays, the clock, and the way out.
local player = require("skald/player")
local health = require("skald/health")
local spawn = require("skald/spawn")
local score = require("skald/score")
local board = require("skald/board")
local parts = require("skald/parts")
local phase = require("skald/phase")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local hero, goal = world:find("hero"), world:find("goal")
local clock = score.clock("run")
local CORES = 3
local record, hint, tip = false, {}, nil

-- Speed, slide, run along walls: every number is in skald docs building-blocks
local me = player.new(hero, { kind = "first", move = { speed = 4.6, slide = true, wall = true, jump = 6.8 } })
spawn.floor = -5
local function again() world:load("start") end

local game
game = phase.new({
    play = {
        start = function()
            clock:reset()
            board.banner("TITLE", 2.2, { small = "Find three cores and the way out" })
        end,
        tick = function()
            -- The clock starts with the first step
            if not clock.from and vector.magnitude(hero.vel) > 0.5 then clock:start() end
        end,
    },
    over = {
        still = true,
        start = function()
            clock:stop()
            record = score.best("time", clock.secs, "low")
            audio:play("win")
        end,
        tick = function(g)
            if g.t > 1 and input:pressed("use") then again() end
        end,
        draw = function()
            local rows = {
                { "Time", clock.text, mark = record },
                { "Best", score.time(score.record("time")) },
                { "Falls", score.get("falls") },
            }
            board.list(rows, { title = if record then "New record" else "You are out" })
            board.press("use", "Run again")
        end,
    },
}, "play")

on("goal", function()
    if game.name ~= "play" then return end
    if score.get("cores") < CORES then
        board.note(`{CORES - score.get("cores")} cores are missing`)
        return
    end
    game:go("over")
end)
on("picked", function() goal.glow = 0.1 + 0.9 * score.get("cores") end)
on("died", function(ev)
    score.add("falls")
    audio:play("lose", { vol = 0.5 })
    spawn.back(ev.who, 0.5)
end)
on("hurt", function(ev)
    audio:play("hurt")
    cam:shake(0.5)
    me.view:kick(3, rand(-2, 2))
end)
local LOUD = { jump = 0.4, land = 0.5, slide = 0.6, wall = 0.4 }
on("moved", function(ev)
    local v = LOUD[ev.what]
    if v then audio:play(if ev.what == "wall" then "land" else ev.what, { pos = hero.pos, vol = v }) end
end)

-- Short hints, each once
local HINTS = {
    { z = -11.5, key = "crouch", text = "Hold it while you run, and you slide" },
    { z = -22.5, key = "jump", text = "Jump at the panels and run along them. Jump again to push off" },
    { z = -50.5, text = "The plate opens the door for a moment" },
}
function start() audio:loop("hum", "hum", 0.35, 2) end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    for i, h in HINTS do
        if not hint[i] and hero.pos.z < h.z then
            hint[i] = true
            tip = { key = h.key, text = h.text, till = time.now + 5 }
        end
    end
    for _, b in world:all("beam") do
        b.visible = parts.of(b, "hurt").on
    end
end

function draw()
    if game.name ~= "play" then return end
    board.cross({ size = 5, spread = 4, color = { 1, 1, 1, 0.55 } })
    board.clock(clock.secs, { at = "top", low = false, size = 32 })
    board.count(`{score.get("cores")} / {CORES}`, { at = "top right", icon = "mark", color = { 0.45, 0.9, 1, 1 } })
    local h = health.of(hero)
    if h.k < 1 then board.bar(h.k, { at = "bottom left", low = 0.4 }) end
    board.keys({
        { "move", "Walk" }, { "look", "Look" }, { "sprint", "Run" }, { "jump", "Jump" }, { "crouch", "Crouch" },
    }, { secs = 12 })
    if tip and time.now < tip.till then
        board.press(tip.key, tip.text, { a = math.min((tip.till - time.now) * 2, 1) })
    end
end
