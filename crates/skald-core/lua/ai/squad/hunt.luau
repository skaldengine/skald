-- Suche nach jemandem, der verschwand: Um die letzte Stelle liegen Bereiche, und jeder im Trupp nimmt sich einen
-- anderen. Zuerst die, in die er lief oder in die man nicht hineinsieht. Was einer im Vorbeigehen einsieht, ist für
-- alle erledigt. Ist alles abgesucht, geht es einen Ring weiter außen weiter. Wer allein sucht, macht es genauso.
local squad = require("skald/ai/squad")
local H = {}

-- Abstand der Bereiche, und wie nah man ihnen kommen muss, um sie im Vorbeigehen abzuhaken
local CELL, LOOK = 9, 6
-- Ringe am Anfang und höchstens
local FIRST, MOST = 2, 4
-- So schnell könnte er laufen
local PACE = 4.5
local EYE = v3(0, 1.5, 0)

local function add(h, ring)
    local n = math.max(ring * 6, 1)
    for k = 0, n - 1 do
        local dir = dir_of(h.way + k * 360 / n)
        local want = h.at + dir * ring * CELL
        local p = nav:spot(want)
        if not p or dist(p, want) > 4 or not nav:reach(h.at, p) then continue end
        local likely = if ring == 0 then 2 else 1 - ring * 0.2
        if ring > 0 then
            if h.runs then likely += 0.5 * math.max(0, vector.dot(dir, dir_of(h.way))) end
            -- Wo man von der letzten Stelle aus hinsieht, ist er kaum
            if not nav:sees(h.at + EYE, p + EYE) then likely += 0.4 end
        end
        table.insert(h.list, { pos = p, ring = ring, likely = likely })
    end
end
local function begin(me, heard)
    local f = me.foe
    local way = flat(f.vel)
    local runs = vector.magnitude(way) > 0.3
    local h = {
        foe = f.who.id, at = nav:spot(f.pos) or f.pos, heard = heard, runs = runs, rings = FIRST, list = {},
        way = if runs then yaw_to(v3(), way) else yaw_to(me.e.pos, f.pos),
    }
    for ring = 0, FIRST do
        add(h, ring)
    end
    -- Abseits des Netzes bleibt nur die Stelle selbst
    if #h.list == 0 then table.insert(h.list, { pos = h.at, ring = 0, likely = 1 }) end
    return h
end

-- Die Suche, an der er teilnimmt. Weiß er etwas Neueres, beginnt sie dort von vorn. nil: Er weiß gar nichts
function H.of(me)
    local f = me.foe
    if not f then return me.hunting end
    local all = if me.squad then me.squad.hunt else me.hunt or {}
    if not me.squad then me.hunt = all end
    local h, heard = all[f.who.id], time.now - f.since
    if not h or heard > h.heard + 1 and dist(f.pos, h.at) > CELL * 0.7 then
        h = begin(me, heard)
        all[f.who.id] = h
    end
    me.hunting = h
    return h
end

local function busy(a, me) return a.by ~= nil and a.by ~= me and a.by.e.alive and not a.by.gone and a.by.area == a end
-- Hat ein anderer, der auch sucht und noch frei ist, es näher?
local function nearer(me, p)
    if not me.squad then return false end
    local d = dist(me.e.pos, p)
    for _, o in me.squad:others(me) do
        if o.level == "searching" and not o.area and dist(o.e.pos, p) < d - 1.5 then return true end
    end
    return false
end
function H.drop(me)
    if me.area then me.area.by = nil end
    me.area = nil
end
-- Der beste Bereich, den niemand hat. nil: Es ist keiner übrig
function H.next(me, h)
    H.drop(me)
    local best, top = nil, -math.huge
    local here, reach = me.e.pos, 8 + PACE * (time.now - h.heard)
    for _, a in h.list do
        if a.done or busy(a, me) then continue end
        local s = a.likely - dist(a.pos, here) * 0.04
        -- So weit kam er noch gar nicht
        if dist(a.pos, h.at) > reach then s -= 0.5 end
        if a.ring == 0 and nearer(me, a.pos) then s -= 1 end
        for _, b in h.list do
            if busy(b, me) and dist(a.pos, b.pos) < CELL * 1.3 then s -= 0.2 end
        end
        if s > top then
            best, top = a, s
        end
    end
    if best then
        best.by, me.area = me, best
    end
    return best
end
-- Alles abgesucht: weiter außen, und wenn da nichts mehr ist, von vorn
function H.grow(h)
    local n = #h.list
    if h.rings < MOST then
        h.rings += 1
        add(h, h.rings)
    end
    if #h.list > n then return end
    for _, a in h.list do
        a.done = nil
    end
end

-- Wohin in diesem Bereich? Hinter das, was ihm die Sicht nimmt
function H.place(me, a)
    if a.ring == 0 then return a.pos end
    local here = me.e.pos
    local list = me:seek({
        at = a.pos, radius = CELL * 0.6, step = 2, from = here, cover = { here, 0.6 }, path = 0.5, count = 1,
    })
    return list[1] and list[1].pos or a.pos
end

-- Was er im Gehen einsieht, muss niemand mehr absuchen
local function look(me, h)
    local e = me.e
    for _, a in h.list do
        if a.done or a == me.area then continue end
        local d = dist(a.pos, e.pos)
        if d > LOOK or d > 2.5 and math.abs(wrap(yaw_to(e.pos, a.pos) - e.yaw)) > 60 then continue end
        if nav:sees(e.pos + EYE, a.pos + EYE * 0.6) then a.done = time.now end
    end
end
-- Hingehen, bis er da ist oder ein anderer den Bereich schon eingesehen hat
function H.walk(me, h, a, p, speed)
    local e = me.e
    e:go_to(p, { speed = speed, near = 0.8 })
    local till = time.now + 20
    while time.now < till and not a.done do
        wait(0.3)
        look(me, h)
        local g = e.going
        if g == nil or g == "there" or g == "blocked" or g == "stuck" then break end
    end
end
function H.finish(me, a)
    if not a.done and me.squad then squad.say(me, "clear", { pos = a.pos, quiet = 5 }) end
    a.done = a.done or time.now
    H.drop(me)
end

-- Wie viele Bereiche sind erledigt, und wie viele gibt es?
function H.count(h)
    local n = 0
    for _, a in h.list do
        if a.done then n += 1 end
    end
    return n, #h.list
end

return H
