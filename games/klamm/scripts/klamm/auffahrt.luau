-- Die Klamm, Auffahrt: vom Titel über das Tal hinunter zum Helden, dann beginnt das Spiel.
local P = require("klamm/stand")
local K, A = require("kamera"), require("anzeige")
local kurve = require("kurve")
local O = P.O

return function()
    local h, s = P.h, P.s
    P.setze("auffahrt")
    h:szene(true)
    A.sperre = true
    fade_to(0, 0.8)
    h:neu(s:ort(O.anfang), 0)
    h:szene(true)
    h.e:teleport(s:ort(O.anfang), yaw_to(s:ort(O.anfang), s:ort(O.anfang + 4)))
    play_music("musik_klamm", 0.5, 3)
    go(function()
        wait(0.2)
        fade_to(1, 1.6)
        wait(3.0)
        A.name(tr("titel.klamm"), tr("titel.weg"), 4.4)
    end)
    local a = O.auffahrt
    local Z = h.e.pos
    K.moment(a.dauer, function(t)
        local k = smooth(t / a.dauer)
        local x = k * (#a.ort - 1)
        return Z + kurve(a.ort, x), Z + kurve(a.blick, x), lerp(a.offen[1], a.offen[2], k), 0
    end, {
        schnitt = true,
        zurueck = 1.6,
        hinter = function() return h.e.yaw end,
        abbruch = function() return input:pressed("skip") and P.t > 1 end,
    })
    A.sperre = nil
    h:szene(false)
    P.setze("spiel")
    A.hinweis("gehen", tr("hinweis.gehen"), 5)
    facts.weg.offen = true
end
