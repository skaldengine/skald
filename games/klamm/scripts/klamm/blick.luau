-- Die Klamm, Blick: wer läuft und die Kamera in Ruhe lässt, dem dreht sie sich langsam in die Richtung des Wegs.
local P = require("klamm/stand")
local K = require("kamera")
local ruhig = 0

return function(r)
    local h, s = P.h, P.s
    if math.abs(input.look_x) + math.abs(input.look_y) > 0.05 then
        ruhig = 0
    else
        ruhig += r
    end
    if ruhig < 0.9 or not h.wohin then return end
    local w = yaw_to(h.e.pos, s:ort(math.min(s.s + lerp(6, 2.6, P.innen), s.L[#s.L])))
    local d = wrap(w - K.yaw)
    if math.abs(d) < 100 then
        K.yaw += d * (1 - math.exp(-lerp(0.7, 2.4, P.innen) * clamp(ruhig - 0.9, 0, 1) * r))
    end
end
