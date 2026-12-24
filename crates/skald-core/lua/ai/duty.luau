-- Möglichkeiten ohne Kampf: Runde, Posten, Nachsehen, Suchen, Fliehen, Tageslauf
local spots = require("skald/ai/spots")
local tactics = require("skald/ai/tactics")
local hunt = require("skald/ai/squad/hunt")
local M = {}

-- Runde gehen: route = { v3, … }, an jedem Punkt kurz stehen
function M.patrol(route, o)
    o = o or {}
    if #route == 0 then error("a patrol needs a route with at least one place", 0) end
    return {
        name = "patrol",
        want = function(me) return 0.3, "on duty" end,
        run = function(me)
            local d = me.data
            -- Aus einem Spielstand kann er auf einer längeren Runde kommen
            if not d.leg or not route[d.leg] then
                -- An der nächsten Stelle einsteigen, nicht am Anfang
                local best = 1
                for i, p in route do
                    if dist(p, me.e.pos) < dist(route[best], me.e.pos) then best = i end
                end
                d.leg = best
            end
            while true do
                me:reach(route[d.leg], { speed = o.speed or 1.25, near = 0.4 })
                if o.wait ~= 0 then
                    me.e:halt()
                    me:scan(rand(1.5, o.wait or 4))
                end
                d.leg = d.leg % #route + 1
                wait(0)
            end
        end,
        exit = function(me) me.e:look(nil) end,
    }
end

-- Umherstreifen, nie weit weg von zu Hause
function M.roam(o)
    o = o or {}
    return {
        name = "roam",
        want = function() return 0.3, "minds its own business" end,
        run = function(me)
            while true do
                local p = nav:random(o.home or me.home, o.radius or 14)
                if p then me:reach(p, { speed = o.speed or 1.1, near = 0.5 }, 30) end
                me:scan(rand(2, o.rest or 7))
                wait(0)
            end
        end,
    }
end

-- Posten stehen. Ohne Angabe dort, wo er am Anfang stand
function M.post(pos, yaw)
    return {
        name = "post",
        want = function(me) return 0.25, "holds the post" end,
        run = function(me)
            local at, way = pos or me.home, yaw or (if pos then 0 else me.home_yaw)
            while true do
                if dist(me.e.pos, at) > 0.5 then me:reach(at, { speed = 1.4, yaw = way, near = 0.2, hold = true }) end
                me:turn_to(me.e.pos + dir_of(way) * 5, 120)
                me:scan(rand(4, 9))
                wait(0.2)
            end
        end,
        exit = function(me) me.e:look(nil) end,
    }
end

-- Etwas gehört oder gesehen: stehen bleiben, hinsehen, nachsehen gehen
function M.investigate(o)
    o = o or {}
    return {
        name = "investigate",
        want = function(me)
            if me.level ~= "suspicious" or not me.foe then return 0 end
            return 0.55 + 0.2 * me.foe.aware, string.format("%s, aware %.2f", me.foe.how, me.foe.aware)
        end,
        run = function(me)
            local e = me.e
            e:halt()
            local p = me.foe.pos
            emit("ai:hm", { me = me, who = e, pos = p })
            e:look(p + v3(0, 1.4, 0))
            me:turn_to(p, 170)
            wait(rand(0.8, 1.6))
            while me.foe do
                p = me.foe.pos
                e:look(p + v3(0, 1.4, 0))
                if o.stay or me.foe.aware < 0.45 then
                    wait(1)
                else
                    me:reach(p, { speed = o.speed or 1.5, near = 1.2 }, 20)
                    e:look(nil)
                    me:scan(rand(2, 4))
                end
                wait(0)
            end
        end,
        exit = function(me) me.e:look(nil) end,
    }
end

-- Verloren: jeder in einen anderen Bereich um die letzte Stelle, siehe `skald/ai/squad/hunt`
function M.search(o)
    o = o or {}
    return {
        name = "search",
        want = function(me)
            if me.level ~= "searching" then return 0 end
            return 0.65, string.format("lost %s", me.foe and me.foe.who.name or "the trail")
        end,
        run = function(me)
            me.e:look(nil)
            -- Zur ersten Stelle eilt er, danach geht er langsam und schaut
            local speed = o.speed or 3.2
            while true do
                local h = hunt.of(me)
                if not h then
                    me:scan(3)
                    return
                end
                local a = hunt.next(me, h)
                if a then
                    hunt.walk(me, h, a, hunt.place(me, a), speed)
                    if not a.done then
                        me.e:halt()
                        me:scan(rand(1.2, 2.6))
                    end
                    hunt.finish(me, a)
                    speed = o.walk or 2
                else
                    hunt.grow(h)
                    me:scan(rand(0.8, 1.6))
                end
                wait(0)
            end
        end,
        exit = function(me)
            hunt.drop(me)
            me.hunt, me.hunting = nil, nil
            me.e:look(nil)
        end,
    }
end

-- Fliehen, auch ohne je zu kämpfen. call: So weit hören ihn die eigenen Leute und kommen
function M.flee(o)
    o = o or {}
    return {
        name = "flee",
        want = function(me)
            if not me.foe or me.level == "calm" then return 0 end
            if me.hidden then return 0, "is safe inside" end
            if me.level == "suspicious" then return if o.shy then 0.6 else 0, "does not like that" end
            return 0.9, string.format("afraid of %s", me.foe.who.name)
        end,
        run = function(me)
            emit("ai:scream", { me = me, who = me.e })
            nav:noise(me.e.pos, o.scream or 14, nil, { kind = "scream" })
            if o.call then tactics.alarm(me, o.call) end
            while me.foe do
                local safe = o.safe and spots.find(me, o.safe)
                local to = safe and safe.pos
                if not to then
                    local list = me:seek({
                        at = me.e.pos,
                        radius = 22,
                        step = 3,
                        from = me.e.pos,
                        away = { me.foe.pos, 1.5 },
                        cover = { me.foe.pos, 0.8 },
                        count = 3,
                    })
                    to = list[1] and list[math.random(1, #list)].pos
                end
                if to then me:reach(to, { speed = o.speed or 4.6, near = 0.6 }, 12) end
                wait(rand(2, 4))
            end
        end,
    }
end

-- Tageslauf: zu jeder Stunde die passende Art von Ort. Wer dort einen eigenen Platz hat oder schläft, bleibt da, bis
-- etwas anderes dran ist
function M.routine(plan)
    return {
        name = "routine",
        want = function(me)
            local kind = spots.now(plan, me)
            return 0.3, string.format("%s at %02d:00", kind, math.floor(spots.hour))
        end,
        run = function(me)
            while true do
                local kind, own = spots.now(plan, me)
                -- Dorthin war er schon unterwegs, als niemand hinsah
                local back = me.resume and me.resume.s
                local s, keep
                if own then s = if back and back.name == own then back else spots.find(me, own, 500) end
                if s or kind == "sleep" then
                    keep = function()
                        local next_kind, next_own = spots.now(plan, me)
                        return next_kind == kind and next_own == own
                    end
                end
                s = s or (if back and back.kind == kind then back else spots.find(me, kind))
                -- Schlägt die Stunde, bleibt niemand sitzen, nur weil er sich gerade erst gesetzt hat
                local function over() return (spots.now(plan, me)) ~= kind end
                if not s or not spots.use(me, s, { keep = keep, over = over }) then
                    local p = nav:random(me.e.pos, 9)
                    if p then me:reach(p, { speed = 1.2 }, 20) end
                    me:scan(rand(2, 5))
                end
                wait(0.1)
            end
        end,
        exit = function(me) spots.leave(me) end,
    }
end

return M
