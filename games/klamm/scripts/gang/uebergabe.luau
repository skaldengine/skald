-- Der Gang, Übergabe an der Naht: der Held kommt mit Waffe und Haltung herüber, hier geht mit, was in Skripten steht.
local G = require("gang/stand")
local K = require("kamera")
local U = {}
local T = G.T
local HELD = { "ausdauer", "fokus", "flaschen", "warte" }
local KAMERA = { "yaw", "pitch", "ab", "jetzt", "fov_ist", "weite_ist", "seite", "abstand" }
local bestellt

local function nimm(aus, namen)
    local r = {}
    for _, n in namen do
        r[n] = aus[n]
    end
    return r
end

local function gib(an, werte)
    for n, v in werte do
        an[n] = v
    end
end

function U.hinueber(h)
    if G.s > T.laden and not bestellt then
        bestellt = true
        world:prepare("hoehle")
    end
    if G.s < T.mass.naht or G.s < T.spaet and (h.zustand ~= "frei" or K.gelenkt()) then return false end
    local v, g = T.mass.versatz, K.glatt
    store.klamm = { ort = "hoehle", tor = store.klamm and store.klamm.tor }
    world:load("hoehle", {
        shift = v3(v[1], v[2], v[3]),
        carry = { "held" },
        data = {
            held = nimm(h, HELD),
            leben = h.f.leben,
            kamera = nimm(K, KAMERA),
            glatt = if g then { g.x + v[1], g.y + v[2], g.z + v[3] } else nil,
            uhr = G.uhr,
        },
    })
    return true
end

-- world.arrival ist da, der Held steht schon an seinem Platz
function U.ankommen(h)
    local a = world.arrival
    gib(h, a.held or {})
    h.f.leben, h.f.gezeigt = a.leben or h.f.leben, a.leben or h.f.gezeigt
    gib(K, a.kamera or {})
    if a.glatt then K.glatt = v3(a.glatt[1], a.glatt[2], a.glatt[3]) end
    G.uhr = a.uhr or 0
end

return U
