-- Marken: Nicht alle greifen zugleich an. Wer zuschlagen will, braucht eine, und von jeder Art gibt es je Ziel nur
-- wenige. Ein Trupp, der auf seine Flanke wartet, bekommt so lange keine.
-- gap: Sekunden zwischen den Schlägen zweier Angreifer gegen denselben, damit man beiden ausweichen kann
local M = {
    limit = { melee = 2, ranged = 2, charge = 1 }, gap = { melee = 0.6, ranged = 0.5 }, asks = {}, held = {}, last = {},
}
-- Öfter als so werden keine vergeben: Gefragt wird auch nur ein paar Mal in der Sekunde
local EACH = 0.1
local due = 0

-- Wartet sein Trupp noch, bis alle an ihrem Platz sind? Siehe `skald/ai/squad/roles`
local function waits(me)
    local s = me.squad
    return s ~= nil and s.wait ~= nil and time.now < s.wait
end
-- Warum er nicht darf
function M.why(me) return if waits(me) then "waits until everybody is in place" else "waits for a turn" end

-- Wer weit weg ist, denkt seltener nach und darf sie deshalb länger behalten, ohne nachzufragen
local function till(me) return time.now + math.max(1.2, (me.pause or 0) * 1.6) end

-- Um eine bitten. true, sobald und solange er sie hat. `prio`: höher kommt eher dran
function M.ask(me, foe, kind, prio)
    local h = M.held[foe.id]
    local mine = h and h[me]
    if mine and mine.kind == kind then
        mine.till = till(me)
        return true
    end
    if waits(me) then return false end
    M.asks[foe.id] = M.asks[foe.id] or {}
    local old = M.asks[foe.id][me]
    M.asks[foe.id][me] = { kind = kind, prio = prio or 0, first = old and old.first or time.now, t = time.now }
    return false
end

-- Er ist mitten im Schlag: Die Marke bleibt seine, bis er sie mit `free` zurückgibt, auch wenn es länger dauert
function M.hold(me)
    for _, h in M.held do
        if h[me] then h[me].till = math.huge end
    end
end
-- Dieser Angriff zählt. Wer danach kommt, wartet `gap`
function M.struck(me, foe, kind) M.last[`{foe.id} {kind}`] = { by = me, t = time.now } end
-- Warten, bis der Schlag eines anderen lange genug her ist. Läuft in einem Ablauf
function M.space(me, foe, kind)
    local key = `{foe.id} {kind}`
    local function free()
        local l = M.last[key]
        return not l or l.by == me or time.now - l.t >= (M.gap[kind] or 0)
    end
    if not free() then wait_for(free, 3) end
    M.struck(me, foe, kind)
end

function M.free(me)
    me.token = nil
    for _, h in M.held do
        h[me] = nil
    end
    for _, a in M.asks do
        a[me] = nil
    end
end

local function hand_out(id, asks)
    local held = M.held[id] or {}
    M.held[id] = held
    local n = {}
    for me, h in held do
        if h.till < time.now or not me.e.alive or me.gone then
            held[me] = nil
            me.token = nil
        else
            n[h.kind] = (n[h.kind] or 0) + 1
        end
    end
    local list = {}
    for me, a in asks do
        if time.now - a.t > 0.6 or not me.e.alive or me.gone then
            asks[me] = nil
        else
            table.insert(list, { me = me, a = a, p = a.prio + (time.now - a.first) * 0.25 })
        end
    end
    table.sort(list, function(a, b)
        if a.p ~= b.p then return a.p > b.p end
        return a.me.e.id < b.me.e.id
    end)
    for _, r in list do
        local k = r.a.kind
        if (n[k] or 0) < (M.limit[k] or 1) then
            n[k] = (n[k] or 0) + 1
            held[r.me] = { kind = k, till = till(r.me) }
            r.me.token = k
            asks[r.me] = nil
        end
    end
    if next(held) == nil and next(asks) == nil then
        M.asks[id], M.held[id] = nil, nil
    end
end

-- Freie Marken an die geben, die am besten stehen und am längsten warten
function M.update()
    if time.now < due then return end
    due = time.now + EACH
    for key, l in M.last do
        if time.now - l.t > 5 then M.last[key] = nil end
    end
    for id, asks in M.asks do
        hand_out(id, asks)
    end
end

return M
