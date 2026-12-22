-- Leben am Himmel: Drachen, die in der Ferne um die Gipfel ziehen, Vogelschwärme, Reiher, Segler an den Klippen, Laub
-- und Pollen im Licht. Dazu die Regie: große Auftritte (himmel.regie). Die Teile liegen im Ordner himmel/.
--   local himmel = require("himmel")
--   function start() himmel.start { gipfel = { { v3(-120, 60, -260), 70 } }, voegel = 90 } end
--   function tick(dt) himmel.tick(dt) end      treibt auch drachenflug an, flug.update nicht noch einmal rufen
--   himmel.regie { was = "vorbei", ort = held.pos, richtung = v3(0, 0, -1) }
local flug = require("drachenflug")
local M = require("himmel/stand")
local schwarm, flucht = require("himmel/schwarm"), require("himmel/flucht")
local reiher, segler, ferne = require("himmel/reiher"), require("himmel/segler"), require("himmel/ferne")
local laub = require("himmel/laub")
require("himmel/regie")
local TEILE = { schwarm, flucht, segler, reiher, ferne }

-- o = { dichte = 1, gipfel = { { v3, radius, art = … } … }, voegel = 90, schwarm = { mitte, radius }, klippen = { { v3,
-- zahl } … }, reiher = { { v3 … } … }, scheu = { { ort, richtung, zahl } … }, laub = 1 }
function M.start(o)
    o = o or {}
    M.ende()
    M.dichte = o.dichte or 1
    M.laub = o.laub or 1
    for i, g in o.gipfel or {} do
        if i <= math.max(1, math.ceil(#o.gipfel * M.dichte)) then M.fern(g) end
    end
    if o.schwarm then
        M.schwarm { mitte = o.schwarm[1], radius = o.schwarm[2], zahl = o.voegel or 90, weite = o.schwarm[3] or 11 }
    end
    for _, k in o.klippen or {} do
        M.klippe(k[1], k[2])
    end
    M.zuege, M.zug_t = o.reiher, 6
    M.scheu = {}
    -- Verstecke: Vögel, die auffliegen, wenn ein Drache oder jemand Schnelles nah vorbeikommt
    for i, s in o.scheu or {} do
        M.scheu[i] = { s[1], s[2], s[3] or 14, ruhe = 0 }
    end
end

function M.ende()
    for _, teil in TEILE do
        teil.ende()
    end
end

function M.tick(dt)
    flug.update(dt)
    if dt <= 0 then return end
    dt = math.min(dt, 0.05)
    schwarm.tick(dt)
    flucht.tick(dt)
    reiher.tick(dt)
    segler.tick(dt)
    flucht.verstecke(dt)
    reiher.zuege(dt)
    laub(dt)
end

return M
