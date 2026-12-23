-- Fertige Figuren: Wache, Nahkämpfer, Schütze, Tier, Bewohner. Jede ist nur eine Liste aus `parts` mit guten Zahlen,
-- `o.options` ergänzt eigene Möglichkeiten.
local mind = require("skald/ai/mind")
local squad = require("skald/ai/squad")
local parts = require("skald/ai/parts")
local shot = require("skald/ai/shot")
local combat = require("skald/combat")
local M = {}

local function base(e, o, kind, senses, options)
    for _, x in o.options or {} do
        table.insert(options, x)
    end
    local s = table.clone(senses)
    for k, v in o.senses or {} do
        s[k] = v
    end
    local me = mind.new(e, { team = o.team, senses = s, options = options, search = o.search, data = o.data })
    me.kind, me.route = kind, o.route
    if o.hp then
        me.f = combat.fighter(e, { hp = o.hp, poise = o.poise, poise_regen = o.poise_regen, team = o.team })
    end
    if o.squad then squad.get(o.squad):add(me) end
    return me
end

-- Dienst nach Vorschrift: Runde oder Posten
local function duty(o)
    if o.route then return parts.patrol(o.route, { speed = o.walk, wait = o.wait }) end
    return parts.post(o.post, o.yaw)
end

local function fight(options)
    return {
        name = "fight",
        want = function(me)
            if me.level ~= "combat" or not me.foe then return 0 end
            return 0.85, string.format("%s %s", me.foe.how, me.foe.who.name)
        end,
        enter = function(me) emit("ai:fight", { me = me, who = me.e, foe = me.foe.who }) end,
        exit = function(me)
            squad.free(me)
            me.e:look(nil)
        end,
        options = options,
    }
end

-- o: { team, route = {…} oder post, yaw, hp, attacks = {…}, squad, speed }
function M.melee(e, o)
    local far = 0
    for _, a in o.attacks do
        far = math.max(far, a.reach[2])
    end
    local ring = o.ring or { far + 0.6, far + 2.6 }
    local f = fight({
        parts.strike(o.attacks, { combo = o.combo, rest = o.rest }),
        parts.close_in({ reach = far * 0.95, speed = o.speed or 4.4, walk = o.stalk }),
        parts.circle({ range = ring, flank = o.flank }),
        parts.retreat({ below = o.retreat or 0.25 }),
    })
    -- Wer keine Marke hat, bleibt draußen im Kreis statt sich vorzudrängen
    local press = f.options[2]
    local want = press.want
    press.want = function(me)
        local d = parts.foe_dist(me)
        local s, why = want(me)
        if d < ring[2] and not squad.ask(me, me.foe.who, "melee", 3 - d) then return 0, "waits for a turn" end
        if d < ring[2] and s > 0 then return 0.8, "has the turn" end
        return s, why
    end
    return base(e, o, "melee", { fov = 130, range = 26 }, { duty(o), parts.investigate(), parts.search(), f })
end

-- Wie ein Nahkämpfer, aber wachsamer, und er schlägt Alarm
function M.guard(e, o)
    local me = M.melee(e, o)
    me.kind = "guard"
    return me
end

