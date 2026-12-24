-- Drachen mit Masse. Der Kopf fliegt eine Bahn, die Geschwindigkeit kommt aus Kraft, Gefälle und Luftwiderstand, der
-- Leib hängt an Federn dahinter: er wird aus Kurven getragen, sackt durch und fängt sich, der Schwanz peitscht nach.
-- Schubwellen laufen vom Hals nach hinten, so stark wie die Kraft, die gerade gebraucht wird.
--   local flug = require("drachenflug")
--   local d = flug.neu(wesen, { v = 40 })
--   d:fliege({ v3(…), { v3(…), 60 }, { v3(…), 45, ruf = f } }, { neu = true })
--   function tick(dt) flug.update(dt) end
-- Wegpunkt: Ort, Wunschgeschwindigkeit, ruf = Funktion beim Überfliegen. d.nachschub(d) wird gerufen, bevor die Bahn
-- endet. d:halte(ziel) legt den Leib in eine Haltung, ziel(d, t) gibt Punkte vom Kopf zum Schwanz.
-- d.p sind die Punkte des Leibs, d.v das Tempo, d.kraft 0…1. Die Teile liegen im Ordner drachenflug/.
local M = require("drachenflug/kern")
local sin = math.sin
local ZERO = v3(0, 0, 0)
local wirkung = require("drachenflug/wirkung")
M.haltung = require("drachenflug/linien").haltung
M.SCHLANGE = require("drachenflug/schlange")

-- Jeder Teil bringt seine Methoden mit
local D = {}
D.__index = D
local TEILE = {
    require("drachenflug/bahn"),
    require("drachenflug/schritt"),
    require("drachenflug/leib"),
    require("drachenflug/hals"),
    require("drachenflug/auskunft"),
    require("drachenflug/stimme"),
}
for _, teil in TEILE do
    for name, f in teil do
        D[name] = f
    end
end

function M.neu(e, o)
    o = o or {}
    local A = o.art or M.SCHLANGE
    local N = A.punkte
    local d = setmetatable({
        e = e,
        art = A,
        v = o.v or 40,
        v0 = o.v or 40,
        s = 0,
        t = 0,
        uhr = 0,
        saat = o.saat or rand(0, 60),
        phase = rand(0, 6.28),
        kraft = 0.4,
        schlag = 0.5,
        stoss = 0,
        puffer = 0,
        kopfnr = 1,
        hoch = table.create(360, 0),
        quer = table.create(360, 0),
        o = table.create(N, ZERO),
        ov = table.create(N, ZERO),
        m = table.create(N, ZERO),
        mv = table.create(N, ZERO),
        pv = table.create(N, ZERO),
        r = table.create(N, 0),
        rv = table.create(N, 0),
        weich = 2.2,
        modus = "bahn",
        kurs = v3(0, 0, -1),
        eile = 1,
        boen = 1,
        bank = 1,
        rollen = 0,
        schwebe = 0.45,
        bremst = 0,
        kg = 0,
        kn = 0,
        maul = 0,
        maul_ist = 0,
        nicken = 0,
        nick_ziel = 0,
        stumm = 0,
        bein = {},
        still = o.still,
    }, D)
    for i = 1, 360 do
        local q = d.phase - (361 - i) / 60 * math.pi * 2 * 0.42
        d.hoch[i] = sin(q + 0.45 * sin(q)) * d.schlag
        d.quer[i] = sin(q * 0.5 + 0.8) * (0.35 + 0.65 * d.schlag)
    end
    d.kopfnr = 360
    for i in A.beine or {} do
        d.bein[i] = { an = 1, greif = 0 }
    end
    e.solid, e.sinks = false, true
    if A.anfang then A.anfang(d, o) end
    table.insert(M.liste, d)
    return d
end

function M.weg(d)
    if d.ruf then stop(d.ruf) end
    for i, x in M.liste do
        if x == d then
            table.remove(M.liste, i)
            break
        end
    end
    if d.e.alive then d.e:remove() end
end

function M.update(dt)
    if dt <= 0 then return end
    local teil = math.min(dt, 0.05)
    for i = #M.liste, 1, -1 do
        local d = M.liste[i]
        if not d.e.alive then
            table.remove(M.liste, i)
            continue
        end
        d:schritt(teil)
        if not d.still then wirkung(d, teil) end
    end
    M.beruhigen(dt)
end

return M
