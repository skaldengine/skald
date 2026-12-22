-- Für bots/: geht der Weg durch den Berg ohne Blende, Sprung und Schnitt?
--   local pruefung = require("gang/pruefung")
--   store.weg = pruefung.merke(h, t)      jeden Tick in der Klamm, h = Held, t = Sekunden seit dem Start
--   return pruefung.innen(a, dt)          jeden Tick in der Höhle: geht weiter und besteht, wenn der Tempel erwacht ist
local M = {}
local G = require("gang/stand")
local war, letzte, stand, seit = nil, 0, 0, 0
local AB = -10 -- ab hier zählt es, Meter vor dem Mund

local function liste(v) return { v.x, v.y, v.z } end

-- So weit darf in einem Bild die Kamera springen
local function sprung(alt, jetzt, was, grenze)
    local d = dist(alt, jetzt)
    if d > grenze then
        fail(string.format("%s springt %.2f m von %s nach %s", was, d, tostring(alt), tostring(jetzt)))
    end
end

local function hell()
    if world.fade < 0.999 then fail("Blende " .. world.fade) end
end

function M.merke(h, t)
    if G.s > AB then
        hell()
        if war then sprung(war, cam.pos, "Die Kamera", 1) end
        war = cam.pos
    end
    return {
        t = t,
        ort = liste(h.e.pos),
        kamera = liste(cam.pos),
        yaw = h.e.yaw,
        ausdauer = h.ausdauer,
        leben = h.f.leben,
        exposure = world.env.exposure,
    }
end

-- Der erste Tick drüben gegen den letzten hier
local function vergleiche(h, w)
    local v = vector.create(unpack(data("werte/gang").mass.versatz))
    sprung(vector.create(unpack(w.ort)) + v, h.e.pos, "Der Held", 0.3)
    sprung(vector.create(unpack(w.kamera)) + v, cam.pos, "Die Kamera", 0.3)
    if math.abs(wrap(w.yaw - h.e.yaw)) > 12 then fail("Der Held dreht sich beim Wechsel") end
    if math.abs(w.ausdauer - h.ausdauer) > 3 then fail("Ausdauer " .. w.ausdauer .. " → " .. h.ausdauer) end
    if w.leben ~= h.f.leben then fail("Leben " .. w.leben .. " → " .. h.f.leben) end
    if math.abs(w.exposure - world.env.exposure) > 0.02 then fail("Die Helligkeit springt") end
end

function M.innen(a, dt)
    local P, w = hoehle(), store.weg
    local h, s = P.h, P.s
    if not h or not w then return a end
    if not war then vergleiche(h, w) else sprung(war, cam.pos, "Die Kamera", 1) end
    hell()
    war = cam.pos
    seit += dt
    local film = require("skald/story").active
    if P.gesehen and not film and h.zustand ~= "szene" and h.e.pos.z < 25 then
        pass(string.format("Durch Klamm und Berg in den Tempel in %.0f s", w.t + seit))
    end
    if film then return a end
    if s.s > letzte + 0.5 then letzte, stand = s.s, 0 else stand += dt end
    if stand > 8 then fail(string.format("Hängt im Gang bei %.1f m", s.s)) end
    local ziel = s:ort(math.min(s.s + 2.5, s.L[#s.L]), 0)
    local r = vector.normalize(flat(ziel - h.e.pos) + v3(0, 0, -0.001))
    local f = vector.normalize(flat(cam.target - cam.pos))
    a.y, a.x = r.x * f.x + r.z * f.z, r.x * -f.z + r.z * f.x
    return a
end

return M
