-- Alle Wirkungen des Kampfes an einer Stelle: Funken, Staub, Jadefeuer, Blitz, Spuren, Ringe, Risse, Licht, Beben,
-- Zeit, Klang. Jeder Teil im Ordner wirkung/ legt seine Funktionen in dieselbe Tabelle.
local W = require("wirkung/stand")
require("wirkung/zeit")
local licht = require("wirkung/licht")
local zeichen = require("wirkung/zeichen")
require("wirkung/teilchen")
require("wirkung/schlag")
require("wirkung/treffer")
local bildrand = require("wirkung/rand")

function W.update(dt)
    licht.update(dt)
    zeichen.update(dt)
    bildrand.update(time.real_dt)
end

return W
