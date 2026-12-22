-- Der Gang, Klang: der Fall bleibt zurück, der Raum wird groß, der Berg atmet. Dieselben Schleifen in beiden Szenen, so
-- laufen sie über die Naht hinweg weiter.
local G = require("gang/stand")
local FALL = v3(-4.6, 2.5, 126.2) -- in den Achsen der Höhle
local tropfen = 1

return function(dt)
    local s = G.s
    local innen = clamp(s / 4, 0, 1)
    if innen <= 0 and G.szene == "klamm" then return end
    local v = G.T.mass.versatz
    local ort = if G.szene == "klamm" then FALL - v3(v[1], v[2], v[3]) else FALL
    -- Hinter jeder Biegung dumpfer: laut am Mund, nach vierzig Metern nur noch ein Rauschen im Fels
    local fall = lerp(0.95, 0.5, innen) * math.exp(-math.max(s - 5, 0) / 17)
    audio:loop("fall_links", "fall", fall, 0.3, { pos = ort, range = 58 })
    local halle = clamp((s - 104) / 22, 0, 1)
    local laut = G.leise or 1
    -- Der Zug schwillt an und ab wie ein Atem
    local atem = 0.5 + 0.5 * math.sin(time.now * 0.62)
    audio:loop("raum", "hoehle_raum", lerp(0.55, 0.7, halle) * innen * laut, 0.8)
    local zug = (0.20 + 0.20 * atem * clamp((s - 6) / 14, 0, 1)) * lerp(1, 0.6, halle)
    audio:loop("zug", "hoehle_wind", zug * innen * laut, 0.8)
    tropfen -= dt
    if tropfen < 0 and innen > 0.5 then
        tropfen = rand(0.7, 2.6)
        audio:play("hoehle_tropfen", {
            pos = G.weg.e.pos + dir_of(rand(0, 360)) * rand(3, 10) + UP * 1.5,
            vol = rand(0.25, 0.6) * laut,
            pitch = rand(0.85, 1.1),
            range = 28,
        })
    end
end
