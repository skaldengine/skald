-- Die kleine Festung bei Nacht. Ein Siegel, drei Schützen, sechs Wachen, drei Leute, die nur ihre Arbeit tun.
local camera = require("skald/camera")
local ai = require("skald/ai")
local combat = require("skald/combat")
local besatzung, spieler, anzeige = require("ki/besatzung"), require("ki/spieler"), require("ki/anzeige")

local held, siegel = world:find("hero"), world:find("siegel")
local heim = siegel.pos

function start()
    camera.yaw, camera.pitch, camera.dist, camera.side = held.yaw, 14, 3.6, 0.5
    spieler.start(held)
    besatzung.start()
    audio:loop("wind", "wind", 0.25, 1)
    audio:loop("feuer", "feuer", 0.8, 1, { pos = v3(-4, 0.5, 2), range = 16 })
    anzeige.say("Get the seal. Stay in the dark.")
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

local function take()
    if store.taken then return end
    local near = dist(flat(held.pos), flat(heim)) < 2.2
    anzeige.hint = if near then "E  Take the seal" else ""
    if near and input:pressed("use") then
        store.taken = true
        store.unseen = not store.seen
        anzeige.hint = ""
        held:play("nehmen", { fade = 0.2 })
        nav:noise(heim, 6, held, { kind = "stone" })
        anzeige.say(if store.unseen then "Taken, and nobody knows." else "Taken.")
        go(function()
            wait(0.7)
            siegel:attach(held, "hand_left", v3(0, 0, 0))
        end)
    end
end

function tick(dt)
    ai.update(dt)
    spieler.tick(dt)
    spieler.camera(dt)
    take()
    siegel.glow = 1.2 + 0.5 * math.sin(time.now * 1.7)
    -- Mehr als erlaubt dürfen nie zugleich zuschlagen
    store.most = math.max(store.most or 0, besatzung.attackers())
end
function draw() anzeige.draw() end

on("spotted", function(ev)
    if ev.by == held then
        store.seen, store.by = true, store.by or ev.who.name
        audio:play("boss_laut", { pos = ev.who.pos, vol = 0.35, pitch = 1.5 })
    end
end)
on("ai:hm", function(ev) audio:play("held_laut", { pos = ev.who.pos, vol = 0.5, pitch = 0.85 }) end)
on("ai:loose", function(ev) audio:play("swing", { pos = ev.pos, vol = 0.7, pitch = 1.6 }) end)
on("ai:shot", function(ev) audio:play("klirren", { pos = ev.pos, vol = 0.3, pitch = 1.8, range = 18 }) end)
on("door", function(ev) audio:play("stampfer", { pos = ev.pos, vol = 0.25, pitch = 0.7, range = 26 }) end)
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
on("stagger", function(ev) ev.f:action("stagger", "treffer", { fade = 0.05 }) end)
on("death", function(ev)
    ev.f:action("dead", "tod", { hold = true, fade = 0.08 })
    ev.f.state, ev.f.free = "dead", false
    ev.f.e.solid, ev.f.e.hurtable = false, false
    if ev.f == spieler.f then
        store.died = true
        anzeige.say("They got you.")
        go(function()
            wait(3)
            world:load("ki")
        end)
    end
end)
