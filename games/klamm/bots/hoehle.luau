-- scene: hoehle
-- time: 1500
-- Geht durch den Stollen, sieht den Tempel erwachen und kämpft, bis Orun ruht.
local spieler = require("spieler")
local t, letzte, stand = 0, 0, 0
local kampf = spieler.neu {
    schaut = true,
    geschick = 0.93,
    saat = 1,
    versuche = 6,
    fertig = function(s, sieg)
        if sieg then
            pass(string.format("Durch den Stollen und nach %d Toden gesiegt, %.0f s Kampf", s.tode, s.kampf_t))
        else
            fail("Nach sechs Leben nicht gesiegt")
        end
    end,
}

return function(dt)
    t += dt
    local P = hoehle()
    local h, s = P.h, P.s
    if not h or require("skald/story").active then return kampf(dt) end
    local p = h.e.pos
    if p.z < 19 then return kampf(dt) end
    if s.s > letzte + 0.5 then
        letzte, stand = s.s, 0
    elseif t > 3 and h.zustand ~= "szene" then
        stand += dt
        if stand > 8 then fail(string.format("Hängt bei %.1f m", s.s)) end
    end
    local ziel = s:ort(math.min(s.s + 2.5, s.L[#s.L]), 0)
    local w = vector.normalize(flat(ziel - p) + v3(0, 0, -0.001))
    local f = vector.normalize(flat(cam.target - cam.pos))
    return { y = w.x * f.x + w.z * f.z, x = w.x * -f.z + w.z * f.x }
end
