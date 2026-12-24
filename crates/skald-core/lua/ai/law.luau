-- Diebstahl und Überfall: Wer `law = 60` hat, ist Zeuge und merkt es sich. Kommt ein Zeuge dazu, zu rufen, gilt der
-- Täter bei allen Mannschaften, die ihn vorher in Ruhe ließen, als Feind, bis es verjährt.
--   ai.crime(hero, { what = "theft", of = "village" })      ai.pardon(hero)      ai.settle(hero)
local mind = require("skald/ai/mind")
local memory = require("skald/ai/memory")
local report = require("skald/ai/law/report")
local orders = require("skald/ai/companion/orders")
local who = require("skald/who")
local L = { wanted = {} }

-- Diese Mannschaft hat keine Freunde
local OUTLAW = "outlaw"
-- So weit hört man einen Zeugen rufen
local CALL = 40
-- Wann wem zuletzt ein Überfall angerechnet wurde
local last = {}

local function fit(me) return me.o.law and memory.awake(me) end
local function named(key)
    for _, p in who.all() do
        if p.e.key == key then return p.e end
    end
    return world:find(key)
end

-- Zu wem er gehört. Wer am Boden liegt, trägt es gerade nicht und bekommt es zurück, wenn er aufsteht
local function down(e)
    local me = mind.of(e)
    return me and me.down and me.down.team and me.down
end
local function team_of(e)
    local d = down(e)
    return if d then d.team else e.team
end
local function put_team(e, team)
    local d = down(e)
    if d then d.team = team else e.team = team end
end
memory.team_of = function(e)
    local w = L.wanted[e.id]
    return if w then w.was else team_of(e)
end

-- Er wird gesucht, `secs` Sekunden von jetzt an. Was er vorher war, wird er wieder
function L.want(e, secs, team, what, was)
    local w = L.wanted[e.id]
    if not w then
        w = { e = e, was = was or team_of(e), till = 0 }
        L.wanted[e.id] = w
        put_team(e, OUTLAW)
        -- Seine eigenen Leute halten zu ihm
        if w.was ~= "" then nav:friends(OUTLAW, w.was) end
    end
    w.till, w.secs, w.team, w.what = math.max(w.till, time.now + secs), secs, team, what
end
-- Den Streit mit diesen vergessen, mitten im Schlag
local function calm(me, whom)
    for _, x in whom do
        me.e:forget(x)
        if me.marks then me.marks[x.id] = nil end
        if me.target == x then me.target = nil end
        if me.foe and me.foe.who == x then
            me.foe, me.next = nil, 0
            if me.f and me.f.state == "angriff" then
                me.f:reset()
                me.e:stop(0.3)
            end
        end
    end
end
-- Er und wer ihm folgt, und die, die ihm vorher nichts taten: Alle lassen voneinander ab
local function peace(e, was)
    local side = { e }
    for _, me in orders.company(e) do
        table.insert(side, me.e)
    end
    for _, x in side do
        -- Was schon in der Luft ist, zählt nicht mehr
        last[x.id] = time.now
    end
    for _, me in mind.list do
        if not me.e.alive then continue end
        if table.find(side, me.e) then
            local others = {}
            for _, k in me.e:known() do
                if not nav:foes(me.team, k.who.team) then table.insert(others, k.who) end
            end
            calm(me, others)
        elseif not nav:foes(me.team, was) then
            calm(me, side)
        end
    end
end
-- Vergeben: Niemand sucht ihn mehr. Rückgabe: ob ihn jemand suchte
function L.pardon(e)
    local w = L.wanted[e.id]
    if not w then return false end
    L.wanted[e.id] = nil
    if e.alive then
        put_team(e, w.was)
        peace(e, w.was)
    end
    emit("ai:pardon", { who = e, what = w.what, team = w.team })
    return true
end

-- Der Zeuge ruft, und alle in der Nähe wissen es
local function raise(me, by, what, pos, n)
    L.want(by, me.o.law, me.team, what)
    emit("ai:crime", { me = me, who = me.e, by = by, what = what, pos = pos })
    -- Das Spiel darf ihn dafür gleich fortschaffen
    if not by.alive or not me.e.alive then return end
    for _, m in mind.list do
        if fit(m) and m.team == me.team and dist(m.e.pos, me.e.pos) < CALL then
            m.data.news = what
            m.e:tell(by, by.pos, 1)
            if m ~= me then memory.hear(m, me, n) end
        end
    end
end

