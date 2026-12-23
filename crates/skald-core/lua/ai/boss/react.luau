-- Antworten auf das, was der Gegner tut: "heal" (er heilt sich), "flee" (er läuft weg), "behind" (er steht im Rücken),
-- "hits" (er schlägt zu oft hintereinander) und alles, was ein Skript mit ai.notice(e, "reload") meldet.
local mind = require("skald/ai/mind")
local combat = require("skald/combat")
local health = require("skald/health")
local R = {}

-- Ab wann es zählt: Sekunden, bei "hits" Treffer in drei Sekunden
local LEAST = { flee = 1, behind = 0.6, hits = 3 }
-- So lange nach ihrem Augenblick ist eine Antwort noch eine
local LATE = 1.5

-- Etwas ist geschehen. Rückgabe: ob er darauf antwortet
function R.on(me, what, amount)
    local b, foe, now = me.boss, me.foe, time.now
    if not foe or b.answer or me:dead() then return false end
    local d = dist(foe.pos, me.e.pos)
    for _, r in b.reacts do
        if r.to ~= what or (b.again[r] or 0) > now then continue end
        if amount and amount < (r.secs or r.count or LEAST[what] or 0) then continue end
        if d > (r.near or math.huge) or d < (r.beyond or 0) then continue end
        b.again[r] = now + r.cooldown
        if rand(0, 1) < r.chance then
            b.answer = { r = r, at = now + rand(r.after[1], r.after[2]) }
            me:note("react", what, r.with.name)
            return true
        end
    end
    return false
end

-- Von außen: Alle, die mit ihm kämpfen, haben es gesehen
function R.notice(e, what)
    for _, me in mind.list do
        if me.boss and me.foe and me.foe.who == e then R.on(me, what) end
    end
end

local function life(e)
    local f = combat.of(e)
    if f then return f.hp, f.max_hp end
    local h = health.of(e)
    if h then return h.hp, h.max end
    return nil, 1
end

-- Bei jedem Nachdenken, auch mitten in einem Schlag
function R.watch(me)
    local b, foe, now = me.boss, me.foe, time.now
    local dt = math.min(now - b.looked, 1)
    b.looked = now
    if b.answer and now > b.answer.at + LATE then b.answer = nil end
    if #b.reacts == 0 then return end
    if me.level ~= "combat" or not foe then
        b.foe = nil
        return
    end
    local e, who = me.e, foe.who
    local hp, most = life(who)
    if b.foe ~= who then
        b.foe, b.foe_hp, b.away, b.back = who, hp, 0, 0
    end
    -- Was von selbst langsam nachwächst, ist kein Trank
    if hp and b.foe_hp and hp - b.foe_hp > most * 0.04 then R.on(me, "heal") end
    b.foe_hp = hp
    local to = flat(foe.pos - e.pos)
    local d = math.max(vector.magnitude(to), 0.1)
    b.away = if vector.dot(foe.vel, to / d) > 1.2 then b.away + dt else 0
    if b.away > 0 and R.on(me, "flee", b.away) then b.away = 0 end
    b.back = if d < 6 and math.abs(wrap(yaw_to(e.pos, foe.pos) - e.yaw)) > 110 then b.back + dt else 0
    if b.back > 0 and R.on(me, "behind", b.back) then b.back = 0 end
end

on("damage", function(ev)
    local me = mind.of(ev.f.e)
    if not me or not me.boss or #me.boss.reacts == 0 then return end
    local hits = me.boss.hits
    table.insert(hits, time.now)
    while time.now - hits[1] > 3 do
        table.remove(hits, 1)
    end
    if R.on(me, "hits", #hits) then table.clear(hits) end
end)

return R
