-- Lindwurm, Fels: landen, sitzen, abheben.
local flug = require("drachenflug")
local mag, norm, cross = vector.magnitude, vector.normalize, vector.cross
local sin, floor = math.sin, math.floor
local M = {}

-- Haltung auf dem Fels. ort = Mitte zwischen den Füßen, richtung = waagerechte Blickrichtung. d.ducken 0…1, d.recken
-- 0…1
function M.sitz(ort, richtung)
    local f = norm(flat(richtung))
    return function(d, t)
        d.duck = damp(d.duck or 0, d.ducken or 0, 6, time.dt)
        d.reck = damp(d.reck or 0, d.recken or 0, 3.5, time.dt)
        local du, re = d.duck, d.reck
        local at = sin(t * 1.5) * 0.05 + 0.02 * sin(t * 0.7)
        local h = ort + UP * (2.28 - 0.62 * du) - f * (0.15 + 0.35 * du)
        local s = h + f * lerp(lerp(2.55, 2.0, re), 2.95, du) + UP * (lerp(lerp(1.75, 2.35, re), 0.75, du) + at)
        local n = s + f * lerp(lerp(0.75, 1.0, re), 1.9, du) + UP * (lerp(lerp(1.75, 2.15, re), 0.75, du) + at * 1.5)
        local k = n + f * lerp(1.95, 1.8, du) + UP * (lerp(lerp(0.15, 0.55, re), 0.35, du) + at * 2)
        local q = cross(f, UP)
        local wedel = sin(t * 0.6) * 0.8
        return flug.haltung({
            k,
            n,
            s,
            h,
            h - f * 2.3 - UP * 0.35,
            h - f * 4.5 - UP * 1.15 + q * wedel * 0.3,
            h - f * 6.0 - UP * 2.9 + q * wedel,
            h - f * 6.9 - UP * 5.0 + q * wedel * 1.6,
        }, d.art.laenge, d.art.punkte)
    end
end

-- Landen. Kehrt zurück, wenn er sitzt (innerhalb von go oder einer Szene rufen). fuesse = eigene Fußpunkte { links,
-- rechts }
function M.lande(d, ort, richtung, o)
    o = o or {}
    local f = norm(flat(richtung))
    local q = cross(f, UP)
    d.richt = f
    d.boden = ort.y
    -- Anflug tief von unten: das letzte Steigen frisst die Fahrt
    local von = ort - f * 78 + UP * (o.hoch or 24) - q * (o.seit or 14)
    local da = false
    d:fliege({
        { von, 24 },
        { ort - f * 34 + UP * 8.5 - q * 3, 21 },
        { ort - f * 13 + UP * 6.4, 13 },
        { ort - f * 1.0 + UP * 5.6, 7.5, ruf = function() da = true end },
        ort + f * 6 + UP * 9,
    }, { neu = o.neu, v = o.neu and 26 or nil })
    d.stuerzen = 0
    while not da do
        if d.modus ~= "bahn" then return end
        if d.p and mag(d.p[1] - ort) < 24 then
            d.greifen = 1
            d.schlagen = 1
        end
        wait(0)
    end
    d.schlagen, d.fest_auf = 1, true
    d:halte(M.sitz(ort, f), { weich = 3.2 })
    d.fuss = o.fuesse or { ort - q * 0.98, ort + q * 0.98 }
    d.blick = d.blick or o.blick or ort + f * 26 - UP * 7
    wait(0.42)
    -- Aufsetzen: zehn Tonnen
    d.greifen = 0
    d.ducken = 0.75
    if not d.still then
        local nah = clamp(1 - mag(cam.pos - ort) / 90, 0, 1)
        flug.beben(0.25 + 0.7 * nah)
        audio:play("boden", { pos = ort, vol = 1, pitch = 0.6, range = 120 })
        for _, p in d.fuss do
            fx:burst {
                kind = "staub",
                pos = p + UP * 0.2,
                count = 16,
                area = v3(0.8, 0.1, 0.8),
                vel = UP * 1.2,
                spread = 4.5,
                size = 0.4,
                grow = 6,
                life = 2,
                drag = 2,
                color = { 0.5, 0.46, 0.4, 0.2 },
            }
            fx:burst {
                kind = "brocken",
                pos = p,
                count = 26,
                area = v3(0.6, 0.1, 0.6),
                vel = UP * 2.5,
                spread = 4,
                size = rand(0.02, 0.06),
                life = 2.4,
                gravity = 9.8,
                color = { 0.30, 0.28, 0.25, 1 },
            }
        end
    end
    wait(0.28)
    d.ducken = 0
    d.schlagen = 0.7
    wait(0.9)
    d.schlagen = 0.35
    wait(0.6)
    d.schlagen = 0
    d.fest_auf = false
    d.auf = 0
    wait(0.25)
    d.falten = o.falten or 0.86
    wait(1.0)
    d.schlagen = nil
end

-- Abheben: ducken, Flügel hoch, Absprung in den ersten Abschlag. Kehrt nach dem Absprung zurück
function M.starte(d, wege, o)
    o = o or {}
    d.ducken, d.auf, d.schlagen = 1, 0, 0
    wait(0.42)
    -- Ein voller Aufschlag aus der Hocke, der Absprung fällt mit dem Beginn des Abschlags zusammen
    local n = floor(d.takt) + 1
    d.takt = n - 1 + 0.62
    d.falten = 0
    d.schlagen = 1
    d.will = 0.85
    while d.takt < n - 0.10 do
        wait(0)
    end
    d.ducken = 0
    d.recken = 1
    wait(0.10)
    local ort = d.fuss and (d.fuss[1] + d.fuss[2]) / 2 or d.p[12]
    d.fuss = nil
    d.recken = 0
    d.greifen = 0.2
    d.v = o.v or 9
    d:fliege(wege)
    d.v0 = o.v0 or 22
    if not d.still then
        flug.beben(0.6 * clamp(1 - mag(cam.pos - ort) / 80, 0, 1))
        fx:burst {
            kind = "brocken",
            pos = ort,
            count = 60,
            area = v3(1.6, 0.1, 1.6),
            vel = UP * 3 - d.richt * 3,
            spread = 4,
            size = rand(0.02, 0.05),
            life = 2.6,
            gravity = 9.8,
            color = { 0.3, 0.28, 0.25, 1 },
        }
    end
    go(function()
        wait(1.4)
        d.greifen = 0
        wait(1.6)
        if d.modus == "bahn" then
            d.schlagen = nil
            d.boden = nil
        end
    end)
end

return M
