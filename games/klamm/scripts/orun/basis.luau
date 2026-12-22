-- Orun, gemeinsame Grundlage aller Teile: Zahlen aus werte/orun.toml, Farben und kleine Helfer.
local WERTE = data("werte/orun")
local O = { WERTE = WERTE, ANG = WERTE.angriff, GANG = WERTE.gang, RHY = WERTE.rhythmus }
O.JADE, O.JADEHELL = { 0.9, 5.0, 2.9, 0.85 }, { 2.2, 9, 5.6, 1 }
-- Dunkler als er aussieht: jeder Blitz leuchtet mit dem Neunfachen seiner hellsten Farbe
O.BLITZ = { 1.3, 4, 3.1, 1 }

function O.von(t) return rand(t[1], t[2]) end
function O.boden(p) return v3(p.x, world:ground(p.x, p.z), p.z) end

-- Ein Angriff ohne Klinge, mit den Zahlen aus der Tabelle
function O.tat(name, o)
    local a = O.ANG[name]
    local t = { name = name, schaden = a.schaden, haltung = a.haltung, art = a.art }
    for k, v in o or {} do
        t[k] = v
    end
    return t
end

return O
