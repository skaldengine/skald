-- Der Ort, Feuer: Schalen löschen und entzünden, alles nach Jade und zurück färben.
local M = require("hoehle_licht/stand")

function M.dunkel()
    for _, tag in M.FEUER do
        for _, g in M.grund[tag] do
            g.an = 0
        end
    end
    M.stelle()
end

local function zuenden(g)
    local p = g.e.pos + UP * 1.5
    audio:play("jadefeuer_stoss", { pos = p, vol = 0.8, range = 45 })
    fx:burst({
        kind = "cinders",
        pos = p,
        count = 50,
        area = { 0.35, 0.1, 0.35 },
        vel = UP * 3.5,
        spread = 1.6,
        size = 0.02,
        life = 1.6,
        gravity = -0.5,
        drag = 1.2,
        color = if M.jade_k > 0.5 then { 0.6, 4, 2.2, 1 } else { 5, 2, 0.5, 1 },
    })
    fx:burst({
        kind = "flames",
        pos = p,
        count = 26,
        area = { 0.4, 0.1, 0.4 },
        vel = UP * 3,
        spread = 0.7,
        size = 0.6,
        grow = 0.6,
        life = 0.7,
        color = if M.jade_k > 0.5 then { 0.5, 3, 1.7, 0.9 } else { 4, 1.7, 0.5, 0.9 },
    })
    -- schießt hoch und beruhigt sich
    go(function()
        tween(0.18, function(k)
            g.an = 2.2 * k
            M.stelle()
        end)
        tween(0.8, function(k)
            g.an = lerp(2.2, 1, k)
            M.stelle()
        end)
    end)
end

function M.entzuenden(pause, f)
    pause = pause or 0.45
    for i = 1, 8 do
        for _, g in M.grund.feuerschale do
            if g.e.name == "feuer" .. i then
                zuenden(g)
                if f then f(i, g.e) end
            end
        end
        if i % 2 == 0 then
            wait(pause)
        else
            wait(0.09)
        end
    end
    for _, g in M.grund.thronfeuer do
        zuenden(g)
    end
    wait(0.9)
end

local function nach_jade(ziel, s)
    local von = M.jade_k
    tween(s or 1.6, function(k)
        M.jade_k = lerp(von, ziel, k)
        M.stelle()
    end)
end

function M.jade(s)
    for _, tag in M.FEUER do
        for _, g in M.grund[tag] do
            fx:burst({
                kind = "flames",
                pos = g.e.pos + UP * 1.5,
                count = 20,
                area = { 0.4, 0.1, 0.4 },
                vel = UP * 4,
                spread = 0.8,
                size = 0.7,
                grow = 0.6,
                life = 0.8,
                color = { 0.5, 3, 1.7, 0.9 },
            })
        end
    end
    nach_jade(1, s)
end

function M.warm(s) nach_jade(0, s) end

return M
