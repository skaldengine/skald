-- scene: klamm
-- time: 240
-- Geht ruhig durch die Klamm bis in den Tempel und schaut sich um, wenn am Himmel etwas geschieht. Gut für Filme:
-- skald --game klamm film --bot rundgang --to 100 -o cache/film.mp4
local K = require("kamera")
local t, letzte, stand = 0, 0, 0
-- Halt: ab diesem Meter stehen bleiben, so lange, mit Blick auf diesen Ort
local HALTE = {
    { bei = 38, dauer = 2.5, blick = v3(-4, 16, 20) },
    { bei = 68, dauer = 9, blick = v3(6, 62, -150) },
    { bei = 95, dauer = 7, blick = v3(2, 30, -60) },
}
local pruefung = require("gang/pruefung")
if not world.arrival then store.klamm, store.weg = nil, nil end

-- Kamera weich auf eine Richtung ziehen, wie eine Hand an der Maus
local function schaue(a, yaw, pitch, dt)
    local k = 1 - math.exp(-1.8 * dt)
    a.look_x = -math.clamp(wrap(yaw - K.yaw) * k, -70 * dt, 70 * dt) / K.empf
    a.look_y = math.clamp((pitch - K.pitch) * k, -40 * dt, 40 * dt) / K.empf
end

return function(dt)
    t += dt
    if not spiel then return pruefung.innen({ x = 0, y = 0 }, dt) end
    local P, a = spiel(), { x = 0, y = 0 }
    if P.phase == "titel" then
        a.use = t > 6 and t % 1 < 0.1
        return a
    end
    if P.phase ~= "spiel" then return a end
    local s, h = P.s, P.h
    store.weg = pruefung.merke(h, t)
    for _, o in HALTE do
        if s.s >= o.bei and (o.t or 0) < o.dauer then
            o.t = (o.t or 0) + dt
            local r = o.blick - (h.e.pos + UP * 1.6)
            local pitch = -math.deg(math.atan2(r.y, vector.magnitude(flat(r))))
            schaue(a, yaw_to(h.e.pos, o.blick), math.max(pitch, -26), dt)
            return a
        end
    end
    if s.s > letzte + 0.5 then letzte, stand = s.s, 0 else stand += dt end
    if stand > 14 then fail(string.format("Hängt bei %.1f m", s.s)) end
    local ziel = s:ort(math.min(s.s + 3, s.L[#s.L]), 0)
    local w = vector.normalize(flat(ziel - h.e.pos))
    local f = vector.normalize(flat(cam.target - cam.pos))
    a.y, a.x = w.x * f.x + w.z * f.z, w.x * -f.z + w.z * f.x
    a.sprint = s.s > 100 and s.s < 116
    schaue(a, yaw_to(h.e.pos, s:ort(math.min(s.s + 9, s.L[#s.L]), 0)), 5, dt)
    return a
end