-- Etwas Verbotenes. o: { what = "theft", pos = wo, of = wessen Mannschaft es angeht, whom = wem es geschah }. Rückgabe:
-- wie viele es sahen
function L.crime(by, o)
    if not world.decides or not by or not by.alive then return 0 end
    o = o or {}
    local pos, seen = o.pos or by.pos, {}
    for _, me in mind.list do
        local t = me.team
        if me.e == by or not fit(me) or t == "" or o.of and t ~= o.of or t == by.team then continue end
        -- Ein Feind braucht nichts anzustellen
        if nav:foes(t, by.team) and not L.wanted[by.id] then continue end
        if memory.sees(me, pos) then table.insert(seen, me) end
        -- Drei genügen, jeder weitere kostet nur
        if #seen >= 3 then break end
    end
    if #seen == 0 then return 0 end
    local what = o.what or "crime"
    local n = memory.note(by, what, o.whom)
    for _, me in seen do
        memory.witness(me, n)
    end
    go(function()
        wait(rand(0.6, 1.1))
        if not by.alive then return end
        -- Wer inzwischen liegt, ruft nicht mehr. Mit `reports` läuft er zu einem, der kämpfen kann, und erst
        -- der weiß es
        for _, me in seen do
            if fit(me) and not report.runs(me) then
                raise(me, by, what, pos, n)
                return
            end
        end
        for _, me in seen do
            if not fit(me) then continue end
            report.send(me, {
                by = by,
                what = what,
                tell = function() raise(me, by, what, pos, n) end,
                known = function() return L.wanted[by.id] ~= nil end,
            })
        end
    end)
    return #seen
end

-- Wer jemanden angreift, der ihm nichts tat, begeht einen Überfall. Für einen Begleiter steht der gerade, dem er folgt
local function assault(victim, by)
    -- Ein anderer kann ihn für denselben Treffer schon entfernt haben
    if not victim.alive then return end
    local me, mate = mind.of(victim), by and mind.of(by)
    if mate and mate.company and mate.lead and mate.lead.alive then by = mate.lead end
    if not me or not me.o.law then return end
    if not by or not by.alive or by == victim or by.height <= 0 then return end
    if by.team == "" or by.team == me.team or nav:foes(me.team, by.team) then return end
    if time.now - (last[by.id] or -9) < 3 then return end
    last[by.id] = time.now
    L.crime(by, { what = "assault", pos = victim.pos, of = me.team, whom = victim })
end
on("damage", function(ev) assault(ev.f.e, ev.by and ev.by.e) end)
on("hurt", function(ev) assault(ev.who, ev.by) end)

-- Aufgehoben, was jemandem gehört: Das Ding trägt den Namen der Mannschaft als Tag
on("picked", function(ev)
    if not ev.by or not ev.who.alive then return end
    local done = {}
    for _, me in mind.list do
        local t = me.team
        if not me.o.law or t == "" or done[t] then continue end
        done[t] = true
        if table.find(ev.who.tags, t) then L.crime(ev.by, { what = "theft", of = t }) end
    end
end)
-- Damit ist es gesühnt
on("death", function(ev) L.pardon(ev.f.e) end)
on("died", function(ev) L.pardon(ev.who) end)

-- Verbrechen, von denen in dieser Mannschaft jemand weiß und die nicht gesühnt sind. team: nil = in allen
local function owed(who, team, f)
    local key = memory.key_of(who)
    for _, me in mind.list do
        if team and me.team ~= team then continue end
        for _, m in me.memory or {} do
            local d = memory.deeds.get(m.what, true)
            if m.who == key and not m.paid and d.worth < 0 then f(m, d) end
        end
    end
end
-- Was es kostet, dass sie vergeben sind
function L.fine(who, team)
    local sum, seen = 0, {}
    owed(who, team, function(m, d)
        if not seen[m.id] then sum += d.fine end
        seen[m.id] = true
    end)
    return sum
end
-- Er hat gebüßt: Niemand sucht ihn mehr, und die Erinnerung zählt nur noch wenig. Rückgabe: was es kostete
function L.settle(who, team)
    local sum = L.fine(who, team)
    owed(who, team, function(m) m.paid = true end)
    L.pardon(who)
    return sum
end

-- Zweimal in der Sekunde: Verjährt es? Solange ihn jemand sieht, nicht
local next_look, loaded = 0, false
function L.update()
    if not loaded then
        loaded = true
        for _, w in world.restored and store._wanted or {} do
            local e = named(w.key)
            if e then
                L.want(e, w.left, w.team, w.what, w.was)
                L.wanted[e.id].secs = w.secs
            end
        end
        if store._wanted then store._wanted = nil end
    end
    if next(L.wanted) == nil or time.now < next_look then return end
    next_look = time.now + 0.5
    for _, me in mind.list do
        local f = me.foe
        local w = f and f.seen and me.o.law and L.wanted[f.who.id]
        if w then w.till = math.max(w.till, time.now + w.secs) end
    end
    local over = {}
    for id, w in L.wanted do
        if not w.e.alive then L.wanted[id] = nil elseif time.now > w.till then table.insert(over, w.e) end
    end
    for _, e in over do
        L.pardon(e)
    end
end
on("saving", function()
    -- Gleich nach dem Laden gespeichert: Dann gilt noch, was dort stand
    if not loaded then return end
    local out = {}
    for _, w in L.wanted do
        local key = w.e.alive and w.e.key
        if key then
            local left = w.till - time.now
            table.insert(out, { key = key, was = w.was, left = left, secs = w.secs, team = w.team, what = w.what })
        end
    end
    if #out > 0 then store._wanted = out end
end)
on("saved", function()
    if loaded and store._wanted then store._wanted = nil end
end)

return L
