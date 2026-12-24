-- Möglichkeiten für Schützen: schießen, einen guten Platz suchen, aus der Deckung kämpfen.
-- b: der Bogen, { clip, at, damage, poise, speed, range = {8, 30}, every = {2, 3.5}, spread, height, scale }
local squad = require("skald/ai/squad")
local shot = require("skald/ai/shot")
local moves = require("skald/ai/squad/moves")
local M = {}

local EYE = v3(0, 1.5, 0)

local function reach_of(b) return (b.range or { 7, 32 })[1], (b.range or { 7, 32 })[2] end
local function far_from(me) return if me.foe then dist(me.foe.pos, me.e.pos) else math.huge end
local function mates(me) return if me.squad then me.squad:places(me) else {} end
local function let_go(me)
    squad.free(me)
    me.e:look(nil)
end

-- Auflegen, nachführen, loslassen. Läuft in einem Ablauf
local function loose(me, b, arrow)
    local e, foe = me.e, me.foe.who
    e:look(foe)
    squad.space(me, foe, "ranged")
    me:turn_to(foe.pos, 300)
    local secs = if b.clip then e:play(b.clip, { fade = 0.2 }) else 1
    local free = b.at or secs * 0.6
    local t = 0
    while t < free do
        -- Tot, oder es ist inzwischen Frieden
        if not foe.alive or not me.foe then return end
        turn(e, yaw_to(e.pos, foe.pos), 160, time.dt)
        t += wait(0)
        if me.f:dead() or me.f.state == "taumeln" then return end
    end
    if not foe.alive then return end
    local from = e.pos + v3(0, b.height or 1.45, 0) + dir_of(e.yaw) * 0.45
    local speed = b.speed or 34
    -- Vorhalten, aber nie ganz richtig
    local ahead = foe.pos + foe.vel * (dist(from, foe.pos) / speed) * rand(0.6, 1.05) + v3(0, 1.15, 0)
    local err = (b.spread or 1.6) * (if vector.magnitude(foe.vel) > 3 then 1.6 else 1)
    -- Wer Deckung gibt, schießt schneller und dafür ungenauer: Er soll stören, nicht töten
    if me.role == "cover" then err *= 1.8 end
    local dir = shot.aim(from, ahead, speed)
    if dir and nav:sees(from, foe.pos + v3(0, 1.2, 0)) then
        dir = vector.normalize(dir + v3(rand(-err, err), rand(-err, err) * 0.5, rand(-err, err)) * 0.0175)
        shot.fire({ from = from, dir = dir, speed = speed, by = me.f, act = b, model = arrow, scale = b.scale })
        emit("ai:loose", { me = me, who = e, pos = from })
    end
    wait(math.max(0, secs - free))
    local r = b.every or { 1.6, 3.4 }
    me.rest = time.now + rand(r[1], r[2]) * (if me.role == "cover" then 0.65 else 1)
end

function M.shoot(b, o)
    o = o or {}
    local near, wide = reach_of(b)
    return {
        name = "shoot",
        lock = true,
        want = function(me)
            local d = far_from(me)
            if not me.foe.seen or d > wide or d < near * 0.5 then return 0, "no clear shot" end
            if time.now < (me.rest or 0) or not me.f:ready() then return 0, "nocks an arrow" end
            if not squad.ask(me, me.foe.who, "ranged", 1 - d * 0.02) then return 0, squad.why(me) end
            return 0.9, string.format("clear shot, %.0f m", d)
        end,
        run = function(me)
            me.e:halt()
            squad.hold(me)
            loose(me, b, o.arrow)
            squad.free(me)
        end,
        exit = let_go,
    }
end

-- Dorthin, wo man ihn sieht und er weit genug weg ist. Mit der Aufgabe "flank" auf die andere Seite, mit "advance" zur
-- nächsten Deckung weiter vorn, siehe `skald/ai/squad/moves`
function M.take_position(b, o)
    o = o or {}
    local near, wide = reach_of(b)
    local speed = o.speed or 3.8
    return {
        name = "take position",
        want = function(me)
            local d = far_from(me)
            if o.stay then return 0, "keeps the post" end
            -- Wer einmal losgelaufen ist, kommt auch an
            local due = me.moving or moves.due(me)
            if d < near and not due then return 0.8, "too close" end
            if due then
                return 0.92, if due == "flank" then "moves while the others shoot" else "moves up under cover"
            end
            if not me.foe.seen then return 0.7, "cannot see the target" end
            if d > wide then return 0.7, "too far" end
            -- Wer im Trupp eine Aufgabe hat, schleicht nicht nebenbei nach vorn: Er ist gleich selbst dran
            if me.squad and me.role then return 0.05, "holds its place while another moves" end
            return 0.2, "good place"
        end,
        run = function(me)
            local foe = me.foe
            local at, radius, low, high = me.e.pos, 18, near + 2, wide * 0.7
            local kind, to = moves.due(me), nil
            if kind then at, radius, low, high = moves.start(me, kind, near, wide) end
            if kind == "advance" then to = moves.cover(me, at, low) end
            local list = if to then {} else me:seek({
                at = at,
                radius = radius,
                step = 2.2,
                from = me.e.pos,
                range = { foe.pos, low, high, 1.2 },
                sight = { foe.pos, 1.4 },
                above = { foe.pos, 0.5 },
                apart = { mates(me), 4, 0.6 },
                path = 0.6,
                count = 2,
            })
            to = to or list[1] and list[1].pos
            -- Wer nachrückt, bleibt lieber stehen, als für nichts durchs Freie zu laufen
            if kind == "advance" and to and not moves.closer(me, to) then to = nil end
            local there = false
            if to then
                me.taken = to
                there = me:reach(to, { speed = speed, near = 0.4 }, 6)
            elseif kind ~= "advance" then
                me:reach(foe.pos, { speed = speed, near = near + 2 }, 3)
            end
            if kind == "advance" then moves.done(me, there) end
            wait(0.2)
        end,
        exit = function(me) me.moving = nil end,
    }
