-- Die Geschichte: Halm am Weg, das Brot, Aufträge, Tagebuch, Spielstände. Nichts davon muss man tun, um zu Orun zu
-- kommen. Texte in dialogue/, quests/, codex/ und texts/, was wahr ist in facts.toml. Teile in geschichte/.
--   local geschichte = require("geschichte")
--   geschichte.start("klamm", h)       einmal in start()
--   geschichte.tick(r)                 jeden Tick, solange der Held gehen kann
--   geschichte.ruht()                  er liest, redet oder blättert: h.gesperrt = true, Kamera in Ruhe lassen
--   geschichte.draw()
local A, K = require("anzeige"), require("kamera")
local hud, journal, save = require("skald/hud"), require("skald/journal"), require("skald/save")
local dialogue, story = require("skald/dialogue"), require("skald/story")
local stellen, stand = require("geschichte/stellen"), require("geschichte/stand")
local G = { stand = stand }
local ORT = { klamm = require("geschichte/klamm"), hoehle = require("geschichte/hoehle") }
local h, ort = nil, nil
local zeigt = 0 -- so lange steht der Auftrag noch oben links, Sekunden

-- Schmal wie die übrige Anzeige: kein Kompass, keine Zeiger, der Auftrag nur, wenn sich etwas getan hat
hud.show.compass, hud.show.markers = false, false
hud.alpha, hud.hidden = 0, true
require("skald/subtitles").set({ bottom = 110 })

function save.place() return tr("ort." .. (stand.ort or "klamm")) end

function G.start(name, held)
    h, ort, stand.ort = held, ORT[name], name
    ort.start(h)
    on("quest_step", function(e)
        if e.state == "active" then zeigt = 11 end
        if e.state == "done" then save.auto() end
    end)
    on("codex", function() save.auto() end)
    -- Nach einem Gespräch weich zurück zur Kamera des Spiels
    on("talk_end", function() K.uebernehmen(1.1) end)
end

-- seite: "quests" | "codex" | "bag" | "history", ohne: die zuletzt offene
function G.tagebuch(seite)
    hud.hidden = true
    journal.open(seite)
end
function G.blaettert() return journal.shown() end
function G.ruht() return dialogue.active or stellen.offen() or journal.shown() end

function G.tick(r)
    zeigt = math.max(0, zeigt - r)
    hud.hidden = A.sperre == true or stellen.offen() or h.im_kampf
    hud.alpha = damp(hud.alpha, if zeigt > 0 then 1 else 0, 4, r)
    if dialogue.active then
        h.e.vel = v3()
        return
    end
    if h.im_kampf or A.sperre or story.active then
        stellen.weg()
        return
    end
    if input:pressed("lock") and not stellen.offen() then
        G.tagebuch()
        return
    end
    ort.tick(r)
    stellen.tick(h)
end

function G.still() hud.hidden = true end
function G.draw()
    if not dialogue.active and not journal.shown() then stellen.draw() end
end

return G
