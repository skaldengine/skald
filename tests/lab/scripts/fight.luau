-- A duel in a stone circle: everything skald/combat reports, and every short effect of fx in its place.
-- use = draw the sword and drink, attack, heavy, block = parry at the right moment, dodge.
local camera, combat, save = require("skald/camera"), require("skald/combat"), require("skald/save")
local S = require("fight/stand")
local hero, watchman = require("fight/hero"), require("fight/watchman")
local thunderstorm, display = require("fight/thunderstorm"), require("fight/display")
local streak = {}

function start()
    camera.yaw, camera.pitch, camera.dist = 0, 10, 4.4
    hero.start()
    watchman.start()
    audio:loop("wind", "wind", 0.35, 1)
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
end

local function begins()
    S.place = "fight"
    save.hold(true)
    save.auto("The circle")
    display.saga("Block at the last moment turns a blow away.", 5)
    local p = S.stone.pos
    S.stone:collider(false)
    audio:play("physics_collapse", { pos = p, vol = 0.5 })
    go(function()
        tween(1.6, function(k) S.stone.pos = p - UP * 1.0 * k end)
        S.stone.visible = false
    end)
end

local function at_stone()
    local near = S.place == "silence" and not hero.armed and dist(S.hero.pos, S.stone.pos) < 1.35
    display.hint = if near and hero.f.state == "free" then "E  Take the sword" else ""
    if display.hint ~= "" and input:pressed("use") then
        input:consume("use")
        hero.take(begins)
    end
end

function tick(dt)
    at_stone()
    hero.tick(dt)
    watchman.tick(dt)
    for _, e in { S.hero, S.watchman } do
        local r = vector.magnitude(flat(e.pos))
        if S.place == "fight" and r > S.RING then
            e:teleport(v3(e.pos.x * S.RING / r, e.pos.y, e.pos.z * S.RING / r), e.yaw)
        end
    end
    hero.camera(dt)
end
function draw() display.draw(hero, watchman) end

on("clip:on", function(ev)
    local e = ev.f.e
    if streak[e] then fx:stop(streak[e]) end
    local colour = if e == S.hero then { 1.6, 2.2, 3.0, 0.8 } else { 3.2, 1.0, 0.5, 0.8 }
    streak[e] = fx:trail({ who = e, color = colour, life = 0.22, from = 0.35 })
    S.count("streak")
end)
on("clip:off", function(ev)
    local e = ev.f.e
    if streak[e] then fx:stop(streak[e]) end
    streak[e] = nil
end)
on("clip:cuff", function(ev)
    local p = ev.f.e:bone("hand_r")
    fx:stamp({ pos = v3(p.x, 0, p.z), dir = ev.f.e.forward, len = 0.9, width = 0.2, depth = 0.1, pack = 1 })
    cam:shake(0.25)
end)

on("hit", function() S.count("hit") end)
on("damage", function(ev)
    S.count(if ev.f == hero.f then "struck" else "hits")
    fx:burst({
        kind = "sparks",
        pos = ev.pos,
        count = math.floor(10 + ev.amount),
        vel = ev.dir * 1.8 + UP,
        spread = 2.4,
        size = 0.006,
        life = 0.45,
        gravity = 7,
        color = { 5, 2.4, 0.8, 1 },
    })
    if ev.amount > 20 then S.tilt = if ev.f == hero.f then -5 else 3 end
end)

on("dodged", function(ev)
    if ev.f == hero.f and hero.f.state == "parade" and ev.by then
        emit("parade", { f = ev.f, by = ev.by, act = ev.act })
        return
    end
    S.count("dodged")
end)
on("parade", function(ev)
    S.count("parade")
    local p = (ev.f.e:bone("hand_r") + ev.f.e:bone("hand_l")) * 0.5
    time:hitstop(0.12)
    cam:shake(0.35)
    S.tilt = 4
    audio:play("clatter", { pos = p, vol = 1 })
    fx:ring({ pos = ev.f.e.pos, from = 0.3, to = 2.4, width = 0.5, life = 0.35, color = { 3, 2.4, 1.2, 1 } })
    fx:burst({
        kind = "sparks",
        pos = p,
        count = 90,
        vel = ev.f.e.forward * 2 + UP,
        spread = 3.5,
        size = 0.006,
        life = 0.6,
        gravity = 8,
        color = { 9, 5, 1.6, 1 },
    })
    ev.by.poise -= 34
    if ev.by.poise <= 0 then
        ev.by.poise = ev.by.max_poise
        emit("stagger", { f = ev.by, by = ev.f, act = ev.act, push = v3() })
    end
end)
on("stagger", function(ev)
    S.count("stagger")
    if ev.f.state == "call" then return end
    ev.f:action("stagger", "hits", { fade = 0.06 })
end)

on("death", function(ev)
    local won = ev.f == watchman.f
    S.place = "finish"
    ev.f:action("dead", "death", { fade = 0.1, hold = true })
    ev.f.state, ev.f.free = "dead", false
    ev.f.e.solid = false
    save.hold(false)
    thunderstorm.subtract(6)
    go(function()
        time.scale = 0.3
        wait_real(1.2)
        time.scale = 1
        display.saga(if won then "The circle is yours." else "The circle keeps you.", 4)
        wait(3)
        store.duel = if won then "won" else "lost"
        if not won then change_scene("fight", 1) end
    end)
end)
on("saved", function() S.count("saved") end)
