-- Winterwacht, das Schwert: aus dem Altar ziehen, der Altar versinkt, das Eis bricht, der Wächter erwacht.
local G = require("winterwacht/stand")
local camera, story = require("skald/camera"), require("skald/story")
local waechter = require("waechter")
local held, boss, schwert, altar, bann = G.held, G.boss, G.schwert, G.altar, G.bann
local S, kampf = require("winterwacht/stimmung"), require("winterwacht/kampf")
local M = {}

function M.bewaffnen()
    G.armed = true
    schwert:attach(held, "weapon")
    schwert.glow = 1.0
    held:base("kampf")
end

function M.eis_weg()
    for _, e in world:all("bannEis") do
        e:remove()
    end
end

local function eis_bricht()
    audio:play("eis_bricht", { pos = boss.pos, vol = 1 })
    cam:shake(0.8)
    for _, e in world:all("bannEis") do
        fx:burst({
            kind = "chunks",
            pos = e.pos + UP * 0.8,
            count = 46,
            area = v3(0.3, 0.7, 0.3),
            vel = UP * 2.2 + vector.normalize(flat(e.pos - boss.pos) + v3(0.01, 0, 0)) * 3.5,
            spread = 2.8,
            size = 0.045,
            life = 2.4,
            gravity = 9.8,
            color = { 0.45, 0.72, 1.0, 1 },
        })
    end
    M.eis_weg()
    S.schnee_stoss(boss.pos, 90, 1.3)
end

-- Gleich im Boden, ohne Bewegung
function M.altar_unten()
    altar:collider(false)
    altar.pos = v3(0, -1.36, 0)
end

local function altar_versinkt()
    altar:collider(false)
    go(function()
        audio:play("eis_knirscht", { pos = altar.pos, vol = 0.9 })
        for i = 1, 14 do
            go(function()
                wait(i * 0.12)
                S.schnee_stoss(v3(rand(-1, 1), 0, rand(-1, 1)), 12, 0.5)
            end)
        end
        tween(1.9, function(q) altar.pos = v3(0, -0.02 - 1.34 * q, 0) end)
    end)
end

-- Die große Szene: Klinge aus dem Stein, Bann bricht, danach beginnt der Kampf
function M.ziehen()
    G.mode, G.prompt = "szene", nil
    story.finish("schwert")
    held.vel = v3()
    held:look(nil)
    -- weich an die richtige Stelle treten
    local p0, y0 = held.pos, held.yaw
    held.solid = false
    tween(0.5, function(q) held:teleport(v3(lerp(p0.x, 0, q), p0.y, lerp(p0.z, 0.80, q)), y0 + wrap(0 - y0) * q) end)
    play_music(nil, 0, 3)
    story.hook("greifen", function() held:play("ziehen", { fade = 0.35, hold = true }) end)
    story.hook("bricht", function()
        S.runen(3, 1.6)
        altar_versinkt()
        S.env_to({ sky = 0.6, fog = 0.014, aurora = 2.6 }, 4)
    end)
    story.hook("wacht_auf", function()
        play_music("musik_erwachen", 0.8, 0.5)
        boss:play("erwachen", { fade = 0.4 })
        held:base("kampf")
        held:stop(0.4)
        held:look(boss)
        held:teleport(v3(0, held.pos.y, 3.4), 0)
    end)
    story.play("erwachen")
    -- Nach dem Überspringen muss alles am richtigen Platz sein
    if not G.armed then M.bewaffnen() end
    M.eis_weg()
    M.altar_unten()
    boss:base("stand")
    boss:stop(0.3)
    boss.glow, bann.glow = 0.7, 3
    held:base("kampf")
    held:stop(0.2)
    held:look(boss)
    held:teleport(v3(0, held.pos.y, 3.4), 0)
    camera.yaw, camera.pitch, camera.smooth = 0, 10, nil
    camera.take_over(1.0)
    kampf.beginnt()
end

on("anim", function(ev)
    if ev.who == held then
        if ev.name == "greifen" then
            schwert.glow = 1.2
            audio:play("ziehen", { vol = 0.9 })
            -- Bis die Klinge frei ist, folgt sie den Händen aus dem Stein
            local p0, h0 = schwert.pos, held:bone("hand_r")
            go(function()
                while not G.armed do
                    schwert.pos = p0 + (held:bone("hand_r") - h0)
                    wait(0)
                end
            end)
        elseif ev.name == "brechen" then
            M.bewaffnen()
            cam:shake(0.35)
            fx:burst({
                kind = "sparks",
                pos = v3(0, 1.2, 0),
                count = 70,
                vel = UP * 1.6,
                spread = 1.6,
                size = 0.004,
                life = 0.8,
                gravity = 5,
                color = { 0.8, 2.4, 6, 1 },
            })
        end
    elseif ev.who == boss then
        if ev.name == "augen" then
            S.glow_to(boss, 0.7, 0.8)
            audio:play("boss_atem", { pos = boss.pos, vol = 1 })
        elseif ev.name == "eisbruch" then
            eis_bricht()
        elseif ev.name == "aufstampfen" then
            audio:play("stampfer", { pos = boss.pos })
            cam:shake(0.7)
            S.schnee_stoss(boss.pos, 70, 1.0)
        elseif ev.name == "schrei" then
            audio:play("bruellen", { pos = boss.pos, vol = 1 })
            cam:shake(1.0)
            waechter.schrei(boss)
        end
    end
end)

return M
