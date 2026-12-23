-- scene: klamm
-- time: 150
-- Geht erst am Lager der Wölfe vorbei: sie knurren, lassen ihn aber ziehen. Dann kehrt er um, tritt ihnen zu nahe und
-- besteht den Kampf mit mäßigem Geschick. Schlägt fehl, wenn sie grundlos angreifen, ihn töten oder er hängen bleibt.
local kern = require("kern")
local t, teil, stand, letzte, taste, kampf = 0, "titel", 0, 0, 0, 0
local gesehen = {}
store.klamm = nil

return function(dt)
    t += dt
    taste -= dt
    local a = { x = 0, y = 0 }
    if teil == "titel" then
        if t > 1 then
            hin(54)
            teil = "vorbei"
        end
        return a
    end
    local P = spiel()
    local h, s, R = P.h, P.s, P.rudel
    local e = h.e
    local function geh(ziel)
        local w = flat(ziel - e.pos)
        if vector.magnitude(w) < 0.05 then return end
        w = vector.normalize(w)
        local f = vector.normalize(flat(cam.target - cam.pos))
        a.y, a.x = w.x * f.x + w.z * f.z, w.x * -f.z + w.z * f.x
    end
    if h.f:tot() then fail("Der Held fällt nach " .. math.floor(kampf) .. " s Kampf") end
    if teil == "vorbei" then
        if R.kampf then fail(string.format("Sie greifen ihn auf dem Weg an, bei %.1f m", s.s)) end
        geh(s:ort(s.s + 3))
        if s.s > letzte + 0.3 then letzte, stand = s.s, 0 else stand += dt end
        if stand > 5 then fail(string.format("Hängt bei %.1f m", s.s)) end
        if s.s > 86 then teil = "heran" end
        return a
    end
    if teil == "heran" then
        geh(if s.s > 73 then s:ort(s.s - 3) else v3(-7.8, 0, 6.3))
        stand += dt
        if stand > 25 then fail("Kommt nicht ans Lager heran") end
        if R.kampf then teil = "kampf" end
        return a
    end
    kampf += dt
    if R.gewonnen then
        local b = "%.0f s Kampf, %d Wölfe erlegt, %d Bisse, noch %.0f Leben"
        pass(string.format(b, kampf, R.gefallen, R.bisse, h.f.leben))
        return a
    end
    if kampf > 80 then
        local b = string.format("Der Kampf endet nicht. Held %.0f Leben bei %.1f, %.1f:", h.f.leben, e.pos.x, e.pos.z)
        for _, w in R.all do
            local p = w.e.pos
            b ..= string.format(" [%s %.0f Leben %.1f, %.1f]", w.does, w.f.hp, p.x, p.z)
        end
        fail(b)
    end
    -- Ein Biss kommt: meistens ausweichen, manchmal zu spät
    for _, w in R.all do
        local c = w.e.clip
        if w.f:dead() or (c ~= "bite" and c ~= "lunge") or dist(w.e.pos, e.pos) > 4.2 then
            gesehen[w.nr] = nil
        elseif not gesehen[w.nr] then
            gesehen[w.nr] = if rand() < 0.65 then "weicht" else "schläft"
        elseif gesehen[w.nr] == "weicht" and w.e.clip_time > (if c == "bite" then 0.03 else 0.2) then
            gesehen[w.nr] = "fertig"
            local q = flat(w.e.pos - e.pos)
            geh(e.pos + v3(-q.z, 0, q.x))
            a.dodge = true
            return a
        end
    end
    local ziel = R.ziel()
    if ziel then
        geh(ziel.e.pos)
        if dist(ziel.e.pos, e.pos) < 2.5 and taste < 0 then
            a.attack = true
            taste = 0.24
        end
    elseif s.s > 78 or s.s < 64 then
        geh(s:ort(71))
    end
    return a
end
