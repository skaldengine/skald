-- Der Gang, Licht: Kristalle schlagen wie ein Herz, das Wellenlicht vom Fall wandert über den Fels.
local G = require("gang/stand")
local L = {}
local kristalle, wellen, netz = {}, {}, nil

function L.start()
    G.puls, G.takt = G.T.puls.ruhe[1], G.T.puls.ruhe[2]
    kristalle, wellen = {}, {}
    for i, e in world:all("gangkristall") do
        kristalle[i] = { e = e, power = e.power or 0, glow = e.glow or 0 }
    end
    for i, e in world:all("wellenlicht") do
        wellen[i] = { e = e, power = e.power or 0 }
    end
    netz = world:find("wassernetz")
end

-- Zwei Schläge kurz hintereinander, dann Ruhe
function G.schlag(uhr)
    local p = uhr % 1
    return math.exp(-((p - 0.12) / 0.055) ^ 2) + 0.7 * math.exp(-((p - 0.34) / 0.07) ^ 2)
end

function L.update(dt)
    G.uhr += dt * G.takt
    local k = 1 + G.puls * (2.2 * G.schlag(G.uhr) - 0.35)
    for _, q in kristalle do
        q.e.glow, q.e.power = q.glow * k, q.power * k
    end
    local t = time.now
    if netz and G.s < 40 then netz:rotate(t * 6, 20 * math.sin(t * 0.31), t * 3.1) end
    for _, q in wellen do
        q.e.power = q.power * (1 + 0.16 * math.sin(t * 2.3) + 0.12 * math.sin(t * 3.7 + 1))
    end
end

return L
