-- scene: klamm
-- time: 400
-- Die Geschichte: liest den zweiten Stein nicht, redet mit Halm, trägt das Brot zum Stein gegenüber dem Standbild,
-- speichert, lädt, geht durch den Berg bis zu den elf Laiben und lädt dort noch einmal. Scheitert, wenn ein Spielstand
-- etwas vergisst oder ein Auftrag stehen bleibt.
local dialogue, quests = require("skald/dialogue"), require("skald/quests")
local save, codex, bag = require("skald/save"), require("skald/codex"), require("skald/bag")
local merk = store._geschichte or { teil = "titel" }
store._geschichte = merk
local seit, tick, wer = 0, 0, spiel or hoehle
local fertig = nil -- seit wann die Laibe gefunden sind

local function weiter(teil)
    merk.teil = teil
    store._geschichte = merk
    seit = 0
end
local function muss(ok, text) if not ok then fail(merk.teil .. ": " .. text) end end
local function hin_zu(h, ziel, nah)
    if dist(flat(ziel), flat(h.e.pos)) < nah then return nil end
    local w = vector.normalize(flat(ziel - h.e.pos))
    local f = vector.normalize(flat(cam.target - cam.pos))
    return { x = w.x * -f.z + w.z * f.x, y = w.x * f.x + w.z * f.z }
end
-- Dem Weg nach bis Meter m
local function weg(P, m)
    if P.s.s >= m then return nil end
    return hin_zu(P.h, P.s:ort(math.min(P.s.s + 2.6, m + 1), 0), 0.05)
end
local function tippe(taste)
    tick += 1
    return if tick % 15 == 0 then { [taste] = true } else {}
end
-- Einen Spielstand schreiben und gleich lesen
local function hin_und_her(teil)
    weiter(teil)
    save.write("bot", { picture = false })
    save.load("bot")
    return {}
end

local T = {}
function T.titel(P)
    if P.phase == "titel" then return if P.t > 3 then tippe("use") else {} end
    if P.phase ~= "spiel" or P.t < 0.5 then return {} end
    muss(quests.state("quelle") == "active", "der Weg zur Quelle ist kein Auftrag")
    weiter("halm")
    return {}
end
local ANTWORTEN = { "Welche", "Wer ist", "Und was", "Gib mir", "Warum", "Und wenn" }
function T.halm(P)
    local halm = world:find("halm")
    if facts.halm.nachricht and not dialogue.active then
        muss(bag.has("brot"), "das Brot ist nicht in der Tasche")
        muss(quests.state("brot", "legen") == "active", "das Brot ist kein Auftrag")
        muss(codex.knows("halm") and codex.knows("orun"), "Halm und Orun fehlen im Tagebuch")
        weiter("tragen")
        return {}
    end
    if not dialogue.active then return weg(P, 36.5) or hin_zu(P.h, halm.pos, 1.9) or tippe("use") end
    if #dialogue.choices() == 0 then
        dialogue.next()
        return {}
    end
    merk.antwort = (merk.antwort or 0) + 1
    muss(ANTWORTEN[merk.antwort] ~= nil, "das Gespräch endet nicht")
    dialogue.choose(ANTWORTEN[merk.antwort])
    return {}
end
function T.tragen(P)
    local laib = world:find("laib")
    if not facts.brot.gelegt then return weg(P, 103) or hin_zu(P.h, laib.pos, 1.7) or tippe("use") end
    if seit < 0.2 or not codex.knows("standbild") then return {} end
    muss(laib.visible, "das Brot liegt nicht da")
    muss(not bag.has("brot"), "das Brot ist noch in der Tasche")
    muss(quests.state("brot", "wer") == "active", "der Auftrag geht nicht weiter")
    merk.m = P.s.s
    return hin_und_her("geladen")
end
function T.geladen(P)
    if seit < 0.5 then return {} end
    muss(world.restored, "die Szene weiß nichts vom Laden")
    muss(P.phase == "spiel", "nach dem Laden ist es " .. P.phase)
    muss(math.abs(P.s.s - merk.m) < 1.5, string.format("geladen bei %.1f m statt %.1f m", P.s.s, merk.m))
    muss(facts.brot.gelegt and world:find("laib").visible, "das Brot ist nach dem Laden weg")
    muss(quests.state("quelle", "fluss") == "active", "der Weg zur Quelle ist nach dem Laden weg")
    weiter("berg")
    return {}
end
function T.berg(P)
    if spiel then return if P.phase == "spiel" then weg(P, 1e3) else {} end
    if facts.brot.reihe then
        fertig = fertig or time.now
        if time.now - fertig < 0.4 then return {} end
        muss(quests.state("brot") == "done", "das zwölfte Brot ist nicht erledigt")
        muss(quests.state("quelle", "berg") == "active", "der Wasserfall zählt nicht")
        return hin_und_her("ende")
    end
    local ort = P.O.fund[1].ort
    return weg(P, 73.5) or hin_zu(P.h, v3(ort[1], 0, ort[2]), 2.6) or tippe("use")
end
function T.ende(P)
    if seit < 1 then return {} end
    muss(hoehle ~= nil and world.restored, "nach dem Laden ist es nicht der Berg")
    muss(quests.state("brot") == "done" and codex.knows("laibe"), "die Laibe sind nach dem Laden vergessen")
    muss(P.h.e.pos.y > -3, "der Held liegt unter dem Boden")
    save.delete("bot")
    pass(string.format("Halm gehört, Brot getragen, Laibe gefunden in %.0f s", save.played))
    return {}
end

return function(dt)
    seit += dt
    local P = wer and wer()
    if not P or not P.h or not P.s then return {} end
    if seit > 120 then fail(string.format("%s: nichts geschieht, bei %.1f m", merk.teil, P.s.s)) end
    return T[merk.teil](P) or {}
end
