-- Orte, an denen man etwas tun kann: sitzen, arbeiten, reden, Wache stehen. Sie stehen als [[nav.spot]] in der Szene.
-- Wer einen benutzt, belegt einen Platz daran, bis er geht. Die Uhr, nach der alle leben, ist dieselbe Tabelle.
local M = require("skald/ai/spots/clock")
local plan = require("skald/ai/spots/plan")
local body = require("skald/ai/spots/body")
local doors = require("skald/ai/spots/doors")
M.list = nil
M.now = plan.now

local function load()
    if not M.list then
        M.list = {}
        if nav.ready then
            for _, s in nav:spots() do
                M.add(s)
            end
        end
    end
    return M.list
end

-- s = { kind, pos, yaw, clip, begin, finish, tool, bone, places, ring, stay = {von, bis}, open = {von, bis},
-- only = {…}, inside, tags, use = function(me, spot) }
function M.add(s)
    M.list = M.list or {}
    s.places, s.ring = s.places or 1, s.ring or 0
    s.stay = s.stay or { 6, 16 }
    s.used = {}
    if s.inside then s.roof = true end
    table.insert(M.list, s)
    return s
end

-- Platz k im Kreis um den Ort, das Gesicht zur Mitte
function M.seat(s, k)
    if s.ring <= 0 then return s.pos, s.yaw or 0 end
    local a = (s.yaw or 0) + (k - 1) * 360 / s.places
    return s.pos + dir_of(a) * s.ring, a + 180
end

local function free(s, me)
    for k = 1, s.places do
        local u = s.used[k]
        if not u or u == me or not u.e.alive or u.gone then return k end
    end
    return nil
end
M.vacant = free

-- Hat er offen, und darf dieser hierher?
function M.allowed(me, s)
    if s.open and not M.between(s.open) then return false end
    local o = s.only
    if not o or #o == 0 then return true end
    return table.find(o, me.e.name) ~= nil or table.find(o, me.kind) ~= nil or table.find(o, me.team) ~= nil
end

-- Nächster freier Ort dieser Art, nil = jeder Art. Der zuletzt benutzte kommt hinten dran. good(s): Taugt er?
function M.find(me, kind, far, good)
    local best, score
    for _, s in load() do
        local fits = kind == nil or s.kind == kind or s.name == kind
        if fits and free(s, me) and M.allowed(me, s) and (not good or good(s)) then
            local d = dist(s.pos, me.e.pos)
            if s == me.last_spot then d += 25 end
            -- Zu zweit redet es sich besser
            local mates = 0
            for _, u in s.used do
                if u ~= me then mates += 1 end
            end
            if s.places > 1 and mates > 0 then d -= 12 end
            if d < (far or 80) and (not score or d < score) then
                best, score = s, d
            end
        end
    end
    return best
end

-- Der Ort mit diesem Namen
function M.named(name)
    for _, s in load() do
        if s.name == name then return s end
    end
    return nil
end
-- Für einen Spielstand: der wievielte ist es, und welcher ist der wievielte?
function M.number(s) return table.find(load(), s) end
function M.at(n) return load()[n] end

-- Steht ein Dach darüber? Dächer laufen nicht weg, aber manches kommt erst mit seiner Zone
function M.roofed(s)
    if not s.roof and time.now >= (s.looked or 0) then
        s.roof, s.looked = not nav:sees(s.pos + UP * 1.9, s.pos + UP * 30), time.now + 30
    end
    return s.roof
end

-- Platz k belegen. Was er vorher hatte, ist wieder frei
function M.claim(me, s, k)
    M.leave(me)
    s.used[k] = me
    me.claim = { s = s, k = k }
end
function M.leave(me)
    local c = me.claim
    if c then
        me.claim = nil
        if c.s.used[c.k] == me then c.s.used[c.k] = nil end
    end
    local s = me.at_spot
    if s then
        me.at_spot, me.till = nil, nil
        body.drop(me)
        if not me.asleep then body.show(me) end
        emit("ai:spot", { me = me, who = me.e, spot = s, on = false })
        if me.e.alive and not me.gone then
            me.e:stop(0.4)
            me.e:look(nil)
        end
    end
end

-- Bleiben, bis es Zeit ist zu gehen
local function stay(me, s, o, till)
    till = till or time.now + rand(o.stay and o.stay[1] or s.stay[1], o.stay and o.stay[2] or s.stay[2])
    me.till = till
    while not s.open or M.between(s.open) do
        if o.keep then
            if not o.keep() then break end
        elseif time.now >= till or o.over and o.over() then
            break
        end
        -- Beim Reden den ansehen, der gegenüber steht
        if s.places > 1 and not s.inside then
            local other
            for _, u in s.used do
                if u ~= me and u.at_spot == s then other = u end
            end
            me.e:look(other and other.e)
        end
        wait(1)
    end
end

-- Hingehen, hinsetzen, bleiben. Läuft in einem Ablauf. true, wenn alles klappte. o.use: was er dort tut. o.keep: So
-- lange das true ergibt, bleibt er, statt so lange, wie der Ort es sagt. o.over: Ergibt das true, geht er früher
function M.use(me, s, o)
    o = o or {}
    -- Als niemand hinsah, war er schon auf dem Weg dorthin oder dort: `skald/ai/remote`
    local back = me.resume
    me.resume = nil
    if back and back.s ~= s then back = nil end
    local k = back and back.k or free(s, me)
    if not k then return false end
    M.claim(me, s, k)
    local pos, yaw = M.seat(s, k)
    local there = back ~= nil and back.there == true and dist(flat(me.e.pos), flat(pos)) < 1.5
    if there then
        me.e.yaw = yaw
    elseif not me:reach(pos, { speed = o.speed or 1.3, yaw = yaw, near = 0.12, hold = true }, o.max or 90) then
        me.last_spot = s
        M.leave(me)
        return false
    end
    -- Wer unterwegs aufgehalten wurde, geht danach weiter dorthin
    me.at_spot, me.last_spot = s, s
    emit("ai:spot", { me = me, who = me.e, spot = s, on = true })
    local left = 1.5
    while left > 0 and math.abs(wrap(yaw - me.e.yaw)) >= 6 do
        left -= wait(0)
    end
    body.begin(me, s, there)
    local use = o.use or s.use
    if use then use(me, s) else stay(me, s, o, there and back.till) end
    body.finish(me, s)
    M.leave(me)
    return true
end

-- Einmal je Bild: die Uhr, und was nach ihr auf und zu geht
function M.update(dt)
    M.tick(dt)
    doors.update()
end

return M
