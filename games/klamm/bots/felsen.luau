-- scene: klamm
-- time: 40
-- Steigt neben dem Weg über drei Felsen auf den Aussichtsplatz und auf der anderen Seite wieder hinab.
-- Schlägt fehl, wenn der Held durch die Felsen geht, hängen bleibt oder oben nicht steht.
local WEG = { { -4.75, 32.6 }, { -4.8, 31.1 }, { -5.05, 29.95 }, { -5.25, 28.6 }, { -4.2, 26.4 } }
local t, k, stand, oben = 0, 0, 0, 0
store.klamm = nil
return function(dt)
    t += dt
    local a = { x = 0, y = 0 }
    if k == 0 then
        if t > 1 then
            hin(43)
            k = 1
        end
        return a
    end
    local e = spiel().h.e
    local p = e.pos
    local hoch = p.y - world:ground(p.x, p.z)
    if e.grounded then oben = math.max(oben, hoch) end
    stand += dt
    if stand > 5 then fail(string.format("Hängt vor Punkt %d, %.2f m über dem Boden", k, hoch)) end
    local w = flat(v3(WEG[k][1], 0, WEG[k][2]) - p)
    if vector.magnitude(w) < 0.35 then
        k += 1
        stand = 0
        if k == 5 and hoch < 0.75 then fail(string.format("Oben nur %.2f m über dem Boden", hoch)) end
        if k > #WEG then
            if math.abs(hoch) > 0.15 then fail(string.format("Unten %.2f m über dem Boden", hoch)) end
            pass(string.format("Oben %.2f m über dem Boden", oben))
        end
        return a
    end
    w = vector.normalize(w)
    local f = vector.normalize(flat(cam.target - cam.pos))
    a.y, a.x = w.x * f.x + w.z * f.z, w.x * -f.z + w.z * f.x
    return a
end
