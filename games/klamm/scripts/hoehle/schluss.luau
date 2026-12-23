-- Die Höhle, Schluss: Fahrt durch die Öffnung hinaus mit Abspann, dann von vorn.
local P = require("hoehle/stand")
local K, A = require("kamera"), require("anzeige")
local kurve = require("kurve")
local save, geschichte = require("skald/save"), require("geschichte/stand")
local O = P.O

local function schluss()
    wait(9)
    P.ort = "ende"
    P.te = 0
    A.sperre = true
    P.h:szene(true)
    K.grenze = 1e6
    local a = O.ende
    local n = #a.ort
    world:prepare("klamm")
    K.moment(a.dauer, function(t)
        P.te = t
        local x = smooth(t / a.dauer) * (n - 1)
        return kurve(a.ort, x), kurve(a.blick, x), lerp(a.offen[1], a.offen[2], x / (n - 1)), 0
    end, { ein = 5, abbruch = function() return P.te > 4 and input:pressed("skip") end })
    fade_to(0, 2.5)
    play_music(nil, 0, 2)
    -- Der Weg ist zu Ende, „Fortsetzen“ führte nur noch zu einem Kampf, der gewonnen ist
    for _, p in save.list() do
        save.delete(p.slot)
    end
    geschichte.neu("klamm")
end

local function zeichne_ende()
    local a = O.ende
    -- Kam das Brot an, steht das vor allem anderen
    local texte = if facts.brot.gelegt then { "ende.brot" } else {}
    for _, z in a.text do
        table.insert(texte, z)
    end
    local d = a.dauer / (#texte + 0.4)
    for i, z in texte do
        local t = P.te - (i - 1) * d - 4
        local k = clamp(math.min(t / 1.6, (d - 1.5 - t) / 1.6), 0, 1)
        if k > 0 then
            ui:gradient(0, 660, ui.width, 420, { 0, 0, 0, 0 }, { 0, 0, 0, 0.6 * k }, true)
            ui:text(
                ui.width / 2,
                800,
                tr(z .. "_oben"),
                { size = 74, color = { 0.95, 0.93, 0.87, k }, align = 0.5, spacing = 10, shadow = 0.7 }
            )
            ui:text(
                ui.width / 2,
                856,
                tr(z .. "_unten"),
                { size = 27, color = { 0.86, 0.72, 0.46, k }, align = 0.5, spacing = 4, shadow = 0.7 }
            )
        end
    end
end

return { start = schluss, draw = zeichne_ende }
