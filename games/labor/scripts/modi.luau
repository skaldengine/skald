-- Belongs to scenes/modi.toml: a race for two to four people at one screen. Pressing "use" on a device joins.
local player = require("skald/player")
local players = require("skald/players")
local health = require("skald/health")
local parts = require("skald/parts")
local spawn = require("skald/spawn")
local score = require("skald/score")
local board = require("skald/board")
local phase = require("skald/phase")

spawn.floor = 34

local game
local function make(p)
    local at = spawn.best("", { away = {} })
    for _, q in players.list do
        if q.player then at = spawn.best("", { away = { q.player.e } }) end
    end
    local e = world:spawn({ name = "runner" .. p.n, character = "modi_runner", pos = at.pos })
    local c = p.color
    e.tint = { 0.45 + 0.75 * c[1], 0.45 + 0.75 * c[2], 0.45 + 0.75 * c[3], 1 }
    parts.add(e, "health", { hp = 3, safe = 1.0 })
    return player.new(e, {
        kind = "third",
        input = p.input,
        cam = p.cam,
        move = { speed = 4.6, sprint = 1.25, jump = 7.2, jumps = 2, gravity = 20, air = 0.6 },
        view = { dist = 4.6, pitch = 14 },
        keys = { sprint = "sprint" },
    })
end
players.start({ most = 4, split = true, make = make })

game = phase.new({
    wait = {
        still = true,
        tick = function(g) if #players.list >= 2 then g:go("ready") end end,
        draw = function() board.note("Press use to join", 0.3) end,
    },
    ready = {
        secs = 1.5,
        next = "race",
        still = true,
        draw = function(g) board.clock(math.ceil(g.left), { at = "center", low = false, digits = 0, size = 90 }) end,
    },
    race = {
        start = function()
            score.clock("race"):reset()
            score.clock("race"):start()
        end,
        draw = function() board.clock(score.clock("race").secs, { at = "top", low = false, size = 30 }) end,
    },
    over = {
        start = function(_, who)
            score.clock("race"):stop()
            for _, p in players.list do
                local won = p.player.e == who
                board.banner(if won then "First" else "Beaten", 3, { view = p.n, color = p.color })
            end
            audio:play("modi_win")
        end,
    },
}, "wait")
-- The bot asks what is going on
modi = { game = game, players = players }

on("modi_goal", function(ev)
    if game.name == "race" then game:go("over", ev.by) end
end)
on("picked", function(ev)
    local p = player.of(ev.by)
    if p then score.add("coins", 1, ev.by.name) end
end)
on("died", function(ev) spawn.back(ev.who, 0.8) end)
on("moved", function(ev)
    if ev.what ~= "land" then return end
    fx:burst({
        kind = "staub",
        pos = ev.who.pos,
        count = 7,
        spread = 1.1,
        size = 0.12,
        life = 0.5,
        color = { 0.7, 0.6, 0.45, 0.3 },
    })
end)

function tick()
    if #players.list == 0 then
        -- Until somebody comes the camera looks around
        cam.pos = v3(5.5 * math.sin(time.now * 0.15) + 1, 43.4, 11)
        cam.target = v3(0, 41.2, -6)
        cam.fov = 52
    end
    for _, p in players.list do
        local h = health.of(p.player.e)
        p.player.e.visible = h.immune <= 0 or math.floor(time.now * 14) % 2 == 0
    end
end

function draw()
    for _, p in players.list do
        local e = p.player.e
        board.hearts(health.of(e).hp, 3, { at = "top left", view = p.n, key = p.n, size = 26, color = p.color })
        local n = score.get("coins", e.name)
        board.count(n, { at = "top right", view = p.n, key = "coins" .. p.n, icon = "star", size = 28 })
    end
end
