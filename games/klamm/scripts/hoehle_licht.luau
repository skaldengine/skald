-- Der Ort antwortet: Feuerschalen, Jadefeuer, pulsende Kristalle, Steinschlag aus der Öffnung. Teile in hoehle_licht/.
-- local ort = require("hoehle_licht")
--   ort.start()                 Grundwerte merken, einmal nach dem Laden der Szene
--   ort.dunkel()                alle Feuer aus, nur Lampen und Tageslicht
--   ort.entzuenden(pause, f)    feuer1 … feuer8 paarweise vom Tor zum Thron, dann die Thronfeuer. f(nr, e) je Schale.
--                               Wartet.
--   ort.jade(sekunden)          alle Feuer werden jadegrün, die warmen Lampen ersterben, die Kristalle übernehmen.
--                               Wartet.
--   ort.warm(sekunden)          zurück
--   ort.puls(staerke, takt)     Kristalle schlagen wie ein Herz: 0 = still, 1 = kräftig
--   ort.steinschlag(n, ziel)    n Brocken brechen aus dem Rand der Öffnung, ziel = Punkt oder nil.
--                               aufprall(pos, groesse) je Treffer
--   ort.update(dt)              jeden Tick
local M = require("hoehle_licht/stand")
require("hoehle_licht/feuer")
local kristalle, steinschlag = require("hoehle_licht/kristalle"), require("hoehle_licht/steinschlag")
local luft = require("hoehle_licht/luft")
local TAGS = { "feuerschale", "thronfeuer", "lampenlicht", "kristall", "kristall_klein", "lampen", "jadelicht" }

function M.start()
    M.grund = {}
    for _, tag in TAGS do
        M.grund[tag] = {}
        for i, e in world:all(tag) do
            M.grund[tag][i] = { e = e, power = e.power or 0, fire = e.fire or 0, glow = e.glow or 0, an = 1 }
        end
    end
    M.jade_k, M.puls_k, M.brocken = 0, 0, {}
end

function M.update(dt)
    luft(dt)
    kristalle.update(dt)
    steinschlag.update(dt)
end

return M
