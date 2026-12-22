-- Die Höhle, Blick: wer läuft und die Kamera in Ruhe lässt, dem dreht sie sich in die Richtung des Wegs.
local P = require("hoehle/stand")
local K = require("kamera")
local ruhig = 0

return function(r)
    local h, s = P.h, P.s
    if math.abs(input.look_x) + math.abs(input.look_y) > 0.05 then
        ruhig = 0
    else
        ruhig += r
    end
    if ruhig > 0.8 and h.wohin then
        local d = wrap(yaw_to(h.e.pos, s:ort(math.min(s.s + 2.8, s.L[#s.L]))) - K.yaw)
        if math.abs(d) < 100 then
            K.yaw += d * (1 - math.exp(-2.2 * clamp(ruhig - 0.8, 0, 1) * r))
        end
    end
end
