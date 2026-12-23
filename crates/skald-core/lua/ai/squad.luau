-- Trupps: Einer sieht etwas, alle erfahren es. Und nicht alle greifen zugleich an: Wer zuschlagen will, braucht eine
-- Marke. Von jeder Art gibt es je Ziel nur wenige.
local mind = require("skald/ai/mind")
local M = { all = {}, limit = { melee = 2, ranged = 2, charge = 1 }, asks = {}, held = {} }
local Squad = {}
Squad.__index = Squad

function M.get(name)
    local s = M.all[name]
    if not s then
        s = setmetatable({ name = name, list = {}, called = 0 }, Squad)
        M.all[name] = s
    end
    return s
end

function Squad:add(me)
    me.squad = self
    -- Wer aus der Welt ist, zählt nicht mehr dazu
    for k = #self.list, 1, -1 do
        if not self.list[k].e.alive then table.remove(self.list, k) end
    end
    table.insert(self.list, me)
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
    local lead = self.list[1]
    for i, m in self.list do
        if i > 1 and m.e.alive and not m.gone then
            local k, side = math.floor(i / 2), if i % 2 == 0 then -1 else 1
            local right, back
            if type(form) == "table" then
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
    end
end

on("spotted", function(ev)
    local me = mind.of(ev.who)
    if me and me.squad then me.squad:call(me, { who = ev.by, pos = ev.pos }) end
end)

return M
