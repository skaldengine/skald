-- Himmel, Regie: große Auftritte einzelner Drachen. himmel.regie { was = "vorbei", … } ruft das Stück.
local wurm = require("lindwurm")
local M = require("himmel/stand")
local drachen = require("himmel/drachen")
local mag, norm, cross = vector.magnitude, vector.normalize, vector.cross
local sin = math.sin
local neu, abgang = drachen.neu, drachen.abgang
local R = { kampf = require("himmel/kampf") }

-- (a) Tiefflug über den Spieler von hinten. ort, richtung, hoehe = 8, v = 70, weg = eigene Punkte statt der geraden
-- Linie (letzter = Ausgang)
function R.vorbei(o)
    local d = neu(o)
    local z, r = o.ort or cam.pos, norm(flat(o.richtung or v3(0, 0, -1)))
    local q = cross(r, UP) * (o.seite or 1)
    local v, h = o.v or 70, o.hoehe or 8.5
    -- Nach dem Überflug bremst er im Steigen und zieht quer durchs Bild: erst da sieht man ihn in voller Länge
    local w = o.weg
        or {
            { z - r * 210 + q * 46 + UP * 74, v * 0.8 },
            { z - r * 95 + q * 20 + UP * 34, v * 0.95 },
            { z - r * 22 + q * 3 + UP * (h + 3), v },
            { z + r * 14 - q * 1.5 + UP * h, v },
            { z + r * 48 - q * 1 + UP * (h + 2), v * 0.88 },
            { z + r * 74 - q * 10 + UP * (h + 14), v * 0.68 },
            { z + r * 98 - q * 6 + UP * (h + 36), v * 0.48 },
            { z + r * 100 + q * 32 + UP * (h + 52), v * 0.42 },
            { z + r * 82 + q * 74 + UP * (h + 58), v * 0.45 },
            z + r * 10 + q * 240 + UP * (h + 100),
        }
    d:fliege(w, { neu = true, v = v * 0.85 })
    d.blick = nil
    abgang(d, o)
    if o.ruf ~= false then
        go(function()
            while d.e.alive and mag(d.p and d.p[1] - z or v3(999, 0, 0)) > 120 do
                wait(0)
            end
            if d.e.alive then d:bruelle(1.6) end
        end)
    end
    return d
end

-- (b) Sturz zwischen Felsen hindurch und Abfangen. durch = { Punkte } von oben nach unten, tief = v3 des tiefsten
-- Punkts, hinaus = v3
function R.sturz(o)
    local d = neu(o)
    local v = o.v or 68
    local w = {}
    if o.von then w[1] = { o.von, 26 } end
    for i, p in o.durch do
        w[#w + 1] = { p, lerp(26, v, i / #o.durch) }
    end
    if o.tief then w[#w + 1] = { o.tief, v } end
    for i, p in o.hinaus or {} do
        w[#w + 1] = { p, lerp(v * 0.85, 30, i / #o.hinaus) }
    end
    d:fliege(w, { neu = true, v = 26 })
    abgang(d, o)
    if d.art == wurm.ART then
        go(function()
            while d.e.alive and (not d.p or d.p[1].y > (o.tief or w[#w][1]).y + 22) do
                d.stuerzen = if d.v > 28 then 1 else 0
                wait(0)
            end
            d.stuerzen = 0
            if d.e.alive then
                d.schlagen = 1
                wait(2)
                d.schlagen = nil
            end
        end)
    end
    return d
end

-- (d) Landung auf einem Fels, Brüllen, Abflug. ort = Fläche oben auf dem Fels, richtung = Blick beim Landen, blick =
-- wen er anbrüllt, dauer = Sitzzeit, fort = Punkte des Abflugs
function R.landung(o)
    local d = drachen.fluegler(o)
    local f = norm(flat(o.richtung))
    go(function()
        wurm.lande(d, o.ort, f, { neu = true, hoch = o.hoch, falten = 0.8 })
        d.sitzt = true
        d.blick = o.blick or o.ort + f * 20
        wait(0.4)
        d.ducken = 0.5
        wait(0.35)
        -- Er reißt sich hoch, die Flügel fahren halb auf, der Kopf fegt beim Brüllen von einer Seite zur anderen
        d.ducken = 0
        d.recken = 1
        d.falten = 0.34
        d:bruelle(2.8, { runter = true })
        local b, q0 = d.blick, cross(f, UP)
        if type(b) == "vector" then
            d.blick = function(x) return b + q0 * (mag(b - o.ort) * 0.38 * sin(x.uhr * 1.9)) end
        end
        wait(3.1)
        d.blick = b
        d.recken = 0
        d.falten = 0.86
        wait(o.dauer or 1.5)
        d.blick = nil
        d.sitzt = false
        local q = cross(f, UP)
        wurm.starte(d, o.fort or {
            { o.ort + f * 24 + UP * 5, 17 },
            { o.ort + f * 60 + UP * 12 + q * 8, 21 },
            { o.ort + f * 130 + UP * 40 + q * 40, 23 },
            o.ort + f * 200 + UP * 80 + q * 130,
        })
        abgang(d, o)
    end)
    return d
end

-- Löst ein Stück aus: was = "vorbei" | "sturz" | "kampf" | "landung". Gibt den Drachen zurück (beim Kampf { a, b }),
-- danach = Funktion am Ende
function M.regie(o)
    local f = R[o.was]
    if not f then error(`regie: unknown piece "{o.was}", use vorbei, sturz, kampf or landung`) end
    return f(o)
end

return M
