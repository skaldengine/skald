-- Wirkung, Klang, Beben und Zeit: ein Ton am Ort, Kamera schütteln, Bild anhalten, Zeitlupe.
local W = require("wirkung/stand")
local mag = vector.magnitude

-- Fehlt eine Aufnahme, bleibt es still. o = { vol, pitch, range }
function W.klang(name, p, o)
    o = o or {}
    audio:play(name, { pos = p, vol = o.vol or 1, pitch = (o.pitch or 1) * rand(0.95, 1.05), range = o.range or 45 })
end

-- Beben mit Entfernung: starke Schläge weit weg sind nur zu spüren
function W.beben(k, p)
    if p then
        k *= clamp(1.25 - mag(p - cam.pos) / 34, 0.15, 1)
    end
    cam:shake(k)
end

function W.halt(s) time:hitstop(s) end

local lauf = nil

-- Zeitlupe in echten Sekunden, weich hinein und hinaus
function W.zeitlupe(k, dauer, aus)
    if lauf then stop(lauf) end
    lauf = go(function()
        time.scale = k
        wait_real(dauer)
        tween_real(aus or 0.35, function(q) time.scale = lerp(k, 1, q) end)
        time.scale = 1
        lauf = nil
    end)
end

function W.zeit_normal()
    if lauf then
        stop(lauf)
        lauf = nil
    end
    time.scale = 1
end

return W
