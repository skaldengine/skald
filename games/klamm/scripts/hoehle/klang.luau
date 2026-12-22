-- Die Höhle, Klang des Orts: Wasser, Halle, Wind, Feuer und Tropfen.
local P = require("hoehle/stand")
local ablauf, ort = require("ablauf"), require("hoehle_licht")
local tropfen = 1

local function klaenge(dt)
    local p = P.h.e.pos
    local tief = clamp((44 - p.z) / 22, 0, 1)
    local laut = if ablauf.phase == "kampf" then 0.45 else 1
    audio:loop("vorhang", "wasserfall_innen", 0.7 * (1 - tief), 0.4, { pos = v3(-7.4, 3, 101), range = 34 })
    audio:loop("raum", "hoehle_raum", lerp(0.5, 0.7, tief) * laut, 0.8)
    audio:loop("zug", "hoehle_wind", lerp(0.35, 0.18, tief) * laut, 1)
    audio:loop("faelle", "fall_fern", 0.55 * tief * laut, 1, { pos = v3(-20, 6, -22), range = 80 })
    audio:loop("feuer_l", "feuerschale", 0.5 * tief * laut, 0.5, { pos = v3(-7.9, 1.6, 17.7), range = 22 })
    audio:loop("feuer_r", "feuerschale", 0.5 * tief * laut, 0.5, { pos = v3(7.9, 1.6, 17.7), range = 22 })
    audio:loop("jade", "jadefeuer", 0.5 * ort.jade_k, 0.6)
    tropfen -= dt
    if tropfen < 0 then
        tropfen = rand(0.7, 2.8)
        audio:play("hoehle_tropfen", {
            pos = p + dir_of(rand(0, 360)) * rand(3, 11) + UP * 1.5,
            vol = rand(0.25, 0.6) * laut,
            pitch = rand(0.85, 1.1),
            range = 30,
        })
    end
end

return klaenge
