-- Weltenflug, Wege durch Dorf und Tempel: Punkte am Boden, { x, z } je Punkt.
local W = {}

local function P(t)
    local o = {}
    for i, p in t do
        o[i] = v3(p[1], 0, p[2])
    end
    return o
end

W.STRASSE = P({
    { 60, 104 },
    { 57, 78 },
    { 48, 58.5 },
    { 41, 55 },
    { 31.7, 55 },
    { 22, 55 },
    { 12, 50 },
    { 3, 39 },
    { -3, 24 },
    { -3.5, 14 },
    { -0.5, 7 },
    { -2, -6 },
    { -2, -16 },
    { 3, -40 },
    { 3, -62 },
    { 0.5, -74 },
})
W.GASSE = P({ { -1.5, 3 }, { -8.6, 11.6 }, { -14, 10.6 }, { -22, 8.6 }, { -31, 11 }, { -39, 19 } })
W.STEG = P({ { -3, 14.5 }, { 0, 6 }, { 4.6, -2 }, { 11, -3 }, { 15.5, -4 } })
W.HOF = P({ { -3, -4 }, { -8, -8 }, { -8, -14 }, { -3.5, -17 } })
W.RUND = P({ { -4, 1.6 }, { -9.2, 5.4 }, { -9.0, 11.8 }, { -3.6, 14.6 }, { 0.9, 10.8 }, { 0.6, 4.6 } })
-- Rechts bricht der Tempelboden über dem Fluss ab, dort trägt er niemanden: Die Runde bleibt links davon
W.TEMPEL = P({
    { 3.8, -100 },
    { 2.8, -94.2 },
    { -1.2, -91.6 },
    { -6, -93.4 },
    { -8.8, -100 },
    { -6.6, -105 },
    { -3.2, -104.4 },
    { 2.6, -103.8 },
})

return W
