-- Die Höhle, Klang des Orts: Halle, Fälle, Feuer. Raum, Zug und Tropfen in gang/klang.luau.
local P = require("hoehle/stand")
local ablauf, ort = require("ablauf"), require("hoehle_licht")
local gang = require("gang/stand")

local function klaenge()
    local p = P.h.e.pos
    local tief = clamp((44 - p.z) / 22, 0, 1)
    local laut = if ablauf.phase == "kampf" then 0.45 else 1
    gang.leise = laut
    audio:loop("faelle", "fall_fern", 0.55 * tief * laut, 1, { pos = v3(-20, 6, -22), range = 80 })
    audio:loop("feuer_l", "feuerschale", 0.5 * tief * laut, 0.5, { pos = v3(-7.9, 1.6, 17.7), range = 22 })
    audio:loop("feuer_r", "feuerschale", 0.5 * tief * laut, 0.5, { pos = v3(7.9, 1.6, 17.7), range = 22 })
    audio:loop("jade", "jadefeuer", 0.5 * ort.jade_k, 0.6)
end

return klaenge
