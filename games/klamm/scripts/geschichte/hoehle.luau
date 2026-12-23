-- Die Geschichte im Berg: das Schwert des Jüngsten, die elf Laibe, und was der Wanderer Orun am Ende sagt.
local P = require("hoehle/stand")
local stellen = require("geschichte/stellen")
local dialogue, save = require("skald/dialogue"), require("skald/save")
local M = {}

function M.start()
    facts.weg.wasserfall = true
    if P.gesehen then facts.weg.tempel = true end
    for _, f in P.O.fund do
        stellen.neu({
            ort = v3(f.ort[1], 0, f.ort[2]),
            weit = f.weit,
            hoch = f.hoch,
            wort = "tun.ansehen",
            eintrag = f.eintrag,
            gross = 28,
            danach = function()
                if f.eintrag == "laibe" then facts.brot.reihe = true end
            end,
        })
    end
    on("tempel_erwacht", function() facts.weg.tempel = true end)
    on("kampf_gewonnen", function()
        -- Ab hier läuft nur noch der Schluss, davon gibt es keinen Spielstand
        save.hold(true)
        facts.weg.ruhe = true
        if not facts.halm.nachricht then return end
        go(function()
            wait(4.6)
            dialogue.bark("halm/nachricht")
        end)
    end)
end

function M.tick() end

return M
