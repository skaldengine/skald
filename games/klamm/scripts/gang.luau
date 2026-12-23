-- Der Gang zwischen Schlucht und Tempel. In der Mitte wechselt die Szene, ohne dass man es sieht: beide haben dort
-- denselben Fels, dasselbe Licht und dieselbe Luft. Werte in werte/gang.toml, Teile in gang/.
--   local gang = require("gang")
--   gang.start(strecke, "klamm" | "hoehle")   einmal in start()
--   gang.update(dt)                           jeden Tick, nach dem Lenken
--   gang.s                                    Meter des Helden ab dem Mund, davor negativ
--   gang.frei.fog = 0.01                      was außerhalb der Naht gelten soll, wird dorthin übergeblendet
--   gang.hinueber(held)                       in der Klamm: wechselt an der Naht. Wahr, wenn es so weit ist
--   gang.ankommen(held)                       in der Höhle: übernimmt, was von drüben kam
local G = require("gang/stand")
local licht, klang, tropfen = require("gang/licht"), require("gang/klang"), require("gang/tropfen")
local K = require("kamera")
local T = G.T

local function mische(a, b, k)
    if type(a) ~= "table" then return a + (b - a) * k end
    local r = {}
    for i, v in a do
        r[i] = v + (b[i] - v) * k
    end
    return r
end

local function stufe(m, r) return smooth(clamp((m - r[1]) / (r[2] - r[1]), 0, 1)) end

-- Meter ab dem Mund eines Punkts neben dem Helden
function G.meter(p)
    local r = G.weg:richtung(G.weg.s)
    return G.s + vector.dot(flat(p - G.weg.e.pos), r)
end

-- Licht und Luft dieser Stelle
local function luft()
    local k = if G.szene == "klamm" then stufe(G.s, T.tag) else 1 - stufe(G.s, T.halle)
    if k == 0 and G.k == 0 then return end
    G.k = k
    for n, v in T.naht do
        if n ~= "exposure" then world.env[n] = mische(G.frei[n], v, k) end
    end
end

-- Farben und Augen dieses Orts, moods/<name>.toml. Auch über die Naht hinweg weich
local function stimmung()
    local draussen = G.szene == "klamm" and G.meter(cam.pos) < T.hell[1]
    local tempel = G.szene == "hoehle" and G.weg.e.pos.z < T.offen
    local n = if draussen then "schlucht" elseif tempel then "tempel" else "stollen"
    if n ~= G.ort then world:mood(n, if world.mood_name == "" then 0 else T.wechsel) end
    G.ort = n
end

local function zwischen(p) return G.weg:innen(p, -0.1) end

function G.start(weg, szene)
    G.weg, G.szene, G.k = weg, szene, 1
    for n in T.naht do
        G.frei[n] = world.env[n]
    end
    licht.start()
    -- Schon beim Titel: gut 700 Netze und Texturen kommen neben dem Spiel her, eins je Bild.
    -- Das dauert eine halbe Minute
    if szene == "klamm" then world:prepare("hoehle") end
    G.update(0)
end

function G.update(dt)
    G.s = G.weg.s - T.mass[G.szene]
    K.innen = if G.s > 4 and (G.szene == "klamm" or G.weg.e.pos.z > T.offen) then zwischen else nil
    luft()
    -- Die Augen gewöhnen sich, sobald die Kamera durch das Wasser ist
    if G.szene == "klamm" then
        local k = clamp((G.meter(cam.pos) - T.hell[1]) / (T.hell[2] - T.hell[1]), 0, 1)
        world.env.exposure = lerp(G.frei.exposure, T.naht.exposure, k)
    else
        world.env.exposure = mische(G.frei.exposure, T.naht.exposure, G.k)
    end
    stimmung()
    licht.update(dt)
    klang(dt)
    tropfen(dt)
end

local uebergabe = require("gang/uebergabe")
G.hinueber, G.ankommen = uebergabe.hinueber, uebergabe.ankommen

return G
