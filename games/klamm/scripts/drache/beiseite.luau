-- Drache, Platz machen: Orun weicht im Rauch an den Rand aus, neben den Drachen.
local kern, W = require("kern"), require("wirkung")

-- b = Orun, w = Richtung des Drachen von der Mitte aus, seite = 1 | -1
return function(b, w, seite)
    local p = kern.mitte + dir_of(w + 27 * seite) * 15.6
    p = v3(p.x, world:ground(p.x, p.z), p.z)
    local e = b.e
    W.rauch(e.pos + UP * 2.2, 40)
    W.klang("jadefeuer_stoss", e.pos, { range = 80 })
    e:teleport(p, yaw_to(p, b.h.e.pos))
    W.rauch(p + UP * 2.2, 40)
end
