-- Der Ablauf, Zeichen der großen Bewegungen: Klang, Beben und Wirkungen zu Oruns Gesten in den Zwischenszenen.
local M = require("ablauf/stand")
local W = require("wirkung")
local G = {}

function G.augen(b, p)
    W.klang("orun_atem", p)
    W.licht(b.e:bone("head") + dir_of(b.e.yaw) * 1.1 - UP * 0.4, { 0.4, 1, 0.7 }, 5, 2.0, 6)
end

function G.schritt(b, p)
    W.klang("orun_schritt", p)
    W.beben(0.35, p)
    W.staub(p, 10, 0.3, 2)
end

function G.stampfen(b, p)
    local s = b:spitze()
    W.klang("glefe_schlag", s, { range = 100 })
    W.beben(0.9, s)
    W.ring(s, 0.4, 7, 0.8, { 1.6, 2.6, 2.1, 0.6 }, 0.7)
    W.staub(s, 26, 0.36, 3.4)
    W.steine(s, 12, 4)
end

function G.zuck(b, p)
    W.knistern(b.e:bone("hand_l"), b.e:bone("chest"), 1.6)
    W.licht(p + UP * 1.5, { 0.5, 1, 0.8 }, 90, 0.2, 14)
    W.klang("blitz_ladung", p)
end

G.zucken = G.zuck

function G.klaue(b, p)
    b.krallt = true
    b:gestalt(true)
    W.klang("maske_bricht", p)
    W.blitz(p + dir_of(b.e.yaw + 90) * 1.1, 0.7)
end

-- Rauch und Funken, solange er schwebt
local function aufsteigen(p)
    local t = 0
    while t < 1.9 do
        t += time.dt
        W.rauch(p + UP * rand(0.4, 2.6), 3)
        if rand() < time.dt * 9 then
            local r = dir_of(rand(0, 360))
            W.knistern(p + UP * rand(0.5, 3), p + r * rand(1.5, 3.5), 2.4)
        end
        W.beben(0.08)
        wait(0)
    end
end

function G.steigen(b, p)
    W.klang("erhebt_sich", p, { range = 120 })
    b.brennt = true
    b.krallt = false
    go(aufsteigen, p)
end

function G.aufschlag(b, p)
    local s = b:spitze()
    W.einschlag(s, 1.8, true)
    W.klang("glefe_schlag", s, { pitch = 0.8, range = 110 })
    W.blitz(s, 1.2)
    W.ring(s, 0.5, 14, 0.9, { 3, 11, 7, 1 }, 1.6)
end

function G.schrei(b, p)
    W.klang("orun_bruellen", p, { range = 140 })
    W.beben(1.3)
    W.glut(p + UP * 2.6, 120, 7)
    W.blitzweiss = 0.3
end

function G.knie(b, p)
    W.klang("orun_schritt", p, { pitch = 0.7 })
    W.beben(0.7, p)
    W.staub(p, 24, 0.36, 2.8)
end

return function()
    local b = M.b
    on("anim", function(ev)
        if ev.who ~= b.e or b.zustand ~= "szene" then return end
        local f = G[ev.name]
        if f then f(b, b.e.pos) end
    end)
end
