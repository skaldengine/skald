-- Der Lindwurm: Flugmodell aus drachenflug.luau, dazu Flügel, die arbeiten. Der Abschlag hebt den Leib, der Aufschlag
-- faltet das Handgelenk, die Haut bläht sich unter Last und flattert auf dem Weg nach oben. Wie oft und wie tief er
-- schlägt, folgt aus Tempo, Steigung und Gewicht. Die Teile liegen im Ordner lindwurm/.
--   local wurm = require("lindwurm")
--   local d = wurm.neu(wesen, { v = 26 }); d:fliege({ … })     flug.update(dt) treibt ihn an
--   wurm.lande(d, ort, richtung); wurm.starte(d, { … })
-- Felder: d.schlagen (nil = von selbst, 0 = gleiten, 1 = voll), d.stuerzen 0…1 (Flügel halb zu), d.auf 0…1
-- (aufgerichtet), d.falten 0…1 (Flügel am Leib)
local flug = require("drachenflug")
local takt = require("lindwurm/takt")
local fluegel, beine, landen = require("lindwurm/fluegel"), require("lindwurm/beine"), require("lindwurm/landen")
local M = { lande = landen.lande, starte = landen.starte }

M.ART = {
    laenge = 15.6,
    punkte = 27,
    kopf = "head",
    kiefer = "jaw",
    maul = 36,
    kopflang = 2.2,
    schlund = { 1.4, -0.22 },
    radius = 1.15,
    schub = 10,
    takt = { 0, 0 },
    welle = 0,
    wellentempo = 11,
    seite = 0,
    fest = { 8.5, 3.2 },
    daempf = { 0.75, 0.42 },
    trag = { 0.06, 0.34 },
    sack = 0.35,
    roll = { 3.4, 2.4 },
    bank = 1.0,
    hals = 7,
    stimme = 0.86,
    vor = takt.vor,
    welle_fn = takt.welle,
    glieder = function(d, dt)
        fluegel(d, dt)
        beine(d, dt)
    end,
    anfang = function(d, o)
        d.takt = o.takt or rand(0, 1)
        d.will = 0.5
        d.gleit = rand(1, 3)
        d.gleitet = false
        d.auf = 0
        d.falten = 0
        d.zu = 0
        d.stuerzen = 0
        d.sturz = 0
        d.druck = 0
        d.gr = 0
        d.steht = 0
    end,
}

function M.neu(e, o)
    o = table.clone(o or {})
    o.art = M.ART
    return flug.neu(e, o)
end

return M
