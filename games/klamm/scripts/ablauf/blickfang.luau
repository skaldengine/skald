-- Der Ablauf, Kamera in großen Augenblicken: Vollstreckung, Griff, Wende und Fall.
local M = require("ablauf/stand")
local K, A = require("kamera"), require("anzeige")

local function blickfang()
    local h, b = M.h, M.b
    on("vollstreckung", function(ev)
        go(function()
            A.sperre = true
            local e = h.e
            local s = if rand() < 0.5 then 1 else -1
            -- Dorthin, wo er beim Stich steht
            local yaw = ev.ziel.e.yaw + 180
            local r, q = dir_of(yaw), dir_of(yaw + 90) * s
            K.moment(3.05, function(t)
                -- Tief neben dem Helden, dreht sich mit dem Stich herum und fällt beim Herausreißen zurück
                local k = smooth(t / 1.5)
                local w = smooth((t - 1.75) / 0.6)
                local m = e.pos + r * 0.9 + UP * 1.55
                local p = m
                    + q * lerp(lerp(2.7, 2.6, k), 3.7, w)
                    - r * lerp(lerp(1.6, 0.4, k), 1.9, w)
                    + UP * lerp(lerp(-0.7, 0.1, k), -0.5, w)
                return p,
                    m + UP * lerp(lerp(0.15, 0.05, k), 0.1, w),
                    lerp(lerp(48, 44, k), 52, w),
                    s * lerp(0, -4, k) * (1 - w)
            end, {
                schnitt = true,
                zurueck = 0.8,
                blende = 0.5,
                hinter = function() return h.e.yaw end,
                abbruch = function() return h.zustand ~= "vollstrecken" end,
            })
            A.sperre = nil
        end)
    end)
    -- Im Griff: von der Seite, dicht an beiden, damit man die Faust und den Hängenden sieht
    on("gegriffen", function(ev)
        if ev.f ~= h.f then return end
        go(function()
            wait(0)
            local e = b.e
            local s = if rand() < 0.5 then 1 else -1
            local r, q = dir_of(e.yaw), dir_of(e.yaw + 90) * s
            K.moment(3.5, function(t)
                local k = smooth(t / 1.8)
                return e.pos + r * lerp(2.6, 3.2, k) + q * lerp(4.6, 3.8, k) + UP * lerp(1.3, 1.0, k),
                    e.pos + r * 1.1 + UP * 2.5,
                    lerp(52, 46, k),
                    s * 2 * k
            end, {
                ein = 0.35,
                zurueck = 0.6,
                hinter = function() return yaw_to(h.e.pos, e.pos) end,
                abbruch = function() return not b.hat end,
            })
        end)
    end)
    on("orun_wende", function()
        go(function()
            if h.f:tot() then return end
            local e = b.e
            local r = dir_of(yaw_to(e.pos, h.e.pos))
            local q = dir_of(yaw_to(e.pos, h.e.pos) + 90)
            h.f.unverwundbar = 3.4
            h.gesperrt = true
            K.moment(3.1, function(t)
                local k = smooth(t / 3.1)
                return e.pos + r * lerp(3.2, 4.0, k) + q * lerp(-4.0, -5.0, k) + UP * lerp(1.1, 0.6, k),
                    e.pos + UP * lerp(2.0, 2.9, smooth(t / 2)),
                    lerp(42, 52, k),
                    0
            end, {
                zurueck = 0.9,
                hinter = function() return yaw_to(h.e.pos, e.pos) end,
                abbruch = function() return h.f:tot() end,
            })
            h.gesperrt = false
        end)
    end)
    on("orun_faellt", function()
        if h.f:tot() then return end
        local e = b.e
        go(function()
            local r, q = dir_of(yaw_to(e.pos, h.e.pos)), dir_of(yaw_to(e.pos, h.e.pos) + 90)
            K.moment(1.6, function(t)
                local k = smooth(t / 1.6)
                return e.pos + r * 4.8 + q * lerp(2.6, 1.6, k) + UP * 1.1,
                    e.pos + UP * lerp(2.4, 1.8, k),
                    lerp(40, 34, k),
                    0
            end, { schnitt = true })
        end)
    end)
end

return blickfang