-- o: { arrow = Modell, bow = { clip, damage, speed, from, range = {8, 30}, every = {2, 3.5} } }
function M.archer(e, o)
    local b = o.bow or {}
    local near, wide = (b.range or { 7, 32 })[1], (b.range or { 7, 32 })[2]
    local shoot = {
        name = "shoot",
        lock = true,
        want = function(me)
            local d = parts.foe_dist(me)
            if not me.foe.seen or d > wide or d < near * 0.5 then return 0, "no clear shot" end
            if time.now < (me.data.rest or 0) or not me.f:ready() then return 0, "nocks an arrow" end
            if not squad.ask(me, me.foe.who, "ranged", 1 - d * 0.02) then return 0, "waits for a turn" end
            return 0.9, string.format("clear shot, %.0f m", d)
        end,
        run = function(me)
            local e, foe = me.e, me.foe.who
            e:halt()
            e:look(foe)
            me:turn_to(foe.pos, 300)
            local secs = if b.clip then e:play(b.clip, { fade = 0.2 }) else 1
            local free = b.at or secs * 0.6
            local t = 0
            while t < free do
                turn(e, yaw_to(e.pos, foe.pos), 160, time.dt)
                t += wait(0)
                if me.f:dead() or me.f.state == "taumeln" then return end
            end
            local from = e.pos + v3(0, b.height or 1.45, 0) + dir_of(e.yaw) * 0.45
            local speed = b.speed or 34
            -- Vorhalten, aber nie ganz richtig
            local ahead = foe.pos + foe.vel * (dist(from, foe.pos) / speed) * rand(0.6, 1.05) + v3(0, 1.15, 0)
            local err = (b.spread or 1.6) * (if vector.magnitude(foe.vel) > 3 then 1.6 else 1)
            local dir = shot.aim(from, ahead, speed)
            if dir and foe.alive and nav:sees(from, foe.pos + v3(0, 1.2, 0)) then
                dir = vector.normalize(dir + v3(rand(-err, err), rand(-err, err) * 0.5, rand(-err, err)) * 0.0175)
                shot.fire({
                    from = from,
                    dir = dir,
                    speed = speed,
                    by = me.f,
                    act = b,
                    model = o.arrow,
                    scale = b.scale,
                })
                emit("ai:loose", { me = me, who = e, pos = from })
            end
            wait(math.max(0, secs - free))
            local r = b.every or { 1.6, 3.4 }
            me.data.rest = time.now + rand(r[1], r[2])
            squad.free(me)
        end,
        exit = function(me)
            squad.free(me)
            me.e:look(nil)
        end,
    }
    local place = {
        name = "take position",
        want = function(me)
            local d = parts.foe_dist(me)
            if o.stay then return 0, "keeps the post" end
            if d < near then return 0.8, "too close" end
            if not me.foe.seen then return 0.7, "cannot see the target" end
            if d > wide then return 0.7, "too far" end
            return 0.2, "good place"
        end,
        run = function(me)
            local foe = me.foe
            local list = nav:seek({
                at = me.e.pos,
                radius = 18,
                step = 2.2,
                from = me.e.pos,
                range = { foe.pos, near + 2, wide * 0.7, 1.2 },
                sight = { foe.pos, 1.4 },
                above = { foe.pos, 0.5 },
                apart = { if me.squad then me.squad:places(me) else {}, 4, 0.6 },
                path = 0.6,
                count = 2,
            })
            if list[1] then
                me:reach(list[1].pos, { speed = o.speed or 3.8, near = 0.4 }, 6)
            else
                me:reach(foe.pos, { speed = o.speed or 3.8, near = near + 2 }, 3)
            end
            wait(0.2)
        end,
    }
    local wait_there = {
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
    local list = { duty(o), parts.investigate({ stay = o.stay }), fight({ shoot, place, wait_there }) }
    if not o.stay then table.insert(list, parts.search()) end
    return base(e, o, "archer", { fov = 120, range = 36 }, list)
end

-- Tier: lauert, greift im Rudel an, weicht zurück, flieht verletzt. o: { attacks, home, roam = 14, brave = 0.35 }
function M.beast(e, o)
    local far = 0
    for _, a in o.attacks do
        far = math.max(far, a.reach[2])
    end
    local home = o.home or e.pos
    local roam = {
        name = "roam",
        want = function() return 0.3, "minds its own business" end,
        run = function(me)
            while true do
                local p = nav:random(home, o.roam or 14)
                if p then me:reach(p, { speed = o.walk or 1.1, near = 0.5 }, 30) end
                me:scan(rand(2, 7))
                wait(0)
            end
        end,
    }
    local stalk = {
        name = "stalk",
        want = function(me)
            if me.level ~= "suspicious" and me.level ~= "searching" then return 0 end
            return 0.6, "smells something"
        end,
        run = function(me)
            while me.foe do
                me.e:look(me.foe.pos + v3(0, 1, 0))
                me:reach(me.foe.pos, { speed = o.stalk or 1, near = 5 }, 6)
                me:scan(rand(0.6, 1.4))
                wait(0)
            end
        end,
    }
    local hurt = {
        name = "run away",
        want = function(me)
            if not me.f or me.f.hp > me.f.max_hp * (o.brave or 0.35) then return 0 end
            return 0.97, "badly hurt"
        end,
        run = function(me)
            while me.foe do
                local list = nav:seek({
                    at = me.e.pos,
                    radius = 24,
                    step = 3.5,
                    from = me.e.pos,
                    away = { me.foe.pos, 1.5 },
                    path = 0.3,
                    count = 2,
                })
                if list[1] then me:reach(list[1].pos, { speed = (o.speed or 6) * 0.9, near = 1 }, 6) end
                wait(0.5)
            end
        end,
    }
    local f = fight({
        parts.strike(o.attacks, { combo = 1, rest = o.rest or { 1.2, 3 } }),
        parts.close_in({ reach = far * 0.9, speed = o.speed or 6, walk = 3, walk_below = 3 }),
        parts.circle({ range = { far + 1, far + 4 }, flank = 1.2, speed = 2.4 }),
    })
    local senses = { fov = 200, range = 20, hear = 1.6, close = 3 }
    return base(e, o, "beast", senses, { roam, stalk, f, hurt })
end

-- Bewohner: Tageslauf, Angst. o: { plan = { {6, "work"}, … }, safe = "home" }
function M.civilian(e, o)
    local flee = parts.flee({ safe = o.safe, shy = o.shy, speed = o.speed })
    local list = { parts.routine(o.plan or { { 0, "talk" } }), flee }
    return base(e, o, "civilian", { fov = 150, range = 16, quick = 0.8 }, list)
end

return M
