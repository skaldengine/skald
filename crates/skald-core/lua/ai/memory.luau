-- Gedächtnis und Beziehungen: Wer hat was getan, wer weiß es selbst und wer nur vom Hörensagen, und wen mag er deshalb?
--   ai.deed(hero, "help", { whom = ada })      ai.opinion(ada, hero)      ai.standing(hero, "village")
-- Wer `law`, `ties` oder `remembers` in seinen Angaben hat, merkt sich Taten.
local mind = require("skald/ai/mind")
local clock = require("skald/ai/spots/clock")
local deeds = require("skald/ai/memory/deeds")
local M = { deeds = deeds, count = 0 }

-- So weit sieht ein Zeuge
local FAR = 25
local EYE = v3(0, 1.5, 0)
-- So viele Taten merkt sich einer, und so oft wird eine weitererzählt
local MOST, HOPS = 12, 3

-- Unter diesem Namen merkt man sich jemanden
local function key_of(who)
    if type(who) == "string" then return who end
    return who.key or (if who.name ~= "" then who.name else `#{who.id}`)
end
M.key_of = key_of
-- Zu wem jemand gehört. Wer gesucht wird, gehört noch zu seinen Leuten: `law` ersetzt das
M.team_of = function(e) return e.team end

-- Hat er ein Gedächtnis?
function M.has(me)
    if not me.room then me.room = me.o.remembers or (if me.o.law or me.o.ties then MOST else 0) end
    return me.room > 0
end
-- Kann er gerade etwas bemerken?
function M.awake(me)
    return me.e.alive and not me.gone and not me.asleep and not me.hidden and not mind.dead(me.e)
end
-- Sieht er dorthin? Wer dicht dabei steht, merkt es auch ohne hinzusehen
function M.sees(me, p)
    local d = dist(p, me.e.pos)
    if d > FAR or d > 3 and math.abs(wrap(yaw_to(me.e.pos, p) - me.e.yaw)) > 80 then return false end
    return nav:sees(me.e.pos + EYE, p + UP * 1.1)
end

-- Wie er zu jemandem steht, bevor etwas geschah: der Name geht vor der Art, die Art vor der Mannschaft
function M.tie(me, who)
    local ties = me.o.ties
    if not ties then return 0 end
    if type(who) == "string" then return ties[who] or 0 end
    if ties[who.name] then return ties[who.name] end
    local other = mind.of(who)
    return other and ties[other.kind] or ties[M.team_of(who)] or 0
end

-- Was einem Freund geschah, wiegt schwerer als das, was einem geschah, den er nicht leiden kann
local function weight(me, whom)
    if not whom then return 1 end
    if whom == key_of(me.e) then return 1.3 end
    return clamp(1 + 0.6 * M.tie(me, whom), 0.2, 1.6)
end
-- Was sie heute noch zählt
local function value(m)
    local d = deeds.get(m.what, true)
    local v = m.worth * 0.5 ^ (math.max(clock.days() - m.day, 0) / d.fades)
    return if m.paid then v * 0.25 else v
end
M.value = value

local function knows(me, id)
    for _, m in me.memory or {} do
        if m.id == id then return m end
    end
    return nil
end
local function keep(me, m)
    me.memory = me.memory or {}
    table.insert(me.memory, m)
    if #me.memory <= me.room then return end
    -- Zu viel: Das Unwichtigste vergisst er
    local least, at = math.huge, 1
    for k, x in me.memory do
        local v = math.abs(value(x))
        if v < least then
            least, at = v, k
        end
    end
    table.remove(me.memory, at)
end

-- Eine neue Tat. whom: wem sie geschah
function M.note(by, what, whom)
    M.count += 1
    return {
        id = M.count, what = what, who = key_of(by), name = if by.name ~= "" then by.name else by.model,
        whom = whom and key_of(whom), day = clock.days(),
    }
