-- Die Höhle, der Ort kämpft mit: Kristalle, Steinschlag und Feuer antworten auf den Kampf.
local P = require("hoehle/stand")
local ablauf, ort = require("ablauf"), require("hoehle_licht")
local kern = require("kern")

local function am_kampf()
    on("phase", function(ev)
        if ev.name == "szene" then
            P.opt.eingang, P.opt.eingang_yaw = v3(0, 0, 19), 0
        elseif ev.name == "eingang" then
            if ort.jade_k > 0 then go(ort.warm, 0.05) end
            ort.puls(0.2, 0.4)
        elseif ev.name == "kampf" then
            if ablauf.b.stufe >= 3 then
                ort.puls(1, 0.95)
            else
                ort.puls(0.35, 0.6)
            end
        end
    end)
    on("orun_wende", function()
        ort.puls(0.8, 0.8)
        go(function()
            wait(1.4)
            ort.steinschlag(4)
        end)
    end)
    on("orun_faellt", function(ev)
        if ev.stufe <= 2 then
            ort.puls(0, 0.3)
            go(function()
                wait(4.2)
                ort.jade(2.6)
                ort.puls(1, 0.9)
            end)
        end
    end)
    on("kampf_gewonnen", function()
        ort.puls(0, 0.3)
        go(ort.warm, 5)
    end)
    -- Bricht der Drache durch die Öffnung, stürzt der Rand mit herab
    require("drache").durchbruch = function() go(ort.steinschlag, 7) end
    ort.aufprall = function(q, g)
        if ablauf.phase == "kampf" and ablauf.b.f then
            kern.flaeche(ablauf.b.f, {
                ort = flat(q),
                radius = 0.9 * g + 0.3,
                act = { name = "steinschlag", schaden = 14, haltung = 20, art = "leicht" },
                hoehe = 2,
            })
        end
    end
end

return am_kampf
