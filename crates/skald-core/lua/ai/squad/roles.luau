-- Aufgaben im Trupp. Wer am besten steht, bekommt sie, und zu jeder steht in `me.task`, warum:
--   "press"    bindet den Gegner von vorn        "flank"    geht außen herum
--   "cover"    schießt, damit andere vorankommen "advance"  rückt von Deckung zu Deckung nach
--   "hold"     wartet, bis vorn Platz ist        "withdraw" fällt zurück, solange andere schießen
-- Schützen laufen immer nur einer nach dem anderen. Mit `together` schlägt niemand zu, bevor die Flanke steht.
local squad = require("skald/ai/squad")
local R = {}

-- So lange warten sie höchstens auf die Flanke, und so lange danach nicht noch einmal
local WAIT, AGAIN = 7, 20
-- Näher als so kommt der Gegner nur, wenn er selbst angreift
local TOUCH = 2
-- So viel weiter als erlaubt muss jemand stehen, damit sich das Nachrücken lohnt
local WORTH = 3

local function by_id(a, b) return a.e.id < b.e.id end
local function names(list)
    local out = {}
    for _, m in list do
        table.insert(out, if m.e.name ~= "" then m.e.name else m.e.model)
    end
    return table.concat(out, ", ")
end
local function keys(list)
    local out = {}
    for _, m in list do
        table.insert(out, m.e.id)
    end
    return table.concat(out, " ")
end
R.names, R.keys = names, keys

local CALLS = { cover = "cover", advance = "moving up" }
function R.give(m, role, side, why)
    m.task = why
    if m.role == role and m.side == side then return end
    m.role, m.side = role, side
    local way = if not side then nil elseif side < 0 then "left" else "right"
    m:note("role", role or "none", way or why or "")
    if role == "flank" then squad.say(m, "flank " .. way) elseif CALLS[role] then squad.say(m, CALLS[role]) end
end
local give = R.give

local function middle(list)
    local sum = v3()
    for _, m in list do
        sum += m.e.pos
    end
    return sum / #list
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

-- Nahkampf: So viele drängen, wie zuschlagen dürfen, die nächsten gehen herum, der Rest wartet
local function blades(s, close, foe, front)
    table.sort(close, function(a, b)
        local x, y = dist(a.e.pos, foe.pos), dist(b.e.pos, foe.pos)
        if x ~= y then return x < y end
        return by_id(a, b)
    end)
    local wings = math.max(0, math.min(s.o.flankers or 1, #close - 1))
    local press = math.max(1, math.min(squad.limit.melee or 2, #close - wings))
    local taken
    for k, m in close do
        if k <= press then
            give(m, "press", nil, "is closest and keeps the enemy busy")
        elseif k <= press + wings then
            taken = side_of(m, foe, front, taken)
            give(m, "flank", taken, "goes around while others press")
        else
            give(m, "hold", nil, "waits for room at the front")
        end
    end
    if s.o.together and wings > 0 and time.now > (s.waited or -math.huge) + AGAIN then
        s.waited, s.wait = time.now, time.now + WAIT
    end
end

-- Wer läuft als Nächster? Erst, wer noch nachrücken kann: am längsten nicht dran, dann am weitesten hinten
local function mover(s, far, close, foe)
    local can, up = {}, nil
    for _, m in far do
        if not m.stay then table.insert(can, m) end
    end
    if #far + close < 2 or #can == 0 then return nil end
    local least = s.o.advance or 0
    if least > 0 then
        for _, m in can do
            local d = dist(m.e.pos, foe.pos)
            if d < least + WORTH then continue end
            local a, b = m.bound or 0, up and up.bound or 0
            if not up or a < b or a == b and d > dist(up.e.pos, foe.pos) then up = m end
        end
        if up then
            up.bound = time.now
            return up, "advance"
        end
    end
    -- Kämpft jemand vorn, geben alle anderen Deckung
    if close > 0 then return nil end
    return can[s.turn % #can + 1], "flank"
end
local function bows(s, far, close, foe, front)
    table.sort(far, by_id)
    s.turn = (s.turn or 0) + 1
    local goes, role = mover(s, far, close, foe)
    for _, m in far do
        if m == goes then
            local side = if role == "flank" then side_of(m, foe, front) else nil
            give(m, role, side, "its turn to move, the others shoot")
        elseif #far + close > 1 then
            give(m, "cover", nil, if goes then "covers " .. names({ goes }) else "keeps the enemy busy")
        else
            give(m, nil, nil, "is alone")
        end
    end
end

-- Alle warten, bis die Flanke steht. Es geht los, wenn sie da ist, zu lange braucht, oder der Gegner selbst kommt
local function release(s, foe, list)
    if not s.wait then return end
    local open, near = false, false
    for _, m in list do
        if m.ranged or not m.role then continue end
        if m.role == "flank" and m.front and math.abs(wrap(yaw_to(foe.pos, m.e.pos) - m.front)) < 60 then
            open = true
        end
        near = near or dist(m.e.pos, foe.pos) < TOUCH
    end
    if open and not near and time.now < s.wait then return end
    s.wait = nil
    squad.say(list[1], "now")
end

function R.fight(s, list)
    local foe = main_foe(list)
    release(s, foe, list)
    local key = `{foe.who.id}: {keys(list)}`
    if s.plan == key and time.now < (s.again or 0) then return foe end
    s.plan, s.again = key, time.now + rand(4, 7)
    local close, far = {}, {}
    for _, m in list do
        if m.foe.who ~= foe.who then
            give(m, nil, nil, "has an enemy of its own")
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
    if #close > 0 then blades(s, close, foe, front) end
    if #far > 0 then bows(s, far, #close, foe, front) end
    return foe
end

-- Zurück zum Sammelpunkt, und nicht alle auf einmal: Von den Schützen deckt immer die eine Hälfte die andere
function R.withdraw(s, list)
    s.wait = nil
    if time.now >= (s.swap or 0) then
        s.swap, s.second = time.now + rand(3.5, 5), not s.second
    end
    local far = {}
    for _, m in list do
        if m.ranged and m.foe and m.level == "combat" and m.back ~= s.broken then
            table.insert(far, m)
        else
            give(m, "withdraw", nil, "falls back to the others")
        end
    end
    table.sort(far, by_id)
    for k, m in far do
        local covers = (k % 2 == 0) == s.second
        -- Der Letzte deckt nur, solange die anderen noch laufen
        if #far == 1 then covers = #list > 1 and time.now < s.shaken + 5 end
        if covers then
            give(m, "cover", nil, "shoots while the others fall back")
        else
            give(m, "withdraw", nil, "falls back while the others shoot")
        end
    end
end

-- Jeder sucht woanders, siehe `skald/ai/squad/hunt`
function R.search(s, list)
    local key = "search " .. keys(list)
    if s.plan == key then return end
    s.plan, s.wait = key, nil
    for _, m in list do
        give(m, nil, nil, "searches an area of its own")
    end
    if #list > 1 then squad.say(list[1], "spread out") end
end

return R