end
-- Er sah sie selbst
function M.witness(me, n)
    if not M.has(me) or n.who == key_of(me.e) then return end
    local old = knows(me, n.id)
    if old and old.hops == 0 then return end
    local m = old or table.clone(n)
    m.worth, m.hops, m.from = deeds.get(n.what, true).worth * weight(me, n.whom), 0, nil
    if not old then keep(me, m) end
end
-- Er hört davon. Rückgabe: ob es ihm neu war
function M.hear(me, from, n, hops)
    if not M.has(me) or n.who == key_of(me.e) or knows(me, n.id) then return false end
    local trust = clamp(0.7 + 0.3 * M.tie(me, from.e), 0, 1)
    local m = table.clone(n)
    m.worth, m.hops = deeds.get(n.what, true).worth * weight(me, n.whom) * trust, hops or 1
    m.from = if from.e.name ~= "" then from.e.name else from.e.model
    keep(me, m)
    return true
end
-- Zwei reden: Das, was am meisten zählt und der andere noch nicht weiß. Rückgabe: die Erinnerung
function M.gossip(me, you)
    if not me.memory or not M.has(you) then return nil end
    local best, top = nil, 0.05
    for _, m in me.memory do
        if (m.hops or 0) >= HOPS or knows(you, m.id) or m.who == key_of(you.e) then continue end
        local v = math.abs(value(m)) * deeds.get(m.what, true).spreads
        if v > top then
            best, top = m, v
        end
    end
    if not best or not M.hear(you, me, best, (best.hops or 0) + 1) then return nil end
    return best
end

-- −1 (kann ihn nicht ausstehen) bis 1 (mag ihn sehr). who: Figur
function M.opinion(me, who)
    local sum, key = M.tie(me, who), key_of(who)
    for _, m in me.memory or {} do
        if m.who == key then sum += value(m) end
    end
    return clamp(sum, -1, 1)
end
-- Sein Ruf: was die im Schnitt von ihm halten, die zu dieser Mannschaft gehören und gerade da sind
function M.standing(who, team)
    local sum, n = 0, 0
    for _, me in mind.list do
        if me.team == team and me.e ~= who and me.e.alive and not me.gone and M.has(me) then
            sum += M.opinion(me, who)
            n += 1
        end
    end
    return if n > 0 then sum / n else 0
end
-- Die Erinnerung an ihn, die am meisten zählt
function M.of(me, who)
    local best, top, key = nil, 0.08, key_of(who)
    for _, m in me.memory or {} do
        local v = if m.who == key then math.abs(value(m)) else 0
        if v > top then
            best, top = m, v
        end
    end
    return best
end

-- Etwas Gutes oder Schlechtes, das kein Verbrechen ist. o: { whom = wem, pos, of = nur diese Mannschaft }.
-- Rückgabe: wie viele es sahen
function M.deed(by, what, o)
    deeds.get(what)
    if not world.decides or not by or not by.alive then return 0 end
    o = o or {}
    local pos, seen, n = o.pos or by.pos, 0, M.note(by, what, o.whom)
    for _, me in mind.list do
        if me.e == by or o.of and me.team ~= o.of or not M.has(me) or not M.awake(me) then continue end
        if me.e == o.whom or M.sees(me, pos) then
            M.witness(me, n)
            seen += 1
        end
    end
    emit("ai:deed", { who = by, what = what, whom = o.whom, seen = seen })
    return seen
end

-- Welcher Satz passt: zu dem, was er über ihn weiß, sonst dazu, wie er ihn findet, sonst einer für jeden
function M.line(me, who, lines, kind)
    if not lines then return nil end
    local known, like = M.of(me, who), M.opinion(me, who)
    local mood = if like >= 0.25 then "liked" elseif like <= -0.25 then "disliked" else nil
    for _, k in { known and `{kind}_{known.what}` or kind, mood and `{kind}_{mood}` or kind, kind } do
        local l = lines[k]
        if type(l) == "table" and #l > 0 then return l[math.random(1, #l)] end
        if type(l) == "string" then return l end
    end
    return nil
end

return M
