-- Die Klamm, Titel und Pause.
local P = require("klamm/stand")
local A = require("anzeige")
local O, vek = P.O, P.vek
local auffahrt = require("klamm/auffahrt")
local geschichte = require("geschichte")
local save = require("skald/save")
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

function M.titel()
    -- Der neueste Spielstand, einmal je Titelbild nachgesehen
    if M.stand == nil then M.stand = save.latest() or false end
    local weiter = M.stand
    local w = A.draw_titel(
        tr("titel.klamm"),
        tr("titel.unter"),
        if weiter
            then { tr("menue.fortsetzen"), tr("menue.neu"), tr("menue.verlassen") }
            else { tr("menue.beginnen"), tr("menue.verlassen") },
        clamp((P.t - 0.6) / 1.6, 0, 1)
    )
    if w and not weiter then
        w += 1
    end
    if w == 1 then
        P.setze("schluss")
        go(function()
            fade_to(0, 0.8)
            save.load(weiter.slot)
        end)
    elseif w == 2 then
        -- Beim Titel ist store noch leer: hierher führen nur der Start, der Abspann und geschichte.stand.neu
        go(auffahrt)
    elseif w == 3 then
        world:quit()
    end
end

function M.pause()
    local w = A.draw_pause({
        tr("menue.weiter"),
        tr("menue.tagebuch"),
        tr("menue.speichern"),
        tr("menue.neu"),
        tr("menue.verlassen"),
    })
    if w == 1 then
        M.pausieren(false)
    elseif w == 2 then
        geschichte.tagebuch()
    elseif w == 3 then
        M.pausieren(false)
        save.write("weg")
        A.hinweis(nil, tr("hinweis.gespeichert"), 2.4)
    elseif w == 4 then
        M.pausieren(false)
        geschichte.stand.neu("klamm")
    elseif w == 5 then
        world:quit()
    end
end

return M
