-- Der Ort, Kristalle: schlagen wie ein Herz.
local M = require("hoehle_licht/stand")
local K = {}
local uhr = 0

function M.puls(staerke, takt)
    M.puls_k, M.takt = staerke or 1, takt or M.takt
end

function K.update(dt)
    uhr += dt * M.takt
    -- Zwei Schläge kurz hintereinander, dann Ruhe
    local p = uhr % 1
    local schlag = math.exp(-((p - 0.12) / 0.055) ^ 2) + 0.7 * math.exp(-((p - 0.34) / 0.07) ^ 2)
    for _, tag in { "kristall", "kristall_klein", "jadelicht" } do
        for i, g in M.grund[tag] or {} do
            local ruhig = 1 + 0.08 * math.sin(time.now * 0.9 + i * 1.7)
            local k = ruhig * (1 + 1.2 * M.jade_k) * (1 + M.puls_k * (2.2 * schlag - 0.35))
            g.e.glow, g.e.power = g.glow * k, g.power * k
        end
    end
end

return K
