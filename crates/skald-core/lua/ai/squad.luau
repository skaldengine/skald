-- Trupps: Einer sieht etwas, alle erfahren es. Und nicht alle greifen zugleich an: Wer zuschlagen will, braucht eine
-- Marke. Von jeder Art gibt es je Ziel nur wenige.
local mind = require("skald/ai/mind")
-- gap: Sekunden zwischen den Schlägen zweier Angreifer gegen denselben, damit man beiden ausweichen kann
local M = {
    all = {}, limit = { melee = 2, ranged = 2, charge = 1 }, gap = { melee = 0.6, ranged = 0.5 }, asks = {}, held = {},
    last = {},
}
local Squad = {}
Squad.__index = Squad

-- o: wie er sich abspricht, siehe `skald/ai/tactics`
function M.get(name, o)
    local s = M.all[name]
    if not s then
        s = setmetatable({ name = name, list = {}, called = 0, o = {}, had = 0 }, Squad)
        M.all[name] = s
    end
    for k, v in o or {} do
        s.o[k] = v
    end
    return s
end

function Squad:add(me)
    if me.squad == self then return end
    if me.squad then me.squad:leave(me) end
    me.squad = self
    -- Von den Alten steht keiner mehr: Die Neuen fangen ohne deren Verluste an
    if not self:lead() then self.had, self.broken, self.plan = 0, nil, nil end
    self.had += 1
    table.insert(self.list, me)
end

function Squad:leave(me)
    local i = table.find(self.list, me)
    if i then table.remove(self.list, i) end
    -- Wer fiel, zählt weiter als Verlust, wer geht, nicht
    if not me.gone then self.had -= 1 end
    me.squad, me.role, me.side, me.sector = nil, nil, nil, nil
    M.free(me)
end

-- Der Erste, der noch lebt, führt
function Squad:lead()
    for _, m in self.list do
        if m.e.alive and not m.gone then return m end
    end
    return nil
end

function Squad:others(me)
    local out = {}
    for _, o in self.list do
        if o ~= me and o.e.alive and not o.gone then table.insert(out, o) end
    end
    return out
end

-- Orte aller anderen, für nav:seek { apart = … }
function Squad:places(me)
    local out = {}
    for _, o in self:others(me) do
        table.insert(out, o.e.pos)
    end
    return out
end

-- Rufen: Wer in Hörweite ist, weiß danach Bescheid. Braucht einen Moment, wie im Leben.
function Squad:call(me, foe, radius)
    if time.now < self.called then return end
    self.called = time.now + 4
    local at, from = foe.pos, me.e.pos
    emit("ai:call", { me = me, who = me.e, foe = foe.who, squad = self })
    go(function()
        wait(rand(0.35, 0.6))
        for _, o in self:others(me) do
            if o.e.alive and dist(o.e.pos, from) < (radius or 30) then
                wait(rand(0.05, 0.25))
                if o.e.alive and not o.gone and foe.who.alive then o.e:tell(foe.who, at, 1) end
            end
        end
    end)
end

-- Reihe und Glied: Alle folgen dem ersten. form: "column", "line", "wedge" oder eigene Plätze { {rechts, dahinter} … }
function Squad:formation(form, o)
    o = o or {}
    local gap = o.gap or 1.5
    local lead = self:lead()
    local i = 1
    for _, m in self.list do
        if m ~= lead and m.e.alive and not m.gone then
            i += 1
            local k, side = math.floor(i / 2), if i % 2 == 0 then -1 else 1
            local right, back
            if type(form) == "table" and form[i - 1] then
                right, back = form[i - 1][1], form[i - 1][2]
            elseif form == "line" then
                right, back = side * k * gap, 0.01
            elseif form == "wedge" then
                right, back = side * k * gap, k * gap
            else
                right, back = (o.wide or 0) * side, if o.wide then k * gap else (i - 1) * gap
            end
            m.e:go_to({ lead.e, right = right, back = back }, { speed = o.speed or 2.4, near = 0.3 })
        end
    end
end

-- Marken ---------------------------------------------------------------------
-- Um eine bitten. true, sobald und solange er sie hat. `prio`: höher kommt eher dran
function M.ask(me, foe, kind, prio)
    local h = M.held[foe.id]
    local mine = h and h[me]
    if mine and mine.kind == kind then
        mine.till = time.now + 1.2
        return true
    end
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
    local function due()
        local l = M.last[key]
        return not l or l.by == me or time.now - l.t >= (M.gap[kind] or 0)
    end
    if not due() then wait_for(due, 3) end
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

-- Freie Marken an die geben, die am besten stehen und am längsten warten
function M.update()
    for key, l in M.last do
        if time.now - l.t > 5 then M.last[key] = nil end
    end
    for id, asks in M.asks do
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
                held[r.me] = { kind = k, till = time.now + 1.2 }
                r.me.token = k
                asks[r.me] = nil
            end
        end
        if next(held) == nil and next(asks) == nil then
            M.asks[id], M.held[id] = nil, nil
        end
    end
end

-- Wer geht, gibt seine Marken zurück
table.insert(mind.left, function(me)
    if me.squad then me.squad:leave(me) else M.free(me) end
end)

on("spotted", function(ev)
    local me = mind.of(ev.who)
    -- Eine Leiche zu sehen, ist kein Grund zu rufen
    if mind.dead and mind.dead(ev.by) then return end
    if me and me.squad then me.squad:call(me, { who = ev.by, pos = ev.pos }) end
end)

return M
