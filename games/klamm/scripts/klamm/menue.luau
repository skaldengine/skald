-- Die Klamm, Titel und Pause.
local P = require("klamm/stand")
local A = require("anzeige")
local O, vek = P.O, P.vek
local auffahrt = require("klamm/auffahrt")
local M = {}

function M.pausieren(an)
    if an then
        P.pause = true
        A.wahl = 1
        audio:play("ui_auswahl")
    else
        P.pause = false
        time.scale = 1
    end
end

-- Langsamer Blick ins Tal hinter dem Titel
function M.titelblick()
    local t = P.t
    local a = O.titel
    cam.pos = vek(a.ort)
        + v3(math.sin(t * 0.07) * a.weg[1], math.sin(t * 0.11) * a.weg[2], math.cos(t * 0.05) * a.weg[3])
    cam.target = vek(a.blick) + v3(math.sin(t * 0.05) * 1.2, 0, 0)
    cam.fov = a.offen
    cam.aperture = 0
    cam.see_through = 0
end

local bestellt
function M.titel()
    local weiter = store.klamm and store.klamm.ort == "hoehle"
    -- Der Tempel lädt schon, während der Titel steht
    if weiter and not bestellt then
        bestellt = true
        world:prepare("hoehle")
    end
    local w = A.draw_titel(
        "Die Klamm",
        "Ein Weg. Eine Quelle. Ein Wächter.",
        if weiter then { "Fortsetzen", "Neu beginnen", "Verlassen" } else { "Beginnen", "Verlassen" },
        clamp((P.t - 0.6) / 1.6, 0, 1)
    )
    if w and not weiter then
        w += 1
    end
    if w == 1 then
        P.setze("schluss")
        go(function()
            fade_to(0, 0.8)
            world:load("hoehle")
        end)
    elseif w == 2 then
        store.klamm = nil
        store.kampf = nil
        go(auffahrt)
    elseif w == 3 then
        world:quit()
    end
end

function M.pause()
    local w = A.draw_pause({ "Weiter", "Neu beginnen", "Verlassen" })
    if w == 1 then
        M.pausieren(false)
    elseif w == 2 then
        M.pausieren(false)
        store.klamm = nil
        world:load("klamm")
    elseif w == 3 then
        world:quit()
    end
end

return M
