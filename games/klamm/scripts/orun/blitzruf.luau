-- Orun, Blitzruf: Zeichen am Boden, dann schlägt der Blitz ein.
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local mag, norm = vector.magnitude, vector.normalize
local ANG = O.ANG
local boden, tat = O.boden, O.tat
local B = {}

-- Zeichen am Boden, dann schlägt der Blitz ein. Er zielt abwechselnd auf den Helden und vor ihn
function B:blitzruf()
    local a = ANG.blitzruf
    local n = a.zahl + (if self.stufe >= 3 then 1 else 0)
    for i = 1, n do
        local h = self.h.e
        local p = h.pos
            + (if i % 2 == 0 then flat(h.vel) * 0.62 else v3())
            + (if i == n then v3() else dir_of(rand(0, 360)) * rand(0, 0.8))
        if mag(flat(p)) > 17 then p = norm(flat(p)) * 17 end
        p = boden(p)
        W.warnkreis(p, a.radius, a.warnung)
        W.klang("blitz_ladung", p, { vol = 0.6 })
        kern.merke("blitzruf", "schlag")
        kern.gefahr(a.warnung, function(x, v) return dist(x, p) < a.radius + 0.4 end, function(x) return x - p end)
        self:neben(function()
            wait(a.warnung)
            W.blitz(p, 1)
            kern.flaeche(self.f, { ort = p, radius = a.radius, act = tat("blitzruf"), hoehe = 3 })
        end)
        wait(a.abstand)
    end
end

return B
