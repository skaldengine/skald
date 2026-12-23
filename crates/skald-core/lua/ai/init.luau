-- Verhalten von Figuren. In tick(dt): ai.update(dt). Beschreibung in docs/en/ai.md, Fragen beantwortet `skald ai who`.
local mind = require("skald/ai/mind")
local squad = require("skald/ai/squad")
local spots = require("skald/ai/spots")
local shot = require("skald/ai/shot")
local parts = require("skald/ai/parts")
local kinds = require("skald/ai/kinds")
local combat = require("skald/combat")

local M = {
    mind = mind.new,
    drop = mind.drop,
    of = mind.of,
    who = mind.who,
    list = mind.list,
    squad = squad.get,
    ask = squad.ask,
    free = squad.free,
    limit = squad.limit,
    spots = spots,
    shot = shot,
    parts = parts,
    guard = kinds.guard,
    melee = kinds.melee,
    archer = kinds.archer,
    beast = kinds.beast,
    civilian = kinds.civilian,
}

-- Tote sieht niemand mehr als Gegner
mind.dead = function(e)
    local f = combat.of(e)
    return f ~= nil and f:dead()
end

function M.update(dt)
    if dt <= 0 then return end
    spots.update(dt)
    squad.update()
    mind.update(dt)
    shot.update(dt)
end

-- Alle mit einer Zeile, für `skald ai list`
function M.all()
    local out = {}
    for _, me in mind.list do
        local w = mind.who(me.e)
        table.insert(out, {
            name = w.name,
            kind = w.kind,
            level = w.level,
            doing = w.doing,
            why = w.why,
            going = w.going,
            foe = w.foe and w.foe.name,
            token = w.token,
        })
    end
    return out
end

-- Wer getroffen wird, weiß, von wem, und seine Leute auch
on("damage", function(ev)
    local me = mind.of(ev.f.e)
    if me and ev.by and ev.by.e.alive then me.e:tell(ev.by.e, ev.by.e.pos, 1) end
end)

return M
