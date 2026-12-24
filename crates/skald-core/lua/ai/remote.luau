-- Wer weit weg ist, lebt weiter, ohne dass sein Körper etwas kostet: Mit `far = 200` in seinen Angaben verschwindet er
-- in dieser Entfernung von jeder Kamera, und es wird nur noch gerechnet, wo er nach seinem Tageslauf wäre. Kommt jemand
-- näher, steht er genau dort und macht weiter. Ebenso am Anfang der Szene, wenn seine Zone wiederkommt, und wenn
-- jemand die Uhr vorstellt.
local mind = require("skald/ai/mind")
local spots = require("skald/ai/spots")
local body = require("skald/ai/spots/body")
local R = {}

-- So viel näher muss jemand sein, damit er aufwacht: Sonst ginge es am Rand hin und her
local NEARER = 0.85
-- So oft sieht jeder nach, so viele Wege werden dafür in einem Bild gesucht
local STEP, PATHS = 1, 2
local WALK = 1.3
local any, at, paths, leapt = false, 0, 0, nil

-- Was wäre jetzt dran? Rückgabe: Art, eigener Ort, seit wie vielen Stunden
local function aim(me)
    local shop = me.stall
    if shop and spots.between(shop.open) then
        return "tend", shop.spot, if shop.open then (spots.hour - shop.open[1]) % 24 else 24
    end
    if me.plan then return spots.now(me.plan, me) end
    return if me.route then "patrol" else nil
end
-- Der Ort dafür, und ob er dort bleibt, bis etwas anderes dran ist
local function place(me, kind, own)
    local s = own and spots.find(me, own, 500)
    if s then return s, true end
    return spots.find(me, kind), kind == "sleep"
end

-- Weg von a nach b: Ecken, Länge, und ob er nur grob ist. Ein Netz, das mitwandert, reicht nicht bis zu ihm: Dann gilt
-- der Plan des Landes, und ohne den geht er geradeaus
local function way(me, a, b)
    local costs = {}
    for _, door in me.keys or {} do
        costs[door] = 1
    end
    local p = nav:path(a, b, { costs = costs })
    local line, len = { a }, 0
    if p and p.whole then
        for _, c in p.points do
            table.insert(line, c)
        end
    end
    local rough = #line == 1
    if rough then
        for k, c in nav:outline(a, b) or {} do
            if k > 1 then table.insert(line, c) end
        end
    end
    if #line == 1 or dist(line[#line], b) > 0.5 then table.insert(line, b) end
    for k = 2, #line do
        len += dist(line[k - 1], line[k])
    end
    return line, len, rough