end

function M.keep_watch()
    return {
        name = "keep watch",
        want = function() return 0.1, "waits for a shot" end,
        run = function(me)
            while me.foe do
                me.e:look(me.foe.who)
                me:turn_to(me.foe.pos, 160)
                wait(0.4)
            end
        end,
    }
end

-- Ein Platz, an dem er ihn nicht sieht, und gleich daneben einer, von dem aus man schießen kann. Hinter etwas Niedrigem
-- ist es derselbe, wenn er sich ducken kann
local function hideout(me, near, wide, o)
    local foe = me.foe.pos
    local list = me:seek({
        at = me.e.pos,
        radius = if o.stay then 5 else 16,
        step = 1.5,
        from = me.e.pos,
        range = { foe, near + 1, wide * 0.8, 1 },
        cover = { foe, 1.2 },
        apart = { mates(me), 3, 0.8 },
        path = 0.9,
        count = 8,
    })
    for _, s in list do
        if s.notes.cover <= 0 then continue end
        if s.notes.cover >= 1 then
            if o.duck then return { hide = s.pos, peek = s.pos, low = true } end
            continue
        end
        local side = flat(foe - s.pos)
        if vector.magnitude(side) < 0.1 then continue end
        side = vector.normalize(vector.cross(side, UP))
        for _, way in { 0.8, -0.8, 1.4, -1.4 } do
            local p, wall = nav:walk(s.pos, s.pos + side * way)
            if not wall and nav:sees(p + EYE, foe + EYE) then return { hide = s.pos, peek = p } end
        end
    end
    return nil
end

-- Hinter etwas warten, heraustreten, schießen, zurück. o: { arrow, speed, stay, duck = Haltung hinter Niedrigem }
function M.use_cover(b, o)
    o = o or {}
    local near, wide = reach_of(b)
    local speed = o.speed or 3.8
    local function hide(me, c)
        if c.low then me.e:play(o.duck, { fade = 0.25, hold = true }) end
    end
    local function give_up(me) me.bare = time.now + rand(5, 8) end
    return {
        name = "use cover",
        want = function(me)
            local d = far_from(me)
            if me.aims then return 0.99, "shoots" end
            if not o.stay and (me.moving or moves.due(me)) then return 0, "leaves the cover, it is its turn to move" end
            if d < near * 0.7 then return 0, "too close" end
            if d > wide * 1.1 then return 0, "too far" end
            if time.now < (me.bare or 0) then return 0, "there is no cover" end
            return 0.93, "shoots from cover"
        end,
        run = function(me)
            local c = hideout(me, near, wide, o)
            me.taken = c and c.hide
            if not c or not me:reach(c.hide, { speed = speed, near = 0.25 }, 8) then
                give_up(me)
                return
            end
            local missed = 0
            while me.foe do
                hide(me, c)
                me:turn_to(me.foe.pos, 240)
                local till = time.now + rand(0.8, 2)
                local turn_is_mine = false
                while me.foe and (time.now < till or not turn_is_mine) do
                    wait(0.2)
                    -- Er ist herumgekommen: hier ist keine Deckung mehr
                    local f = me.foe
                    if f and f.seen and not c.low and nav:sees(me.e.pos + v3(0, 0.75, 0), f.pos + EYE) then return end
                    local ready = f and time.now >= (me.rest or 0) and me.f:ready()
                    turn_is_mine = ready and squad.ask(me, f.who, "ranged", 1) or false
                end
                if not me.foe then return end
                me.aims = true
                squad.hold(me)
                if c.low then me.e:stop(0.2) else me:reach(c.peek, { speed = 2.6, near = 0.15 }, 2) end
                wait_for(function() return not me.foe or me.foe.seen end, 1)
                if me.foe and me.foe.seen then
                    loose(me, b, o.arrow)
                    missed = 0
                else
                    missed += 1
                end
                squad.free(me)
                me.aims = nil
                if missed > 1 then
                    give_up(me)
                    return
                end
                if not c.low then me:reach(c.hide, { speed = 3, near = 0.2 }, 2) end
            end
        end,
        exit = function(me)
            if o.duck and not me.gone then me.e:stop(0.2) end
            me.aims = nil
            me.e:halt()
            let_go(me)
        end,
    }
end

return M
