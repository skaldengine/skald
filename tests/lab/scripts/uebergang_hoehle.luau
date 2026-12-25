-- Die Höhle hinter dem Gang. use am Ufer wirft einen Stein ins Wasser, use am großen Kristall führt zurück,
-- diesmal mit einem Schnitt: change_scene blendet aus, das Fenster zeigt so lange den Ladebalken.
local camera = require("skald/camera")
local gang, gehen = require("uebergang/gang"), require("uebergang/gehen")
local held, herz = world:find("hero"), world:find("heart")
local O = gang.VERSATZ
local TEICH = v3(-3.5, 0, -48.6) + O
local hinweis, naechster, geworfen = "", 1, 0

function start()
    camera.dist = 3.4
    if world.arrival then
        -- Position, Blick und Helligkeit sind schon da und bleiben, wie sie sind
        gang.luft(1)
        return
    end
    camera.yaw, camera.pitch = 0, 8
    gehen.fackel()
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
end

-- Fällt ins Wasser, wenn dort welches ist
local function platsch(p, weite, kraft)
    local w = world:water(p.x, p.z)
    if not w or w.depth < 0.05 then return false end
    world:ripple(p, weite, kraft)
    return true
end
local function tropfen()
    if time.now < naechster then return end
    naechster = time.now + rand(0.4, 1.3)
    platsch(TEICH + v3(rand(-6, 6), 0, rand(-4, 5)), 0.12, rand(0.3, 0.6))
end

local function werfen(ziel)
    local von = held:bone("hand_l")
    local stein = world:spawn({ model = "rock0", pos = von, scale = 0.09, rot = { rand(0, 360), 0, 0 }, snow = 0 })
    go(function()
        tween(0.8, function(k)
            stein.pos = von + (ziel - von) * k + UP * 5 * k * (1 - k)
            stein:rotate(900 * k, 400 * k, 0)
        end)
        stein:remove()
        if not platsch(ziel, 0.35, 1.6) then return end
        geworfen += 1
        store.uebergang_stones = geworfen
        audio:play("klang_step_water", { pos = ziel, vol = 1, pitch = 0.6 })
        local spritzer = { kind = "gischt", pos = ziel, count = 30, vel = UP * 2.2, spread = 0.9, size = 0.02 }
        spritzer.life, spritzer.gravity = 0.8, 9
        fx:burst(spritzer)
    end)
end

local function benutzen()
    local vor = held.pos + held.forward * 4.5
    local w = world:water(vor.x, vor.z)
    if dist(held.pos, herz.pos) < 1.7 then
        hinweis = "E  Touch the crystal"
        if input:pressed("use") then
            gehen.geht = true
            store.uebergang_visits = (store.uebergang_visits or 0) + 1
            go(function() change_scene("uebergang", 1) end)
        end
    elseif w and w.depth > 0.1 then
        hinweis = "E  Throw a stone"
        if input:pressed("use") then werfen(v3(vor.x, w.y, vor.z)) end
    end
end

function tick(dt)
    gehen.tick(dt)
    gehen.verlassen()
    local z = held.pos.z - O.z
    gang.luft(gang.stufe(z, -29, -19))
    tropfen()
    herz.glow = 1.6 + 0.5 * math.sin(time.now * 1.3)
    hinweis = ""
    if not gehen.geht then benutzen() end
end

function draw()
    if hinweis ~= "" then ui:text(ui.width / 2, 900, hinweis, { size = 26, align = 0.5, shadow = 0.8 }) end
end