end
-- Wo ist er nach so vielen Metern, und wohin schaut er?
local function along(line, gone)
    for k = 2, #line do
        local a, b = line[k - 1], line[k]
        local d = dist(a, b)
        if gone < d then return a + (b - a) * (gone / d), yaw_to(a, b) end
        gone -= d
    end
    return line[#line], nil
end

-- Zwischen zwei Stellen eines groben Wegs: auf den Boden, oder auf die Brücke, wenn dort eine ist
local function stand(p)
    return v3(p.x, math.max(world:ground(p.x, p.z), world:ground(p.x, p.z, p.y + 2)), p.z)
end

-- Loslaufen zu dem, was jetzt dran ist
local function set_out(me, t, kind, own)
    t.kind, t.own, t.line, t.there, t.s, t.stays = kind, own, nil, false, nil, false
    if kind == "patrol" then
        local leg = me.data.leg
        me.data.leg = if leg and me.route[leg] then leg % #me.route + 1 else 1
        t.pos, t.yaw = me.route[me.data.leg], nil
        return
    end
    if kind then t.s, t.stays = place(me, kind, own) end
    if not t.s then
        -- Nichts frei: Er wartet, wo er ist, und fragt später noch einmal
        spots.leave(me)
        t.there, t.till = true, time.now + 15
        return
    end
    t.k = spots.vacant(t.s, me)
    spots.claim(me, t.s, t.k)
    t.pos, t.yaw = spots.seat(t.s, t.k)
    me.last_spot = t.s
end
local function arrive(me, t)
    me.e:teleport(t.pos, t.yaw)
    t.there, t.line = true, nil
    t.till = time.now + (if t.s then rand(t.s.stay[1], t.s.stay[2]) else rand(1.5, 4))
end
local function go_on(me, t)
    local kind, own = aim(me)
    -- Jemand hat die Uhr vorgestellt: Unterwegs ist er dann nicht mehr
    local skipped = t.leapt ~= spots.leapt
    t.leapt = spots.leapt
    local over = t.there and not t.stays and time.now >= t.till
    if kind ~= t.kind or own ~= t.own or over or t.s and not spots.allowed(me, t.s) then
        set_out(me, t, kind, own)
    end
    if t.there then return end
    if skipped then return arrive(me, t) end
    if not t.line then
        if paths >= PATHS then return end
        paths += 1
        t.line, t.len, t.rough = way(me, me.e.pos, t.pos)
        t.began = time.now
    end
    local gone = (time.now - t.began) * (if t.s then me.walks or WALK else 1.25)
    if gone >= t.len then
        arrive(me, t)
    else
        local p, yaw = along(t.line, gone)
        me.e:teleport(if t.rough then stand(p) else p, yaw)
    end
end

-- Darf er? Nur wer nichts vorhat als seinen Tag
local function idle(me)
    if me.level ~= "calm" or me.foe or me.chat or me.report or me.gone or me.company or me.boss or me.down then
        return false
    end
    if not me.woken or me.squad and me.squad.state ~= "calm" or me.e.going == "hopping" then return false end
    local top = me.path[1]
    return not top or top.score <= 0.5
end
local function doze(me)
    local s, c, till = me.at_spot, me.claim, me.till
    local kind, own = aim(me)
    local t = { kind = kind, own = own, there = kind == nil, till = 0, next = 0, leapt = spots.leapt }
    me.asleep = true
    me:quit()
    body.hide(me)
    me.trip = t
    me:note("choice", "far away", "only where it would be is worked out")
    if kind == "patrol" then t.pos = me.route[me.data.leg or 0] end
    if not c or not kind or kind == "patrol" then
        -- Beim ersten Mal sucht er sich etwas
        if kind and not t.pos then t.kind = "" end
        return
    end
    -- Was er gerade tat, tut er weiter
    spots.claim(me, c.s, c.k)
    t.s, t.k, t.there, t.till = c.s, c.k, s ~= nil, till or time.now + 5
    t.stays = kind == "sleep" or own ~= nil and c.s.name == own
    t.pos, t.yaw = spots.seat(c.s, c.k)
end
-- Aufwachen, wo er gerade wäre
local function wake(me)
    local t = me.trip
    me.trip, me.asleep = nil, nil
    body.show(me)
    if t.s then me.resume = { s = t.s, k = t.k, there = t.there, till = t.till } end
    me:note("choice", "comes near", "goes on where it is")
    me.next = 0
end

-- Ihn dorthin stellen, wo er zu dieser Stunde wäre, oder auf den Weg dorthin
function R.arrange(me)
    if me.trip or me.gone or me.company or not me.e.alive or not nav.ready then return end
    local kind, own, since = aim(me)
    if not kind or kind == "patrol" then return end
    me:quit()
    local s = place(me, kind, own)
    if not s then return end
    local k = spots.vacant(s, me)
    spots.claim(me, s, k)
    local pos, yaw = spots.seat(s, k)
    local gone = if spots.rate > 0 then since / spots.rate * (me.walks or WALK) else math.huge
    me.resume, me.next = { s = s, k = k, there = true, till = time.now + rand(0, s.stay[2]) }, 0
    if gone < dist(me.e.pos, pos) * 1.5 then
        local line, len, rough = way(me, me.e.pos, pos)
        if gone < len then
            pos, yaw = along(line, gone)
            if rough then pos = stand(pos) end
            me.resume.there = false
        end
    end
    me.e:teleport(pos, yaw)
end
-- Alle, die nach der Uhr leben. Am besten, während das Bild dunkel ist
function R.arrange_all()
    leapt = spots.leapt
    for _, me in mind.list do
        if (me.plan or me.stall) and me.woken and idle(me) then R.arrange(me) end
    end
end

-- Es ist auf einmal so spät, und jeder ist, wo er dann wäre
function R.skip_to(hour)
    spots.skip(hour)
    R.arrange_all()
end

-- Für einen Spielstand: Wo ist er gerade, und wie lange noch?
function R.state(me)
    local c, t = me.claim, me.trip
    local n = c and spots.number(c.s)
    if not n then return nil end
    local till = if t then t.till else me.till
    return {
        n = n, kind = c.s.kind, k = c.k, there = if t then t.there else me.at_spot ~= nil,
        left = if till then till - time.now else 0,
    }
end
function R.restore(me, a)
    local s = spots.at(a.n)
    -- Der Ort heißt heute anders, oder ein anderer war schneller
    if not s or s.kind ~= a.kind or a.k > s.places or s.used[a.k] and s.used[a.k] ~= me then return end
    spots.claim(me, s, a.k)
    me.resume = { s = s, k = a.k, there = a.there, till = time.now + a.left }
end
-- Ein neuer Kopf. recalled: Ein Spielstand weiß schon, wo er war
function R.start(me, recalled)
    if not me.o.far then return end
    any = true
    if not recalled then R.arrange(me) end
end

table.insert(mind.left, function(me)
    if not me.trip then return end
    spots.leave(me)
    me.trip, me.asleep = nil, nil
    body.show(me)
end)

-- Einmal je Bild, vor allen Köpfen. Jeder kommt etwa zweimal in der Sekunde dran
function R.update()
    if not any or not world.decides then return end
    paths = 0
    local list = mind.list
    if spots.leapt ~= leapt then
        leapt = spots.leapt
        for _, me in list do
            if me.o.far and not me.trip and me.woken and idle(me) then R.arrange(me) end
        end
    end
    for _ = 1, math.ceil(#list / 30) do
        at = at % #list + 1
        local me = list[at]
        local far = me.o.far
        if not far or not me.e.alive then continue end
        if not me.trip then
            if me.e.watched > far and idle(me) then doze(me) end
        elseif me.e.watched < far * NEARER then
            go_on(me, me.trip)
            wake(me)
        elseif time.now >= me.trip.next then
            me.trip.next = time.now + STEP
            go_on(me, me.trip)
        end
    end
end

return R
