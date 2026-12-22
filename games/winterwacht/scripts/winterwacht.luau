-- Winterwacht: am Feuer erwachen, dem Pfad folgen, das Schwert ziehen, den Frostwächter besiegen.
-- Die Teile liegen im Ordner winterwacht/.
local G = require("winterwacht/stand")
local camera, story = require("skald/camera"), require("skald/story")
local hud = require("hud")
local held, boss, altar, bann = G.held, G.boss, G.altar, G.bann
local kampf, klinge = require("winterwacht/kampf"), require("winterwacht/schwert")
local lager, steuern = require("winterwacht/lager"), require("winterwacht/steuerung")
require("winterwacht/ende")
require("winterwacht/treffer")
require("winterwacht/schritte")

function start()
    audio:loop("wind", "wind", 0.45, 2)
    audio:loop("lagerfeuer", "feuer", 0.9, 1, { pos = v3(3, world:ground(3, 36) + 0.3, 36), range = 14 })
    for i, s in world:all("schale") do
        audio:loop("schale" .. i, "feuer", 0.5, 1, { pos = s.pos + UP * 1.2, range = 9 })
    end
    boss:base("knien")
    boss.glow = 0.12
    hud.init(G)
    if store.checkpoint == "arena" then
        klinge.bewaffnen()
        klinge.altar_unten()
        klinge.eis_weg()
        bann.glow = 3
        for _, m in world:all("rune") do
            m.glow = 1.1
        end
        boss:base("stand")
        boss.glow = 0.7
        held:teleport(v3(0, world:ground(0, 7.5), 7.5), 0)
        camera.yaw, camera.pitch = 0, 10
        world.fade = 0
        cam:cut()
        go(function() fade_to(1, 1.2) end)
        kampf.beginnt(true)
        return
    end
    lager()
end

-- Pause: weiter oder verlassen
local function im_menue()
    if input:pressed("pause") or input:pressed("use") then
        G.menu = false
        time.scale = 1
    end
    if input:pressed("heavy") then world:quit() end
end

-- Vor dem Lagerfeuer, bis jemand beginnt
local function im_titel(real)
    G.title = (G.title or 0) + real
    if
        G.title > 1.5
        and (input:pressed("use") or input:pressed("attack") or input:pressed("skip") or input:pressed("dodge"))
    then
        audio:play("ui_auswahl", { vol = 0.6 })
        G.mode = "los"
    end
end

-- Nach dem Abspann beginnt es von vorn
local function am_ende(real)
    G.end_t += real
    if G.end_t > 9 and not G.over then
        G.over = true
        go(function()
            fade_to(0, 1.6)
            store.gewonnen = nil
            world:load("winterwacht")
        end)
    end
end

function tick(dt)
    local real = time.real_dt
    story.update(real)
    hud.update(real)
    if G.menu then
        im_menue()
        return
    end
    if G.mode == "titel" then
        im_titel(real)
        return
    end
    if G.mode == "ende" then
        am_ende(real)
        return
    end
    if G.dead_t then
        G.dead_t += real
    end
    if G.mode ~= "lager" and G.mode ~= "kampf" then return end
    if input:pressed("pause") then
        G.menu = true
        time.scale = 0
        return
    end
    if G.F then G.F:update(dt, G.lock) end
    if G.B then G.B:update(dt, held) end
    steuern(dt)
    if G.mode == "kampf" then kampf.update(dt) end
    G.prompt = nil
    if G.mode == "lager" and dist(held.pos, altar.pos) < 1.75 then
        G.prompt = "Schwert ziehen"
        if input:pressed("use") then
            go(klinge.ziehen)
            return
        end
    end
    camera.follow(held, G.lock, real)
end

function draw()
    hud.draw()
    story.draw()
end
