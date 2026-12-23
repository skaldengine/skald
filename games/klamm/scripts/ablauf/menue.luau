-- Der Ablauf, Bild und Menüs: Titel, Anzeige im Kampf, Pause.
local M = require("ablauf/stand")
local W, A = require("wirkung"), require("anzeige")
local story, journal = require("skald/story"), require("skald/journal")

function M.pausieren(an)
    if an then
        M.pause = true
        A.wahl = 1
        audio:play("ui_auswahl")
    else
        M.pause = false
        time.scale = 1
    end
end

function M.draw()
    local h, b = M.h, M.b
    if M.phase == "titel" then
        local w = A.draw_titel(
            "Orun",
            tr("titel.waechter"),
            { if M.lies("versuche") then tr("menue.weiter") else tr("menue.beginnen"), tr("menue.verlassen") },
            clamp(M.t / 1.6, 0, 1)
        )
        if w == 1 then
            A.sperre = true
            go(function()
                M.setze("weg")
                fade_to(0, 0.5)
                M.aufstellen()
                M.setze("eingang")
                fade_to(1, 0.8)
                A.hinweis("sprint", tr("hinweis.rennen"), 3)
            end)
        elseif w == 2 then
            world:quit()
        end
        return
    end
    if M.phase == "weg" then return end
    if not story.active then W.draw(h.f.leben / h.f.max) end
    W.draw_glanz()
    A.draw(h, b, M.erfasst and M.phase == "kampf")
    story.draw()
    A.draw_name()
    if M.pause and not journal.shown() then
        local w = A.draw_pause({
            tr("menue.weiter"),
            tr("menue.tagebuch"),
            tr("menue.nochmal"),
            tr("menue.verlassen"),
        })
        if w == 1 then
            M.pausieren(false)
        elseif w == 2 then
            journal.open()
        elseif w == 3 then
            M.pausieren(false)
            if M.lauf then stop(M.lauf) end
            M.lauf = go(function()
                fade_to(0, 0.3)
                M.lauf = nil
                M.aufstellen()
                M.setze("eingang")
                fade_to(1, 0.4)
            end)
        elseif w == 4 then
            world:quit()
        end
    end
end
