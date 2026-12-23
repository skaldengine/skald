-- Begleiter: folgt jemandem, kämpft an seiner Seite, wartet, wenn man es ihm sagt, geht aus dem Weg und lässt sich
-- heilen. Befehle stehen in `companion/orders`, was passiert, wenn er fällt, in `companion/down`.
local frame = require("skald/ai/frame")
local tactics = require("skald/ai/tactics")
local orders = require("skald/ai/companion/orders")
local down = require("skald/ai/companion/down")
local arms = require("skald/ai/companion/arms")
local who = require("skald/who")

-- Steht der Anführer, genügt es, so nah zu sein. Erst weiter weg als LOOSE geht er ihm nach
local CLOSE, LOOSE = 3.2, 5.5
-- So lange findet er keinen Weg, bevor er hinter dem Anführer auftaucht
local CUT_OFF = 5

local function pace(e) return vector.magnitude(orders.vel(e)) end
local function lead_of(me)
    local l = me.lead
    return if l and l.alive then l else nil
end

-- Sieht gerade ein Spieler dorthin? Gemeint ist seine Kamera, die hinter ihm steht
local function unseen(p)
    for _, w in who.all() do
        local eye = w.e.pos + UP * 1.6
        local way = flat(p - eye)
        local far = vector.magnitude(way)
        if far < 5 then return false end
        local ahead = vector.dot(way, dir_of(w.yaw or w.e.yaw)) / far
        if ahead > -0.5 and nav:sees(eye, p + UP) then return false end
    end
    return true
end
-- Zu weit zurück: Dort auftauchen, wo niemand hinsieht
local function catch_up(me, lead)
    local e, w = me.e, who.of(lead)
    if not unseen(e.pos) then return false end
    local yaw = w and w.yaw or lead.yaw
    for _, a in { 0, 35, -35 } do
        local p = nav:walk(lead.pos, lead.pos - dir_of(yaw + a) * 8)
        if dist(p, lead.pos) > 5.5 and unseen(p) then
            e:halt()
            e:teleport(p, yaw)
            emit("ai:caught_up", { me = me, who = e, pos = p })
            return true
        end
    end
    return false
end
-- Im Stehen: hinsehen, wenn etwas auffällt, sonst ab und zu zum Anführer
local function idle(me)
    local k, e = me.foe, me.e
    if k then
        e:look(k.pos + UP * 1.4)
    elseif time.now > (me.glance or 0) then
        me.glance = time.now + rand(2, 6)
        e:look(if rand() < 0.5 then lead_of(me) else nil)
    end
end

-- Jeder hat seinen Platz schräg hinter dem Anführer, in Reihen zu zweit
local function slot(me)
    local k = 0
    for _, m in orders.list do
        if m.lead == me.lead and not m.gone then k += 1 end
        if m == me then break end
    end
    local row = math.ceil(k / 2)
    return (if k % 2 == 1 then 1.3 else -1.3) * row, 1.6 * row
end

local function follow()
    return {
        name = "follow",
        want = function(me)
            local lead = lead_of(me)
            if me.data.order ~= "follow" then return 0, "was told to wait" end
            if not lead then return 0, "there is nobody to follow" end
            return 0.34, "stays with " .. (if lead.name ~= "" then lead.name else lead.model)
        end,
        run = function(me)
            local e, c = me.e, me.company
            local rests, lost, last = false, 0, time.now
            while true do
                local lead = lead_of(me)
                if not lead then return end
                local d, v = vector.magnitude(lead.pos - e.pos), pace(lead)
                local still = rests
                if rests then
                    rests = d < LOOSE and (v < 0.5 or d < CLOSE)
                else
                    rests = v < 0.3 and (d < CLOSE or e.going == "there")
                end
                if rests then
                    if not still then e:halt() end
                    idle(me)
                else
                    if still then e:look(nil) end
                    local right, back = slot(me)
                    -- Wer nur zurückhängt, geht von selbst schneller, `speed` ist die Grenze
                    e:go_to({ lead, right = right, back = back }, { speed = c.speed, near = 0.5 })
                end
                local stuck = not rests and d > 10 and (e.going == "blocked" or e.going == "stuck")
                lost = if stuck then lost + time.now - last else 0
                last = time.now
                if c.catch_up > 0 and (d > c.catch_up or lost > CUT_OFF) and catch_up(me, lead) then lost = 0 end
                wait(0.3)
            end
        end,
        exit = function(me)
            me.e:halt()
            me.e:look(nil)
        end,
    }
end

-- An einem Ort bleiben. Macht er dort Platz oder kämpft er, geht er danach zurück
local function stay()
    return {
        name = "wait",
        want = function(me)
            if me.data.order ~= "follow" then return 0.3, "waits" end
            return if lead_of(me) then 0 else 0.3, "there is nobody to follow"
        end,
        run = function(me)
            local e, c = me.e, me.company
            while true do
                local at, lead = orders.place(me), lead_of(me)
                local off = if at then dist(at, e.pos) else 0
                if off > 0.7 and not (lead and dist(lead.pos, at) < 1.2) then
                    e:look(nil)
                    local fast = if off > 4 then c.speed else c.walk
                    if not me:reach(at, { speed = fast, near = 0.3 }, 30) then
                        -- Weiter kommt er nicht: Dann eben hier
                        orders.put(me, e.pos)
                        wait(1)
                    end
                else
                    idle(me)
                    wait(0.5)
                end
            end
        end,
        exit = function(me)
            me.e:halt()
            me.e:look(nil)
        end,
    }
