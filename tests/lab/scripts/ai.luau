-- The small fort at night. A seal, three archers, six guards, three people who only do their work.
local camera = require("skald/camera")
local ai = require("skald/ai")
local combat = require("skald/combat")
local crew, player, display = require("ai/crew"), require("ai/player"), require("ai/display")

local hero, seal = world:find("hero"), world:find("seal")
local home = seal.pos

function start()
    camera.yaw, camera.pitch, camera.dist, camera.side = hero.yaw, 14, 3.6, 0.5
    player.start(hero)
    crew.start()
    audio:loop("wind", "wind", 0.25, 1)
    audio:loop("fire", "fire", 0.8, 1, { pos = v3(-4, 0.5, 2), range = 16 })
    display.say("Get the seal. Stay in the dark.")
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

local function take()
    if store.taken then return end
    local near = dist(flat(hero.pos), flat(home)) < 2.2
    display.hint = if near then "E  Take the seal" else ""
    if near and input:pressed("use") then
        store.taken = true
        store.unseen = not store.seen
        display.hint = ""
        hero:play("take", { fade = 0.2 })
        nav:noise(home, 6, hero, { kind = "stone" })
        display.say(if store.unseen then "Taken, and nobody knows." else "Taken.")
        go(function()
            wait(0.7)
            seal:attach(hero, "hand_left", v3(0, 0, 0))
        end)
    end
end

function tick(dt)
    ai.update(dt)
    player.tick(dt)
    player.camera(dt)
    take()
    seal.glow = 1.2 + 0.5 * math.sin(time.now * 1.7)
    store.most = math.max(store.most or 0, crew.attackers())
end
function draw() display.draw() end

on("spotted", function(ev)
    if ev.by == hero then
        store.seen, store.by = true, store.by or ev.who.name
        audio:play("boss_loud", { pos = ev.who.pos, vol = 0.35, pitch = 1.5 })
    end
end)
on("ai:hm", function(ev) audio:play("hero_loud", { pos = ev.who.pos, vol = 0.5, pitch = 0.85 }) end)
on("ai:loose", function(ev) audio:play("swing", { pos = ev.pos, vol = 0.7, pitch = 1.6 }) end)
on("ai:shot", function(ev) audio:play("clatter", { pos = ev.pos, vol = 0.3, pitch = 1.8, range = 18 }) end)
on("door", function(ev) audio:play("stomper", { pos = ev.pos, vol = 0.25, pitch = 0.7, range = 26 }) end)
on("damage", function(ev)
    fx:burst({
        kind = "sparks",
        pos = ev.pos,
        count = 16,
        vel = ev.dir * 1.5 + UP,
        spread = 2.2,
        size = 0.005,
        life = 0.4,
        gravity = 6,
        color = { 4, 2.2, 0.9, 1 },
    })
end)
on("stagger", function(ev) ev.f:action("stagger", "hits", { fade = 0.05 }) end)
on("death", function(ev)
    ev.f:action("dead", "death", { hold = true, fade = 0.08 })
    ev.f.state, ev.f.free = "dead", false
    ev.f.e.solid, ev.f.e.hurtable = false, false
    if ev.f == player.f then
        store.died = true
        display.say("They got you.")
        go(function()
            wait(3)
            world:load("ai")
        end)
    end
end)
