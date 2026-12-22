-- scene: klamm
-- time: 240
-- Geht vom Titel durch den Wasserfall und den Berg bis in den Tempel, liest unterwegs jede Inschrift und bleibt
-- nirgends hängen. Prüft, dass der Wechsel in die Höhle ohne Blende, Sprung und Zwischenszene geschieht.
local t, letzte, stand, gelesen, war = 0, 0, 0, 0, false
local gang = require("gang/pruefung")
if not world.arrival then store.klamm, store.weg = nil, nil end

return function(dt)
    t += dt
    local a = { x = 0, y = 0 }
    if not spiel then return gang.innen(a, dt) end
    local P = spiel()
    if P.phase == "titel" then
        a.use = t > 3 and t % 1 < 0.1
        return a
    end
    if P.phase == "auffahrt" then return a end
    if P.phase == "schluss" then
        if gelesen < 3 then
            fail("Nur " .. gelesen .. " Inschriften gelesen")
        end
        return a
    end
    local s, h = P.s, P.h
    store.weg = gang.merke(h, t)
    if P.liest then
        if not war then
            war = true
            gelesen += 1
        end
        a.use = t % 1.6 < 0.05
        return a
    end
    war = false
    if s.s > letzte + 0.5 then
        letzte, stand = s.s, 0
    else
        stand += dt
        if stand > 6 then fail(string.format("Hängt bei %.1f m", s.s)) end
    end
    if h.e.pos.y < -3 or h.e.pos.y > 4 then fail("Höhe " .. h.e.pos.y .. " bei " .. s.s) end
    if P.naechste and not P.naechste.war then
        P.naechste.war = true
        a.use = true
        return a
    end
    -- Zum nächsten Stein, sonst dem Weg nach
    local ziel = s:ort(math.min(s.s + 3, s.L[#s.L]), 0)
    for _, q in P.steine do
        local p = v3(q.ort[1], 0, q.ort[2])
        if not q.war and dist(p, h.e.pos) < 4 then ziel = p end
    end
    local w = vector.normalize(flat(ziel - h.e.pos))
    local f = vector.normalize(flat(cam.target - cam.pos))
    a.y = w.x * f.x + w.z * f.z
    a.x = w.x * -f.z + w.z * f.x
    a.sprint = s.s > 60
    return a
end
