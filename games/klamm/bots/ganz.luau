-- scene: klamm
-- time: 1800
-- Das ganze Spiel: Titel, Klamm, Wasserfall, Stollen, Tempel, Orun, bis der Abspann wieder beim Titel ankommt.
local spieler = require("spieler")
-- Mit jeder Szene beginnt der Bot von vorn, was er sich merken muss, steht in store
local letzte, stand, orte = 0, 0, {}
local t = store.pruefzeit or 0
local kampf = spieler.neu {
    schaut = true,
    geschick = 0.9,
    saat = 3,
    versuche = 8,
    fertig = function(s, sieg)
        if sieg then
            store.gesiegt_bot = true
        else
            fail("Nach acht Leben nicht gesiegt")
        end
    end,
}

local function gehe(h, ziel, a)
    local w = vector.normalize(flat(ziel - h.e.pos) + v3(0, 0, -0.001))
    local f = vector.normalize(flat(cam.target - cam.pos))
    a.y = w.x * f.x + w.z * f.z
    a.x = w.x * -f.z + w.z * f.x
    return a
end

return function(dt)
    t += dt
    store.pruefzeit = t
    local gesiegt = store.gesiegt_bot
    local a = { x = 0, y = 0 }
    local oben = spiel ~= nil and spiel() or nil
    local unten = hoehle ~= nil and hoehle() or nil
    local P = oben or unten
    if not P or not P.s or not P.h then return a end
    if oben and P.phase == "titel" then
        if gesiegt then pass(string.format("Vom Titel bis zum Titel in %.0f s", t)) end
        a.use = P.t > 3 and t % 1 < 0.1
        return a
    end
    if gesiegt then return a end
    if oben and P.phase ~= "spiel" then return a end
    if unten and (require("skald/story").active or P.h.e.pos.z < 19) then return kampf(dt) end
    local s, h = P.s, P.h
    if orte.s ~= s then
        orte.s = s
        letzte, stand = 0, 0
    end
    if s.s > letzte + 0.5 then
        letzte, stand = s.s, 0
    elseif h.zustand ~= "szene" then
        stand += dt
        if stand > 12 then fail(string.format("Hängt bei %.1f m, %s", s.s, if oben then "Klamm" else "Stollen")) end
    end
    a.sprint = oben ~= nil and s.s > 40
    return gehe(h, s:ort(math.min(s.s + 2.6, s.L[#s.L]), 0), a)
end
