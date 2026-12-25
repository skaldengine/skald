-- Belongs to scenes/start.toml. Coins, springs, traps and checkpoints work by themselves, they are parts in the scene.
-- What is left for the script: who plays, what happens at the end, and what stands on the screen.
local player = require("skald/player")
local health = require("skald/health")
local spawn = require("skald/spawn")
local score = require("skald/score")
local board = require("skald/board")
local phase = require("skald/phase")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local hero = world:find("hero")
local all = #world:all("coin")
local clock = score.clock("run")
local record = false

local me = player.new(hero, {
    kind = "side",
    move = { speed = 5.6, sprint = 1.25, jump = 8.4, jumps = 2, gravity = 21, air = 0.55 },
    view = { dist = 12, height = 1.3, pitch = 5, ahead = 2.6 },
})
spawn.floor = 33 -- below the islands
local function again() world:load("start") end

local game
game = phase.new({
    play = {
        start = function()
            clock:reset()
            clock:start()
            board.banner("TITLE", 1.6, { small = "Reach the flag. Coins are extra" })
        end,
    },
    over = {
        still = true,
        start = function()
            clock:stop()
            record = score.best("time", clock.secs, "low")
            audio:play("win")
            for i = 0, 5 do
                fx:burst({
                    kind = "sparks",
                    pos = hero.pos + v3(i - 2.5, 2.5, -0.5),
                    count = 40,
                    vel = UP * 4,
                    spread = 4,
                    size = 0.02,
                    life = 1.4,
                    gravity = 6,
                    color = { 6, 3 + i % 2 * 3, 1 + i, 1 },
                })
            end
        end,
        tick = function(g)
            if g.t > 1 and input:pressed("use") then again() end
        end,
        draw = function()
            local rows = {
                { "Time", clock.text, mark = record },
                { "Best", score.time(score.record("time")) },
                { "Coins", `{score.get("coins")} of {all}` },
                { "Falls", score.get("falls") },
            }
            board.list(rows, { title = if record then "New record" else "Done" })
            board.press("use", "Play again")
        end,
    },
}, "play")

on("goal", function() if game.name == "play" then game:go("over") end end)
on("died", function(ev)
    score.add("falls")
    audio:play("lose", { vol = 0.6 })
    spawn.back(ev.who, 0.8)
end)
on("hurt", function(ev)
    if ev.who ~= hero then return end
    audio:play("hurt", { pos = hero.pos })
    cam:shake(0.35)
end)
on("moved", function(ev)
    if ev.what == "jump" then audio:play("jump", { pos = hero.pos, vol = 0.5 }) end
    if ev.what == "land" then
        audio:play("land", { pos = hero.pos, vol = 0.4 })
        local dust = { 0.7, 0.6, 0.45, 0.3 }
        fx:burst({ kind = "dust", pos = hero.pos, count = 7, spread = 1.1, size = 0.12, life = 0.5, color = dust })
    end
end)

function start() audio:loop("wind", "wind", 0.25, 2) end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    -- Burrs roll as far as they travel
    for _, b in world:all("burr") do
        b:rotate(0, 0, -math.deg((b.pos.x) / 0.42))
    end
    -- Whoever was just hit blinks
    local h = health.of(hero)
    hero.visible = h.immune <= 0 or math.floor(time.now * 14) % 2 == 0
end

function draw()
    board.hearts(health.of(hero).hp, 3, { at = "top left" })
    board.count(`{score.get("coins")} / {all}`, { at = "top right", icon = "star", key = "coins" })
    if game.name ~= "play" then return end
    board.clock(clock.secs, { at = "top", low = false, size = 32 })
    board.keys({ { "sides", "Walk" }, { "sprint", "Run" }, { "jump", "Jump, in the air once more" } }, { secs = 12 })
end