end

-- Läuft der Anführer gleich in ihn hinein? Rückgabe: dessen Richtung, wie weit er neben der Linie steht, das Tempo
local function in_the_way(me)
    local lead, e = lead_of(me), me.e
    if not lead then return nil end
    local v = orders.vel(lead)
    local speed = vector.magnitude(v)
    if speed < 0.5 then return nil end
    local way, d = v / speed, e.pos - lead.pos
    if math.abs(d.y) > 1.5 then return nil end
    d = flat(d)
    local ahead = vector.dot(d, way)
    local side = d - way * ahead
    if ahead < 0 or ahead > 1 + speed * 0.9 or vector.magnitude(side) > 0.85 then return nil end
    return way, side, speed
end
local function step_aside()
    return {
        name = "step aside",
        lock = 0.4,
        want = function(me) return if in_the_way(me) then 0.5 else 0, "is in the way" end,
        run = function(me)
            local way, side, speed = in_the_way(me)
            if not way then return end
            local e, left = me.e, v3(way.z, 0, -way.x)
            local best, room = nil, 0.5
            for _, k in { 1, -1 } do
                local p = nav:walk(e.pos, e.pos + left * k * 1.3)
                -- Lieber dorthin, wo er schon halb steht
                local r = dist(p, e.pos) + (if vector.dot(side, left) * k > 0.05 then 0.3 else 0)
                if r > room then
                    best, room = p, r
                end
            end
            -- In einem engen Gang geht er vor ihm her, bis Platz ist
            if not best then best = nav:walk(e.pos, e.pos + way * 4) end
            me:reach(best, { speed = math.max(2.4, speed + 0.6), near = 0.15, accel = 9 }, 1)
        end,
    }
end

-- Verletzt, ruhig, und der Anführer steht bei ihm: stillhalten, damit man ihn versorgen kann
local function hold_still()
    return {
        name = "hold still",
        want = function(me)
            local lead, f = lead_of(me), me.f
            if me.level == "combat" or not lead or f.hp >= f.max_hp * me.company.begs then return 0 end
            if dist(lead.pos, me.e.pos) > 2.2 or pace(lead) > 0.4 then return 0, "is hurt" end
            return 0.45, "is hurt and holds still"
        end,
        run = function(me)
            me.e:halt()
            while lead_of(me) do
                me:turn_to(me.lead.pos, 200)
                me.e:look(me.lead)
                wait(0.4)
            end
        end,
        exit = function(me) me.e:look(nil) end,
    }
end

-- Bei jedem Nachdenken: Zu wem gehört er, was tut ihm weh?
local function think(me)
    local c, f = me.company, me.f
    orders.lead(me)
    orders.watch(me)
    local dt = time.now - (c.last or time.now)
    c.last = time.now
    -- Aus einem Spielstand, der noch ein [down] kannte
    if not f.dying then me.data.down = nil end
    if me.data.down then return end
    if c.mends > 0 and me.level == "calm" then f:heal(c.mends * dt) end
    if f.hp < f.max_hp * c.begs and time.now > (c.asked or 0) then
        c.asked = time.now + rand(14, 20)
        tactics.say(me, "hurt")
    end
end

-- o: { of, attacks, bow, arrow, cover, speed, walk, guard, stance, order, catch_up, begs, mends, down }
return function(e, o)
    local where = o.where or "ai.companion"
    orders.check(o, where)
    o = table.clone(o)
    o.hp, o.team = o.hp or 60, o.team or "player"
    o.search, o.every, o.speed = o.search or 4, o.every or 0.15, o.speed or 4.8
    local fall = o.down and down.read(o.down, where)
    local list = { follow(), stay(), step_aside(), hold_still() }
    if fall then
        table.insert(list, down.lies(fall))
        table.insert(list, down.aids(fall))
    end
    local fight = arms(o)
    if #fight > 0 then table.insert(list, frame.fight(fight, o)) end
    local me = frame.base(e, o, "companion", { fov = 160, range = 26 }, list)
    me.company = {
        of = o.of, speed = o.speed, walk = o.walk or 1.6, guard = o.guard or 12, catch_up = o.catch_up or 40,
        begs = o.begs or 0.4, mends = o.mends or 0, lose = o.lose,
    }
    me.marks, me.ranged = {}, o.bow ~= nil and not o.attacks
    me.judge, me.each = orders.judge, function() think(me) end
    local d = me.data
    d.stance = d.stance or o.stance or "guard"
    if not d.order then
        d.order = o.order or "follow"
        if d.order == "wait" then orders.put(me, me.home) end
    end
    if fall then me.f.dying = function(_, by) return down.fall(me, by) end end
    table.insert(orders.list, me)
    return me
end
