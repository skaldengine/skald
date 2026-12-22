-- Winterwacht, Schnee und Klang am Boden: Schritte und der Aufschlag des schweren Hiebs.
local G = require("winterwacht/stand")
local waechter = require("waechter")
local held, boss = G.held, G.boss
local S = require("winterwacht/stimmung")

on("clip:aufschlag", function(ev)
    if ev.f ~= G.F then
        waechter.aufschlag()
        return
    end
    local _, tip = held:blade()
    S.schnee_stoss(v3(tip.x, world:ground(tip.x, tip.z), tip.z), 26, 0.7)
    fx:burst({
        kind = "funke",
        pos = tip,
        count = 40,
        vel = UP * 2,
        spread = 3,
        size = 0.008,
        life = 0.5,
        gravity = 9,
        color = { 9, 4, 1, 1 },
    })
    audio:play("klirren", { pos = tip, vol = 0.6 })
end)

on("step", function(ev)
    if ev.who == boss then
        audio:play("boss_schritt", { pos = ev.pos, vol = 0.9, pitch = rand(0.9, 1.1) })
        cam:shake(0.10 * clamp(1.6 - dist(ev.pos, held.pos) / 9, 0, 1))
        S.schnee_stoss(ev.pos, 9, 0.45)
    else
        audio:play("schritt", { pos = ev.pos, vol = 0.30 + 0.2 * (ev.force or 0.5), pitch = rand(0.92, 1.08) })
        fx:burst({
            kind = "staub",
            pos = ev.pos + UP * 0.04,
            count = 3,
            vel = UP * 0.4,
            spread = 0.35,
            size = 0.04,
            grow = 3,
            life = 0.6,
            color = { 0.85, 0.92, 1, 0.22 },
        })
    end
end)
