-- Absprache im Trupp. Zweimal in der Sekunde sieht jeder nach, wie es um seine Leute steht, und verteilt Aufgaben:
--   "press" drängt von vorn, "flank" geht außen herum, "cover" schießt, damit andere vorankommen, "hold" wartet.
-- Wer sucht, bekommt eine eigene Richtung. Fallen zu viele, zieht sich der Rest zum Sammelpunkt zurück.
-- Im Trupp: ai.squad("yard", { flankers = 1, morale = 0.4, rally = v3(…), regroup = 15 })
local mind = require("skald/ai/mind")
local squad = require("skald/ai/squad")
local T = { next = 0 }

local function by_id(a, b) return a.e.id < b.e.id end
local function fit(m) return m.e.alive and not m.gone and not m.asleep end

-- Was man dabei ruft. Ein Spiel hängt Stimmen oder Untertitel daran: on("ai:say", …)
function T.say(me, what)
    emit("ai:say", { me = me, who = me.e, what = what })
end

local function give(m, role, side)
    if m.role == role and m.side == side then return end
    m.role, m.side = role, side
    m:note("role", role or "none", if not side then "" elseif side < 0 then "left" else "right")
    if role == "flank" then
        T.say(m, if side < 0 then "flank left" else "flank right")
    elseif role == "cover" then
        T.say(m, "cover")
    end
end

local function middle(list)
    local sum = v3()
    for _, m in list do
        sum += m.e.pos
    end
    return sum / #list
end
local function names(list)
    local out = {}
    for _, m in list do
        table.insert(out, m.e.id)
    end
    return table.concat(out, " ")
end

-- Der Gegner, gegen den die meisten kämpfen
local function main_foe(list)
    local count, foe, most = {}, nil, 0
    for _, m in list do
        local id = m.foe.who.id
        count[id] = (count[id] or 0) + 1
        if count[id] > most then
            foe, most = m.foe, count[id]
        end
    end
    return foe
end

-- Auf welcher Seite steht er schon? Wer genau davor steht, geht dorthin, wo noch keiner ist
local function side_of(m, foe, front, taken)
    local a = wrap(yaw_to(foe.pos, m.e.pos) - front)
    if taken then return -taken end
    if math.abs(a) < 10 then return if m.e.id % 2 == 0 then 1 else -1 end
    return if a < 0 then -1 else 1
end

local function fight(s, list)
    local foe = main_foe(list)
    local key = `{foe.who.id}: {names(list)}`
    if s.plan == key and time.now < (s.again or 0) then return end
    s.plan, s.again = key, time.now + rand(4, 7)
    local close, far = {}, {}
    for _, m in list do
        if m.foe.who ~= foe.who then
            give(m, nil)
        elseif m.ranged then
            table.insert(far, m)
        else
            table.insert(close, m)
        end
    end
    local front = yaw_to(foe.pos, middle(list))
    for _, m in list do
        m.front = front
    end
    table.sort(close, function(a, b)
        local x, y = dist(a.e.pos, foe.pos), dist(b.e.pos, foe.pos)
        if x ~= y then return x < y end
        return by_id(a, b)
    end)
    local wings = math.min(s.o.flankers or 1, #close - 1)
    local press = math.max(1, math.min(squad.limit.melee or 2, #close - wings))
    local taken
    for k, m in close do
        if k <= press then
            give(m, "press")
        elseif k <= press + wings then
            taken = side_of(m, foe, front, taken)
            give(m, "flank", taken)
        else
            give(m, "hold")
        end
    end
    -- Schützen: Kämpft jemand vorn, geben alle Deckung. Sonst läuft immer einer, während die anderen schießen
    table.sort(far, by_id)
    s.turn = (s.turn or 0) + 1
    for k, m in far do
        if #close == 0 and #far > 1 and k == s.turn % #far + 1 and not m.stay then
            give(m, "flank", side_of(m, foe, front))
        else
            give(m, if #far + #close > 1 then "cover" else nil)
        end
    end
end

-- Jeder in eine andere Richtung, einer dorthin, wohin er zuletzt lief
local function search(s, list)
    local key = "search " .. names(list)
    if s.plan == key then return end
    s.plan = key
    local foe = list[1].foe
    if not foe then return end
    local way = flat(foe.vel)
    local base = if vector.magnitude(way) > 0.3
        then yaw_to(v3(), way)
        else yaw_to(middle(list), foe.pos)
    for k, m in list do
        give(m, nil)
        m.sector = if #list > 1 then base + (k - 1) * 360 / #list else nil
    end
    T.say(list[1], "spread out")
end

-- Wie viele stehen noch? Unter `morale` weichen sie, bis sie sich gesammelt haben
local function hearts(s, alive, fighting)
    if s.broken and time.now > s.broken then
        s.broken, s.had = nil, alive
    end
    local least = s.o.morale or 0
    if least <= 0 or s.broken or not fighting or alive == 0 then return end
    if alive < s.had and alive / s.had <= least then
        s.broken = time.now + (s.o.regroup or 15)
        T.say(fighting, "fall back")
        emit("ai:broken", { squad = s, me = fighting, who = fighting.e })
    end
end

local function plan(s)
    local alive, fighters, seekers = 0, {}, {}
    for _, m in s.list do
        if fit(m) then
            alive += 1
            if m.level == "combat" and m.foe then
                table.insert(fighters, m)
            elseif m.level == "searching" and m.foe then
                table.insert(seekers, m)
            elseif m.role or m.sector then
                give(m, nil)
                m.sector = nil
            end
        end
    end
    hearts(s, alive, fighters[1])
    if #fighters > 0 then
        fight(s, fighters)
    elseif #seekers > 0 then
        table.sort(seekers, by_id)
        search(s, seekers)
    else
        s.plan = nil
    end
end

function T.update()
    if time.now < T.next then return end
    T.next = time.now + 0.5
    for _, name in T.names() do
        local s = squad.all[name]
        if #s.list > 0 then plan(s) end
    end
end
-- Immer in derselben Reihenfolge, sonst verliefe jeder Lauf anders
function T.names()
    local out = {}
    for name in squad.all do
        table.insert(out, name)
    end
    table.sort(out)
    return out
end

-- Alle derselben Mannschaft im Umkreis erfahren, wo er ist. Rückgabe: wie viele es waren
function T.alarm(me, radius)
    local foe, n = me.foe, 0
    if not foe then return 0 end
    for _, m in mind.list do
        if m ~= me and fit(m) and m.team == me.team and dist(m.e.pos, me.e.pos) < radius then
            m.e:tell(foe.who, foe.pos, 1)
            n += 1
        end
    end
    return n
end

return T
