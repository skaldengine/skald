-- Ehrentafel am Ende einer Partie: die drei Besten und wer sich sonst hervorgetan hat. Gezählt wird, wo entschieden
-- wird, das Ergebnis liegt in `game.s.honours` = { top = { Schlüssel }, list = { { what, key, n } } }.
-- Beschreibung in docs/en/matches.md#on-the-screen
local shooter = require("skald/shooter")
local match = require("skald/match")
local H = {
    -- what, das Mindeste, Wert. Eigene dürfen dazu, ihre Aufschrift kommt nach `board.honour`
    list = {
        { "kills", 3, function(p) return p.kills end },
        { "goal", 5, function(p, _, g) return if g.mode.needs then p.points - p.kills else 0 end },
        { "damage", 150, function(p) return p.damage end },
        { "run", 3, function(_, t) return t.run end },
        { "heads", 2, function(_, t) return t.heads end },
        { "far", 20, function(_, t) return t.far end },
        { "assists", 2, function(p) return p.assists end },
    },
    -- So viele Auszeichnungen höchstens, und so viele für einen
    most = 5, each = 2,
}
local tally = {}
local function of(p)
    local t = tally[p.key]
    if not t then
        t = { run = 0, heads = 0, far = 0 }
        tally[p.key] = t
    end
    return t
end
local function better(a, b)
    local x, y = a.points + a.kills, b.points + b.kills
    if x ~= y then return x > y end
    if a.damage ~= b.damage then return a.damage > b.damage end
    return a.n < b.n
end
function H.make(g)
    local all, top, list, got = table.clone(g.players), {}, {}, {}
    table.sort(all, better)
    for i = 1, math.min(3, #all) do
        if all[i].points + all[i].kills > 0 then table.insert(top, all[i].key) end
    end
    for _, h in H.list do
        local best, most = nil, 0
        for _, p in all do
            local n = h[3](p, of(p), g)
            if n < h[2] then continue end
            if not best or n > most or n == most and (got[p.key] or 0) < (got[best.key] or 0) then
                best, most = p, n
            end
        end
        if best and #list < H.most and (got[best.key] or 0) < H.each then
            got[best.key] = (got[best.key] or 0) + 1
            table.insert(list, { what = h[1], key = best.key, n = math.floor(most) })
        end
    end
    return { top = top, list = list }
end

local function now() return shooter.decides and match.now or nil end
on("match:kill", function(ev)
    local g = now()
    local by = g and g.s.phase == "live" and ev.by
    if not by or by == ev.p then return end
    local t = of(by)
    t.run = math.max(t.run, by.streak)
    t.far = math.max(t.far, ev.dist or 0)
    if ev.zone == "head" then t.heads += 1 end
end)
on("match:leave", function(ev) tally[ev.p.key] = nil end)
on("match:win", function(ev)
    local g = now()
    if g and ev.over then g.s.honours = H.make(g) end
end)
on("match:phase", function(ev)
    local g = now()
    if not g or not (ev.phase == "warmup" or ev.phase == "freeze" and ev.round == 1) then return end
    tally = {}
    g.s.honours = nil
end)

return H
