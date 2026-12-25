-- Zweikampf im Steinkreis: alles, was skald/combat meldet, und jede kurze Wirkung von fx an ihrem Platz.
-- use = Schwert ziehen und trinken, attack, heavy, block = parieren im richtigen Augenblick, dodge.
local camera, combat, save = require("skald/camera"), require("skald/combat"), require("skald/save")
local S = require("kampf/stand")
local held, waechter = require("kampf/held"), require("kampf/waechter")
local gewitter, anzeige = require("kampf/gewitter"), require("kampf/anzeige")
local spur = {} -- Kämpfer -> Leuchtspur seiner Klinge

function start()
    camera.yaw, camera.pitch, camera.dist = 0, 10, 4.4
    held.start()
    waechter.start()
    audio:loop("wind", "wind", 0.35, 1)
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
end

local function beginnt()
    S.ort = "kampf"
    -- Mitten im Kampf wird nicht gespeichert, ein Wunsch danach wartet bis zum Ende
    save.hold(true)
    save.auto("The circle")
    anzeige.sage("Block at the last moment turns a blow away.", 5)
    -- Der Stein versinkt, er stünde nur im Weg
    local p = S.stein.pos
    S.stein:collider(false)
    audio:play("physik_einsturz", { pos = p, vol = 0.5 })
    go(function()
        tween(1.6, function(k) S.stein.pos = p - UP * 1.0 * k end)
        S.stein.visible = false
    end)
end

local function am_stein()
    local nah = S.ort == "stille" and not held.bewaffnet and dist(S.held.pos, S.stein.pos) < 1.35
    anzeige.hinweis = if nah and held.f.state == "free" then "E  Take the sword" else ""
    if anzeige.hinweis ~= "" and input:pressed("use") then
        input:consume("use")
        held.nehmen(beginnt)
    end
end

function tick(dt)
    am_stein()
    held.tick(dt)
    waechter.tick(dt)
    -- Niemand verlässt den Kreis
    for _, e in { S.held, S.waechter } do
        local r = vector.magnitude(flat(e.pos))
        if S.ort == "kampf" and r > S.RING then
            e:teleport(v3(e.pos.x * S.RING / r, e.pos.y, e.pos.z * S.RING / r), e.yaw)
        end
    end
    held.kamera(dt)
end
function draw() anzeige.draw(held, waechter) end

-- ---------------- Was skald/combat meldet
-- Die Klinge leuchtet, solange sie Schaden macht
on("clip:on", function(ev)
    local e = ev.f.e
    if spur[e] then fx:stop(spur[e]) end
    local farbe = if e == S.held then { 1.6, 2.2, 3.0, 0.8 } else { 3.2, 1.0, 0.5, 0.8 }
    spur[e] = fx:trail({ who = e, color = farbe, life = 0.22, from = 0.35 })
    S.zaehl("spur")
end)
on("clip:off", function(ev)
    local e = ev.f.e
    if spur[e] then fx:stop(spur[e]) end
    spur[e] = nil
end)
on("clip:aufschlag", function(ev)
    local p = ev.f.e:bone("hand_r")
    fx:stamp({ pos = v3(p.x, 0, p.z), dir = ev.f.e.forward, len = 0.9, width = 0.2, depth = 0.1, pack = 1 })
    cam:shake(0.25)
end)

on("hit", function() S.zaehl("hit") end)
on("damage", function(ev)
    S.zaehl(if ev.f == held.f then "getroffen" else "treffer")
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
    -- Ein schwerer Treffer kippt den Blick
    if ev.amount > 20 then S.kipp = if ev.f == held.f then -5 else 3 end
end)

-- Ausgewichen ist beides: mit einer Rolle, oder mit der Klinge im richtigen Augenblick
on("dodged", function(ev)
    if ev.f == held.f and held.f.state == "parade" and ev.by then
        emit("parade", { f = ev.f, by = ev.by, act = ev.act })
        return
    end
    S.zaehl("ausgewichen")
end)
on("parade", function(ev)
    S.zaehl("parade")
    local p = (ev.f.e:bone("hand_r") + ev.f.e:bone("hand_l")) * 0.5
    time:hitstop(0.12)
    cam:shake(0.35)
    S.kipp = 4
    audio:play("klirren", { pos = p, vol = 1 })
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
    -- Die Haltung des anderen bricht
    ev.by.poise -= 34
    if ev.by.poise <= 0 then
        ev.by.poise = ev.by.max_poise
        emit("stagger", { f = ev.by, by = ev.f, act = ev.act, push = v3() })
    end
end)
on("stagger", function(ev)
    S.zaehl("taumeln")
    if ev.f.state == "ruf" then return end
    ev.f:action("stagger", "treffer", { fade = 0.06 })
end)

on("death", function(ev)
    local gewonnen = ev.f == waechter.f
    S.ort = "ende"
    ev.f:action("dead", "tod", { fade = 0.1, hold = true })
    ev.f.state, ev.f.free = "dead", false
    ev.f.e.solid = false
    save.hold(false)
    gewitter.abziehen(6)
    go(function()
        time.scale = 0.3
        wait_real(1.2)
        time.scale = 1
        anzeige.sage(if gewonnen then "The circle is yours." else "The circle keeps you.", 4)
        wait(3)
        store.duel = if gewonnen then "won" else "lost"
        if not gewonnen then change_scene("kampf", 1) end
    end)
end)
on("saved", function() S.zaehl("gespeichert") end)
