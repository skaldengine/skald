-- Die Klamm, Klang: Bach, Fälle, Wind, Vögel, Laub. Im Berg übernimmt gang/klang.luau.
local P = require("klamm/stand")
local wanderung = require("wanderung")
local O = P.O
local gang = require("gang/stand")

local function klaenge()
    local h, s = P.h, P.s
    local ort = if h and P.phase ~= "titel" then h.e.pos else cam.pos
    local innen = clamp((O.mund - ort.z) / 4, 0, 1)
    P.innen = innen
    local z = clamp(cam.pos.z, -16, 90)
    local fern = clamp((ort.z - 6) / 40, 0, 1)
    audio:loop("bach", "bach", 0.55 * (1 - 0.85 * innen), 0.3, { pos = v3(wanderung.fluss_x(z), -1, z), range = 24 })
    if gang.s <= 0 then audio:loop("fall_links", "fall", 0.95, 0.3, { pos = v3(-11.6, 3, -44.6), range = 58 }) end
    local fall = lerp(0.6, 0.12, innen) * clamp((26 - gang.s) / 20, 0, 1)
    audio:loop("fall_rechts", "fall_fern", fall, 0.4, { pos = v3(10.2, 4, -48), range = 130 })
    audio:loop("wind", "wind_klamm", 0.42 * (1 - innen) * lerp(0.75, 1, fern), 0.6)
    audio:loop("voegel", "voegel_klamm", 0.32 * (1 - innen) * fern, 1)
    if s and innen < 1 then
        local m = math.max(1, math.floor(s.s / 26 + 0.5)) * 26
        local q = s:ort(math.min(m, s.L[#s.L]), -4)
        audio:loop("laub", "blaetter", 0.35 * (1 - innen), 1.5, { pos = q + UP * 5, range = 20 })
        audio:loop("grillen", "insekten", 0.16 * (1 - innen), 1.5, { pos = q + UP * 0.4, range = 15 })
    else
        audio:loop("laub", "blaetter", 0, 1)
        audio:loop("grillen", "insekten", 0, 1)
    end
end

return klaenge
