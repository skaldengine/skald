-- Ein Markt: Runden in beide Richtungen, ein Weg hin und zurück, Halte mit Blick und Gruß, Kinder und ein Riese.
local crowd = require("skald/crowd")
local M = { leute = {}, enden = 0 }
_G.markt = M -- der Bot zählt mit

local FARBEN = { "menge_rot", "menge_ocker", "menge_blau", "ki_gruen", "ki_braun" }
local brunnen, schmiede = world:find("well"), world:find("smithy")

local function person(name, gross, weg)
    local farbe, schal = FARBEN[#M.leute % #FARBEN + 1], FARBEN[(#M.leute + 2) % #FARBEN + 1]
    local e = world:spawn({
        name = name,
        character = "ki_leute",
        pos = weg.punkte[1],
        scale = gross,
        paint = { ki_w_cloak = farbe, ki_w_scarf = schal, ki_w_fur = "ki_pelz" },
    })
    local w = crowd.walk(e, weg)
    table.insert(M.leute, { e = e, w = w, gross = gross, strecke = 0, letzter = e.pos, steht = 0 })
    return e
end

-- Rund um den Brunnen, ein wenig verbeult
local function runde(r)
    local p = {}
    for i = 0, 7 do
        local a = i * 45
        table.insert(p, dir_of(a) * (r + 0.7 * math.sin(i * 2.4)) + UP * 0.14)
    end
    return p
end

function start()
    local aussen, innen = runde(6.4), runde(3.4)
    -- Halt 3 grüßt den Brunnen, Halt 6 steht nur
    local halt = { [3] = { secs = 3.2, clip = "winken", blick = brunnen }, [6] = { secs = 2 } }
    for i = 0, 5 do
        local gross = ({ 1.0, 0.94, 0.62, 1.05, 0.70, 0.98 })[i + 1]
        local weg = { punkte = aussen, ring = true, start = i / 6, speed = 1.0 + 0.09 * (i % 4) }
        weg.halt = if i % 2 == 0 then halt else nil
        person("round" .. i, gross, weg)
    end
    for i = 0, 3 do
        local weg = { punkte = aussen, ring = true, dir = -1, start = (i + 0.4) / 4, speed = 1.25 }
        person("against" .. i, 0.92 + 0.05 * i, weg)
    end
    for i = 0, 3 do
        person("inner" .. i, 0.96, { punkte = innen, ring = true, start = i / 4, speed = 0.9, side = 0 })
    end
    -- Vom Wirtshaus zur Schmiede und zurück
    local gasse = { v3(-10.6, 0, 2.4), v3(-7.6, 0.14, -1.5), v3(-6.6, 0.14, -6.2), v3(-4.2, 0, -10.6) }
    for i = 0, 2 do
        person("lane" .. i, 1.0, {
            punkte = gasse,
            start = i * 0.4,
            speed = 1.4,
            halt = { [4] = { secs = 2.5, clip = "reden", blick = schmiede } },
            ende = function() M.enden += 1 end,
        })
    end
    -- Auf den Bohlen hin und her: y sagt, dass sie oben beginnen
    for i = 0, 1 do
        local bohlen = { v3(16.5, 0.42, -6.2), v3(16.7, 0.42, -1.5), v3(16.5, 0.42, 3.2) }
        person("planks" .. i, if i == 0 then 1.22 else 0.66, { punkte = bohlen, start = 0.2 + 0.6 * i, speed = 0.9 })
    end
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
end

local t = 0
function tick(dt)
    crowd.update(dt)
    for _, p in M.leute do
        p.strecke += dist(p.e.pos, p.letzter)
        p.letzter = p.e.pos
        p.steht = if p.w.wait > 0 then p.steht + dt else p.steht
    end
    -- Die Kamera zieht langsam um den Platz, use hält sie an
    if input:pressed("use") then M.still = not M.still end
    if not M.still then t += dt end
    local a = 30 + t * 3
    cam.pos = dir_of(a + 180) * -13.5 + UP * 2.5
    cam.target = UP * 0.9
end
