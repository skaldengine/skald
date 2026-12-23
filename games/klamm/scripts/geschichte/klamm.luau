-- Die Geschichte in der Klamm: die drei Steine, Halm, das Brot vor dem Standbild. Orte in werte/klamm.toml.
local P = require("klamm/stand")
local stellen = require("geschichte/stellen")
local dialogue, codex = require("skald/dialogue"), require("skald/codex")
local halm = world:find("halm")
local laib = world:find("laib")
local M = {}
local gerufen, gemahnt = false, false

local function steine()
    for i, q in P.O.inschrift do
        stellen.neu({
            ort = v3(q.ort[1], 0, q.ort[2]),
            wort = "tun.lesen",
            eintrag = q.eintrag,
            stein = q,
        })
    end
end

local function hinlegen(o)
    local h = P.h
    h.gesperrt_bis = time.now + 1.6
    h.e.yaw = yaw_to(h.e.pos, o.ort)
    wait(0.9)
    laib.visible = true
    audio:play("quest", { vol = 0.35 })
    facts.brot.gelegt = true
    wait(1.4)
    h.e:look(nil)
    codex.learn("standbild")
end

function M.start()
    laib.visible = facts.brot.gelegt
    steine()
    stellen.neu({
        ort = halm.pos,
        weit = 2.6,
        hoch = 1.95,
        wort = "tun.reden",
        tun = function() dialogue.start("halm", { back = 1.1 }) end,
    })
    stellen.neu({
        ort = laib.pos,
        weit = 2.2,
        hoch = 0.9,
        wort = "tun.hinlegen",
        wenn = function() return facts.halm.bote and not facts.brot.gelegt end,
        tun = hinlegen,
    })
    -- Wer das Brot nicht hat oder schon hingelegt hat, sieht hinüber
    stellen.neu({
        ort = laib.pos,
        weit = 2.2,
        hoch = 0.9,
        wort = "tun.ansehen",
        eintrag = "standbild",
        gross = 28,
        wenn = function() return not facts.halm.bote or facts.brot.gelegt end,
    })
end

function M.tick()
    local h = P.h
    local d = dist(h.e.pos, halm.pos)
    halm:look(if d < 9 then h.e else nil)
    if not gerufen and d < 7.5 then
        gerufen = true
        if not require("skald/logic").check("seen('halm/treffen')", "geschichte") then dialogue.bark("halm/ruf") end
    elseif not gemahnt and facts.halm.bote and d > 6 and d < 16 then
        gemahnt = true
        dialogue.bark("halm/ruf_brot")
    end
    local nah = stellen.nah()
    P.naechste, P.liest, P.steine = nah and nah.stein, stellen.liest(), P.O.inschrift
end

return M
