-- Im Vorbeigehen grüßen: Wer `greet` in seinen `lines` hat, sieht einen Spieler an und sagt etwas, je nachdem, was er
-- von ihm weiß und hält. Er bleibt dafür nicht stehen.
local mind = require("skald/ai/mind")
local memory = require("skald/ai/memory")
local who = require("skald/who")
local T = {}

-- So nah, und erst nach so vielen Sekunden wieder
local NEAR, AGAIN = 3.5, 60
local next_look = 0
-- Wer gerade jemanden ansieht, und bis wann
local looking = {}

function T.update()
    if time.now < next_look then return end
    next_look = time.now + 0.5
    for k = #looking, 1, -1 do
        local l = looking[k]
        if time.now < l.till then continue end
        table.remove(looking, k)
        if l.me.e.alive and not l.me.gone and not l.me.chat then l.me.e:look(nil) end
    end
    for _, p in who.all() do
        if p.dead then continue end
        for _, me in mind.list do
            if not me.greets or me.level ~= "calm" or me.chat or me.report or time.now < (me.greeted or 0) then
                continue
            end
            if not me.e.alive or dist(me.e.pos, p.e.pos) > NEAR or not memory.awake(me) then continue end
            if me.at_spot and me.at_spot.kind == "sleep" or not memory.sees(me, p.e.pos) then continue end
            me.greeted = time.now + AGAIN
            me.e:look(p.e)
            table.insert(looking, { me = me, till = time.now + 2.5 })
            emit("ai:greet", {
                me = me, who = me.e, by = p.e, line = memory.line(me, p.e, me.lines, "greet"),
                opinion = memory.opinion(me, p.e),
            })
        end
    end
end

return T
