-- Verhalten von Figuren. In tick(dt): ai.update(dt). Beschreibung in docs/en/ai.md, Fragen beantwortet `skald ai who`.
local mind = require("skald/ai/mind")
local squad = require("skald/ai/squad")
local tactics = require("skald/ai/tactics")
local spots = require("skald/ai/spots")
local shot = require("skald/ai/shot")
local parts = require("skald/ai/parts")
local kinds = require("skald/ai/kinds")
local minds = require("skald/ai/minds")
local report = require("skald/ai/report")
local react = require("skald/ai/boss/react")
local combat = require("skald/combat")
local health = require("skald/health")
require("skald/ai/looks")
-- Zuletzt, damit beim Anknüpfen an einen Spielstand alles andere steht
require("skald/ai/keep")

local M = {
    mind = mind.new,
    drop = mind.drop,
    of = mind.of,
    who = report.who,
    all = report.all,
    list = mind.list,
    make = minds.make,
    squad = squad.get,
    ask = squad.ask,
    free = squad.free,
    hold = squad.hold,
    space = squad.space,
    limit = squad.limit,
    gap = squad.gap,
    alarm = tactics.alarm,
    say = tactics.say,
    notice = react.notice,
    spots = spots,
    shot = shot,
    parts = parts,
}
for _, name in minds.kinds() do
    if name ~= "mind" then M[name] = kinds[name] end
end

-- Tote sieht niemand mehr als Gegner
mind.dead = function(e)
    local me = mind.of(e)
    if me and me.f then return me.f:dead() end
    local f = combat.of(e)
    if f then return f:dead() end
    local h = health.of(e)
    return h ~= nil and h.dead
end
-- Wer kein Kämpfer ist, kann trotzdem ein Leben haben
table.insert(mind.begun, 1, function(me) me.life = health.of(me.e) end)

-- Verschwindet das Ding, geht auch sein Kämpfer
table.insert(mind.left, function(me)
    local i = me.f and not me.e.alive and table.find(combat.list, me.f)
    if i then table.remove(combat.list, i) end
end)

-- Einmal je Bild, auch wenn es Skript und Bauteile verlangen
local done = -1
function M.update(dt)
    if dt <= 0 or done == time.now then return end
    done = time.now
    spots.update(dt)
    minds.update()
    squad.update()
    tactics.update()
    mind.update(dt)
    shot.update(dt)
end

-- Wer getroffen wird, weiß, von wem, und seine Leute auch
on("damage", function(ev)
    local me = mind.of(ev.f.e)
    if me and ev.by and ev.by.e.alive then me.e:tell(ev.by.e, ev.by.e.pos, 1) end
end)
on("hurt", function(ev)
    local me = mind.of(ev.who)
    if me and ev.by and ev.by.alive then me.e:tell(ev.by, ev.by.pos, 1) end
end)
-- skald/combat kennt nur Kämpfer. Wer sein Leben im Bauteil `health` hat, wird hier getroffen
on("hit", function(ev)
    local me = mind.of(ev.who)
    if not me or not me.f or combat.of(ev.target) then return end
    local h, act = health.of(ev.target), me.f.hits[ev.key]
    if not h or not act or h.team ~= "" and h.team == me.team then return end
    health.hurt(ev.target, act.damage * (me.f.power or 1), { by = ev.who, pos = ev.pos, dir = ev.dir, kind = "melee" })
end)

return M
